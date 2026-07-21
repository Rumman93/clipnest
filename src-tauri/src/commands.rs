use base64::{engine::general_purpose::STANDARD, Engine};
use regex::Regex;
use std::{collections::HashMap, fs, path::PathBuf, thread, time::Duration};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::{
    clipboard::remove_paths,
    crypto,
    error::{ClipNestError, Result},
    models::{
        AppSettings, AppStats, ClipQuery, ClipboardItem, RuntimeCapabilities, Template,
        VaultStatus,
    },
    platform,
    state::AppState,
    transform,
};

fn write_text_clipboard(app: &AppHandle, text: &str) -> Result<()> {
    if platform::running_in_snap() {
        if platform::write_text_clipboard(text) {
            Ok(())
        } else {
            Err(ClipNestError::Clipboard(
                "xclip could not write to the X11 clipboard".into(),
            ))
        }
    } else {
        app.clipboard()
            .write_text(text.to_string())
            .map_err(|error| ClipNestError::Clipboard(error.to_string()))
    }
}

fn write_image_clipboard(app: &AppHandle, path: &std::path::Path) -> Result<()> {
    if platform::running_in_snap() {
        if platform::write_image_path(path) {
            Ok(())
        } else {
            Err(ClipNestError::Clipboard(
                "xclip could not write the PNG image to the X11 clipboard".into(),
            ))
        }
    } else {
        let image = tauri::image::Image::from_path(path)
            .map_err(|error| ClipNestError::Clipboard(error.to_string()))?;
        app.clipboard()
            .write_image(&image)
            .map_err(|error| ClipNestError::Clipboard(error.to_string()))
    }
}


#[tauri::command]
pub fn list_items(query: ClipQuery, state: State<'_, AppState>) -> Result<Vec<ClipboardItem>> {
    let key = state.key();
    state.db.list_items(&query, key.as_ref())
}

#[tauri::command]
pub fn get_item(id: i64, state: State<'_, AppState>) -> Result<ClipboardItem> {
    let key = state.key();
    state.db.get_item(id, key.as_ref())
}

#[tauri::command]
pub fn copy_item(id: i64, app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    let key = state.key();
    let item = state.db.get_item(id, key.as_ref())?;
    if item.is_encrypted && item.content_text.is_none() {
        return Err(ClipNestError::VaultLocked);
    }
    if item.content_type == "image" {
        let path = PathBuf::from(item.binary_path.ok_or(ClipNestError::NotFound)?);
        write_image_clipboard(&app, &path)?;
    } else {
        let text = item.content_text.unwrap_or_default();
        match item.content_type.as_str() {
            "html" if !platform::running_in_snap() => app
                .clipboard()
                .write_html(text.clone(), Some(text.clone()))
                .map_err(|error| ClipNestError::Clipboard(error.to_string()))?,
            "html" | "rtf" | "file"
                if platform::write_special_clipboard(&item.content_type, &text) => {}
            _ => write_text_clipboard(&app, &text)?,
        }
        schedule_safe_clear(
            app.clone(),
            text,
            state.db.get_settings()?.clear_clipboard_seconds,
        );
    }
    Ok(())
}

#[tauri::command]
pub fn delete_item(id: i64, state: State<'_, AppState>) -> Result<()> {
    if let Some(path) = state.db.delete_item(id)? {
        let _ = fs::remove_file(path);
    }
    Ok(())
}

#[tauri::command]
pub fn toggle_pin(id: i64, state: State<'_, AppState>) -> Result<bool> {
    state.db.toggle_pin(id)
}

#[tauri::command]
pub fn clear_history(keep_pinned: bool, state: State<'_, AppState>) -> Result<usize> {
    let (count, paths) = state.db.clear_history(keep_pinned)?;
    remove_paths(paths);
    Ok(count)
}

#[tauri::command]
pub fn add_tag(id: i64, tag: String, state: State<'_, AppState>) -> Result<()> {
    state.db.add_tag(id, &tag)
}

#[tauri::command]
pub fn remove_tag(id: i64, tag: String, state: State<'_, AppState>) -> Result<()> {
    state.db.remove_tag(id, &tag)
}

