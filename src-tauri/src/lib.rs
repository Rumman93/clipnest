mod clipboard;
mod commands;
mod crypto;
mod database;
mod detection;
mod error;
mod models;
mod platform;
mod state;
mod transform;

use sha2::{Digest, Sha256};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};

use database::Database;
use state::AppState;

pub fn hash_text(value: &str) -> String {
    let mut digest = Sha256::new();
    digest.update(value.as_bytes());
    format!("{:x}", digest.finalize())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let running_in_snap = platform::running_in_snap();
    let mut builder = tauri::Builder::default();

    // The strict Snap build uses a dedicated X11 clipboard backend and avoids
    // plugins that make session D-Bus or desktop-portal calls. Native packages
    // keep the richer integrations.
    if !running_in_snap {
        builder = builder
            .plugin(tauri_plugin_single_instance::init(
                |app, _args, _cwd| {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.unminimize();
                        let _ = window.set_focus();
                    }
                },
            ))
            .plugin(tauri_plugin_clipboard_manager::init())
            .plugin(tauri_plugin_notification::init())
            .plugin(tauri_plugin_opener::init());
    }

    builder.setup(move |app| {
            // Global shortcut and autostart integrations may request desktop
            // portal or host-session operations that are unavailable in a
            // strictly confined snap. Skip them in Snap so the main clipboard
            // interface can start normally.
            if !running_in_snap {
                app.handle()
                    .plugin(tauri_plugin_global_shortcut::Builder::new().build())?;
                app.handle().plugin(tauri_plugin_autostart::init(
                    tauri_plugin_autostart::MacosLauncher::LaunchAgent,
                    None::<Vec<&str>>,
                ))?;
            }

            let app_data = app.path().app_data_dir()?;
            let images_dir = app_data.join("images");
            std::fs::create_dir_all(&images_dir)?;
            let db = Database::new(app_data.join("clipnest.sqlite3"))?;
            let settings = db.get_settings().unwrap_or_default();
            app.manage(AppState::new(db, images_dir, settings.monitoring_enabled));

            let show = MenuItem::with_id(app, "show", "Show ClipNest", true, None::<&str>)?;
            let pause = MenuItem::with_id(app, "toggle-monitor", "Pause / Resume monitoring", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &pause, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().expect("default app icon").clone())
                .tooltip("ClipNest clipboard history")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.unminimize();
                            let _ = window.set_focus();
                        }
                    }
                    "toggle-monitor" => {
                        let state = app.state::<AppState>();
                        let next = !state.is_monitoring();
                        state.set_monitoring(next);
                        if let Ok(mut settings) = state.db.get_settings() {
                            settings.monitoring_enabled = next;
                            let _ = state.db.save_settings(&settings);
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            clipboard::start_monitor(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_items,
            commands::get_item,
            commands::copy_item,
            commands::delete_item,
            commands::toggle_pin,
            commands::clear_history,
            commands::add_tag,
            commands::remove_tag,
            commands::list_tags,
            commands::transform_item,
            commands::get_settings,
            commands::update_settings,
            commands::set_monitoring,
            commands::get_stats,
            commands::runtime_capabilities,
            commands::list_templates,
            commands::save_template,
            commands::delete_template,
            commands::render_template,
            commands::export_backup,
            commands::import_backup,
            commands::export_encrypted_backup,
            commands::import_encrypted_backup,
            commands::vault_status,
            commands::configure_vault,
            commands::unlock_vault,
            commands::lock_vault,
            commands::show_main_window,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ClipNest");
}
