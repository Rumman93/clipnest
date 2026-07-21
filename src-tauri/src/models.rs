use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardItem {
    pub id: i64,
    pub content_type: String,
    pub content_text: Option<String>,
    pub binary_path: Option<String>,
    pub source_app: Option<String>,
    pub source_title: Option<String>,
    pub is_pinned: bool,
    pub is_sensitive: bool,
    pub is_encrypted: bool,
    pub copy_count: i64,
    pub created_at: String,
    pub last_copied_at: String,
    pub expires_at: Option<String>,
    pub tags: Vec<String>,
    pub preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ClipQuery {
    pub search: Option<String>,
    pub kind: Option<String>,
    pub pinned_only: Option<bool>,
    pub sensitive_only: Option<bool>,
    pub tag: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub monitoring_enabled: bool,
    pub poll_interval_ms: u64,
    pub max_items: usize,
    pub retention_days: i64,
    pub capture_images: bool,
    pub capture_files: bool,
    pub capture_rich_text: bool,
    pub deduplicate: bool,
    pub sensitive_policy: String,
    pub sensitive_ttl_seconds: i64,
    pub excluded_apps: Vec<String>,
    pub custom_sensitive_patterns: Vec<String>,
    pub global_shortcut: String,
    pub autostart: bool,
    pub theme: String,
    pub clear_clipboard_seconds: u64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            monitoring_enabled: true,
            poll_interval_ms: 650,
            max_items: 5_000,
            retention_days: 90,
            capture_images: true,
            capture_files: true,
            capture_rich_text: true,
            deduplicate: true,
            sensitive_policy: "never".into(),
            sensitive_ttl_seconds: 60,
            excluded_apps: vec!["KeePassXC".into(), "Bitwarden".into(), "1Password".into()],
            custom_sensitive_patterns: vec![],
            global_shortcut: "Ctrl+Shift+V".into(),
            autostart: false,
            theme: "system".into(),
            clear_clipboard_seconds: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Template {
    pub id: i64,
    pub name: String,
    pub body: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStats {
    pub total_items: i64,
    pub pinned_items: i64,
    pub sensitive_items: i64,
    pub image_items: i64,
    pub storage_bytes: u64,
    pub monitoring: bool,
    pub vault_unlocked: bool,
    pub backend: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultStatus {
    pub configured: bool,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeCapabilities {
    pub is_snap: bool,
    pub global_shortcut: bool,
    pub autostart: bool,
    pub notifications: bool,
    pub clipboard_backend: String,
}


#[derive(Debug, Clone)]
pub struct NewClipboardItem {
    pub content_type: String,
    pub content_text: Option<String>,
    pub binary_path: Option<String>,
    pub content_hash: String,
    pub source_app: Option<String>,
    pub source_title: Option<String>,
    pub is_sensitive: bool,
    pub is_encrypted: bool,
    pub expires_at: Option<String>,
}