#[tauri::command]
pub fn list_tags(state: State<'_, AppState>) -> Result<Vec<String>> {
    state.db.list_tags()
}

#[tauri::command]
pub fn transform_item(
    id: i64,
    operation: String,
    copy_result: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String> {
    let key = state.key();
    let text = state.db.raw_text(id, key.as_ref())?.ok_or_else(|| ClipNestError::InvalidInput("this item has no text".into()))?;
    let output = transform::apply(&text, &operation)?;
    if copy_result {
        write_text_clipboard(&app, &output)?;
    }
    Ok(output)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings> {
    state.db.get_settings()
}

#[tauri::command]
pub fn update_settings(settings: AppSettings, state: State<'_, AppState>) -> Result<()> {
    state.db.save_settings(&settings)?;
    state.set_monitoring(settings.monitoring_enabled);
    Ok(())
}

#[tauri::command]
pub fn set_monitoring(enabled: bool, state: State<'_, AppState>) -> Result<()> {
    let mut settings = state.db.get_settings()?;
    settings.monitoring_enabled = enabled;
    state.db.save_settings(&settings)?;
    state.set_monitoring(enabled);
    Ok(())
}

#[tauri::command]
pub fn get_stats(state: State<'_, AppState>) -> Result<AppStats> {
    state.db.stats(
        &state.images_dir,
        state.is_monitoring(),
        state.key().is_some(),
        platform::backend_name(),
    )
}

#[tauri::command]
pub fn runtime_capabilities() -> RuntimeCapabilities {
    let is_snap = platform::running_in_snap();
    RuntimeCapabilities {
        is_snap,
        global_shortcut: !is_snap,
        autostart: !is_snap,
        notifications: !is_snap,
        clipboard_backend: platform::backend_name(),
    }
}

#[tauri::command]
pub fn list_templates(state: State<'_, AppState>) -> Result<Vec<Template>> {
    state.db.list_templates()
}

#[tauri::command]
pub fn save_template(id: Option<i64>, name: String, body: String, state: State<'_, AppState>) -> Result<Template> {
    state.db.save_template(id, &name, &body)
}

#[tauri::command]
pub fn delete_template(id: i64, state: State<'_, AppState>) -> Result<()> {
    state.db.delete_template(id)
}

#[tauri::command]
pub fn render_template(
    id: i64,
    values: HashMap<String, String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String> {
    let template = state.db.template(id)?;
    let regex = Regex::new(r"\{\{\s*([\w.-]+)\s*\}\}").unwrap();
    let rendered = regex
        .replace_all(&template.body, |captures: &regex::Captures<'_>| {
            values.get(&captures[1]).cloned().unwrap_or_else(|| captures[0].to_string())
        })
        .into_owned();
    write_text_clipboard(&app, &rendered)?;
    Ok(rendered)
}

#[tauri::command]
pub fn export_backup(path: String, state: State<'_, AppState>) -> Result<()> {
    let key = state.key();
    state.db.export_backup(&PathBuf::from(path), key.as_ref())
}

#[tauri::command]
pub fn import_backup(path: String, state: State<'_, AppState>) -> Result<usize> {
    state.db.import_backup(&PathBuf::from(path), &state.images_dir)
}

#[tauri::command]
pub fn export_encrypted_backup(path: String, passphrase: String, state: State<'_, AppState>) -> Result<()> {
    let salt = crypto::random_bytes::<16>()?;
    let backup_key = crypto::derive_key(&passphrase, &salt)?;
    let temp = std::env::temp_dir().join(format!("clipnest-{}.json", STANDARD.encode(crypto::random_bytes::<12>()?).replace('/', "_")));
    let result = (|| {
        let key = state.key();
        state.db.export_backup(&temp, key.as_ref())?;
        let plaintext = fs::read_to_string(&temp)?;
        let payload = serde_json::json!({
            "format": "clipnest-encrypted-backup-v1",
            "salt": STANDARD.encode(salt),
            "payload": crypto::encrypt_text(&plaintext, &backup_key)?,
        });
        fs::write(path, serde_json::to_vec_pretty(&payload)?)?;
        Ok(())
    })();
    let _ = fs::remove_file(temp);
    result
}

#[tauri::command]
pub fn import_encrypted_backup(path: String, passphrase: String, state: State<'_, AppState>) -> Result<usize> {
    let wrapper: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
    if wrapper.get("format").and_then(serde_json::Value::as_str) != Some("clipnest-encrypted-backup-v1") {
        return Err(ClipNestError::InvalidInput("not a ClipNest encrypted backup".into()));
    }
    let salt = wrapper.get("salt").and_then(serde_json::Value::as_str).ok_or_else(|| ClipNestError::InvalidInput("backup salt is missing".into()))?;
    let payload = wrapper.get("payload").and_then(serde_json::Value::as_str).ok_or_else(|| ClipNestError::InvalidInput("backup payload is missing".into()))?;
    let salt = STANDARD.decode(salt).map_err(|error| ClipNestError::Crypto(error.to_string()))?;
    let backup_key = crypto::derive_key(&passphrase, &salt)?;
    let plaintext = crypto::decrypt_text(payload, &backup_key)?;
    let temp = std::env::temp_dir().join(format!("clipnest-import-{}.json", STANDARD.encode(crypto::random_bytes::<12>()?).replace('/', "_")));
    let result = (|| {
        fs::write(&temp, plaintext)?;
        state.db.import_backup(&temp, &state.images_dir)
    })();
    let _ = fs::remove_file(temp);
    result
}

#[tauri::command]
pub fn vault_status(state: State<'_, AppState>) -> Result<VaultStatus> {
    Ok(VaultStatus {
        configured: state.db.meta_get("vault_salt")?.is_some() && state.db.meta_get("vault_check")?.is_some(),
        unlocked: state.key().is_some(),
    })
}

#[tauri::command]
pub fn configure_vault(passphrase: String, state: State<'_, AppState>) -> Result<()> {
    if state.db.meta_get("vault_salt")?.is_some() {
        return Err(ClipNestError::InvalidInput("vault is already configured".into()));
    }
    let salt = crypto::random_bytes::<16>()?;
    let key = crypto::derive_key(&passphrase, &salt)?;
    let check = crypto::encrypt_text("clipnest-vault-check", &key)?;
    state.db.meta_set("vault_salt", &STANDARD.encode(salt))?;
    state.db.meta_set("vault_check", &check)?;
    *state.vault_key.write() = Some(key);
    Ok(())
}

#[tauri::command]
pub fn unlock_vault(passphrase: String, state: State<'_, AppState>) -> Result<()> {
    let salt = state.db.meta_get("vault_salt")?.ok_or_else(|| ClipNestError::InvalidInput("vault is not configured".into()))?;
    let check = state.db.meta_get("vault_check")?.ok_or_else(|| ClipNestError::InvalidInput("vault is not configured".into()))?;
    let salt = STANDARD.decode(salt).map_err(|error| ClipNestError::Crypto(error.to_string()))?;
    let key = crypto::derive_key(&passphrase, &salt)?;
    if crypto::decrypt_text(&check, &key)? != "clipnest-vault-check" {
        return Err(ClipNestError::Crypto("wrong passphrase".into()));
    }
    *state.vault_key.write() = Some(key);
    Ok(())
}

#[tauri::command]
pub fn lock_vault(state: State<'_, AppState>) -> Result<()> {
    *state.vault_key.write() = None;
    Ok(())
}

#[tauri::command]
pub fn show_main_window(app: AppHandle) -> Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        window.show().map_err(|error| ClipNestError::InvalidInput(error.to_string()))?;
        window.unminimize().map_err(|error| ClipNestError::InvalidInput(error.to_string()))?;
        window.set_focus().map_err(|error| ClipNestError::InvalidInput(error.to_string()))?;
    }
    Ok(())
}

fn schedule_safe_clear(app: AppHandle, expected: String, seconds: u64) {
    if seconds == 0 {
        return;
    }
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(seconds));
        if platform::running_in_snap() {
            if platform::read_text_clipboard().as_deref() == Some(expected.as_str()) {
                let _ = platform::clear_clipboard();
            }
        } else if app.clipboard().read_text().ok().as_deref() == Some(expected.as_str()) {
            let _ = app.clipboard().clear();
        }
    });
}
