use chrono::{Duration, Utc};
use sha2::{Digest, Sha256};
use std::{fs, thread, time::Duration as StdDuration};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::{
    crypto,
    detection,
    models::NewClipboardItem,
    platform,
    state::AppState,
};

pub fn start_monitor(app: AppHandle) {
    thread::Builder::new()
        .name("clipnest-clipboard-monitor".into())
        .spawn(move || monitor_loop(app))
        .expect("failed to start clipboard monitor");
}

fn monitor_loop(app: AppHandle) {
    let mut last_hash = String::new();
    let mut cleanup_tick = 0u32;

    loop {
        let (settings, enabled) = {
            let state = app.state::<AppState>();
            let settings = state.db.get_settings().unwrap_or_default();
            (settings, state.is_monitoring())
        };

        if !enabled || !settings.monitoring_enabled {
            thread::sleep(StdDuration::from_millis(500));
            continue;
        }

        let window = platform::active_window();
        let source_app = window.app.clone();
        if detection::app_is_excluded(source_app.as_deref(), &settings) {
            thread::sleep(StdDuration::from_millis(settings.poll_interval_ms));
            continue;
        }

        let mut captured = false;
        if let Some(special) = platform::read_special_clipboard(settings.capture_files, settings.capture_rich_text) {
            let hash = crate::hash_text(&format!("{}:{}", special.kind, special.content));
            if hash != last_hash {
                last_hash = hash.clone();
                captured = capture_text(
                    &app,
                    special.content,
                    hash,
                    window.app.clone(),
                    window.title.clone(),
                    &settings,
                    Some(special.kind),
                );
            }
        }

        if !captured {
            let text = if platform::running_in_snap() {
                platform::read_text_clipboard()
            } else {
                app.clipboard().read_text().ok()
            };

            if let Some(text) = text {
                if !text.trim().is_empty() && text.len() <= 2 * 1024 * 1024 {
                    let hash = crate::hash_text(&format!("text:{text}"));
                    if hash != last_hash {
                        last_hash = hash.clone();
                        captured = capture_text(
                            &app,
                            text,
                            hash,
                            window.app.clone(),
                            window.title.clone(),
                            &settings,
                            None,
                        );
                    }
                }
            }
        }

        if !captured && settings.capture_images {
            if platform::running_in_snap() {
                if let Some((rgba, width, height)) = platform::read_image_clipboard() {
                    let hash = hash_image(&rgba, width, height);
                    if hash != last_hash {
                        last_hash = hash.clone();
                        capture_image(
                            &app,
                            &rgba,
                            width,
                            height,
                            hash,
                            window.app,
                            window.title,
                            &settings,
                        );
                    }
                }
            } else if let Ok(image) = app.clipboard().read_image() {
                let hash = hash_image(image.rgba(), image.width(), image.height());
                if hash != last_hash {
                    last_hash = hash.clone();
                    capture_image(
                        &app,
                        image.rgba(),
                        image.width(),
                        image.height(),
                        hash,
                        window.app,
                        window.title,
                        &settings,
                    );
                }
            }
        }

        cleanup_tick += 1;
        if cleanup_tick >= 100 {
            cleanup_tick = 0;
            let state = app.state::<AppState>();
            if let Ok(paths) = state.db.cleanup(&settings) {
                remove_paths(paths);
            }
        }

        thread::sleep(StdDuration::from_millis(settings.poll_interval_ms));
    }
}

fn capture_text(
    app: &AppHandle,
    text: String,
    hash: String,
    source_app: Option<String>,
    source_title: Option<String>,
    settings: &crate::models::AppSettings,
    content_type_override: Option<String>,
) -> bool {
    let sensitive = detection::is_sensitive(&text, settings);
    if sensitive && settings.sensitive_policy == "never" {
        return true;
    }

    let (stored_text, encrypted) = if sensitive && settings.sensitive_policy == "encrypted" {
        let state = app.state::<AppState>();
        let Some(key) = state.key() else {
            return true;
        };
        match crypto::encrypt_text(&text, &key) {
            Ok(value) => (value, true),
            Err(_) => return true,
        }
    } else {
        (text.clone(), false)
    };

    let expires_at = if sensitive && settings.sensitive_policy == "expire" {
        Some((Utc::now() + Duration::seconds(settings.sensitive_ttl_seconds.max(10))).to_rfc3339())
    } else {
        None
    };

    let content_type = content_type_override.unwrap_or_else(|| detection::classify_text(&text, settings.capture_files));
    let state = app.state::<AppState>();
    let result = state.db.insert_or_touch(
        NewClipboardItem {
            content_type,
            content_text: Some(stored_text),
            binary_path: None,
            content_hash: hash,
            source_app,
            source_title,
            is_sensitive: sensitive,
            is_encrypted: encrypted,
            expires_at,
        },
        settings.deduplicate,
    );
    if let Ok(id) = result {
        let _ = app.emit("clipnest://changed", id);
        true
    } else {
        false
    }
}

fn capture_image(
    app: &AppHandle,
    rgba: &[u8],
    width: u32,
    height: u32,
    hash: String,
    source_app: Option<String>,
    source_title: Option<String>,
    settings: &crate::models::AppSettings,
) {
    if width == 0 || height == 0 || rgba.len() > 80 * 1024 * 1024 {
        return;
    }
    let state = app.state::<AppState>();
    if fs::create_dir_all(&state.images_dir).is_err() {
        return;
    }
    let path = state.images_dir.join(format!("{hash}.png"));
    if !path.exists()
        && image::save_buffer_with_format(
            &path,
            rgba,
            width,
            height,
            image::ColorType::Rgba8,
            image::ImageFormat::Png,
        )
        .is_err()
    {
        return;
    }

    let result = state.db.insert_or_touch(
        NewClipboardItem {
            content_type: "image".into(),
            content_text: None,
            binary_path: Some(path.to_string_lossy().into_owned()),
            content_hash: hash,
            source_app,
            source_title,
            is_sensitive: false,
            is_encrypted: false,
            expires_at: None,
        },
        settings.deduplicate,
    );
    if let Ok(id) = result {
        let _ = app.emit("clipnest://changed", id);
    }
}

fn hash_image(bytes: &[u8], width: u32, height: u32) -> String {
    let mut digest = Sha256::new();
    digest.update(width.to_le_bytes());
    digest.update(height.to_le_bytes());
    digest.update(bytes);
    format!("{:x}", digest.finalize())
}

pub fn remove_paths(paths: Vec<String>) {
    for path in paths {
        let _ = fs::remove_file(path);
    }
}
