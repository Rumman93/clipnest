use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::{Duration, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use std::{fs, path::{Path, PathBuf}};

use crate::{
    crypto,
    error::{ClipNestError, Result},
    models::{AppSettings, AppStats, ClipQuery, ClipboardItem, NewClipboardItem, Template},
};

#[derive(Clone)]
pub struct Database {
    path: PathBuf,
}

impl Database {
    pub fn new(path: PathBuf) -> Result<Self> {
        let db = Self { path };
        db.migrate()?;
        Ok(db)
    }

    fn connection(&self) -> Result<Connection> {
        let connection = Connection::open(&self.path)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        Ok(connection)
    }

    fn migrate(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let connection = self.connection()?;
        connection.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS clipboard_items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                content_type TEXT NOT NULL,
                content_text TEXT,
                binary_path TEXT,
                content_hash TEXT NOT NULL,
                source_app TEXT,
                source_title TEXT,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                is_sensitive INTEGER NOT NULL DEFAULT 0,
                is_encrypted INTEGER NOT NULL DEFAULT 0,
                copy_count INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL,
                last_copied_at TEXT NOT NULL,
                expires_at TEXT
            );
            DROP INDEX IF EXISTS idx_clip_hash;
            CREATE INDEX IF NOT EXISTS idx_clip_hash ON clipboard_items(content_hash);
            CREATE INDEX IF NOT EXISTS idx_clip_last_copied ON clipboard_items(last_copied_at DESC);
            CREATE INDEX IF NOT EXISTS idx_clip_type ON clipboard_items(content_type);
            CREATE INDEX IF NOT EXISTS idx_clip_pinned ON clipboard_items(is_pinned);

            CREATE TABLE IF NOT EXISTS tags (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL COLLATE NOCASE UNIQUE
            );
            CREATE TABLE IF NOT EXISTS clipboard_item_tags (
                clipboard_item_id INTEGER NOT NULL REFERENCES clipboard_items(id) ON DELETE CASCADE,
                tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
                PRIMARY KEY (clipboard_item_id, tag_id)
            );
            CREATE TABLE IF NOT EXISTS templates (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                body TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            "#,
        )?;
        if connection
            .query_row("SELECT json FROM settings WHERE id = 1", [], |row| row.get::<_, String>(0))
            .optional()?
            .is_none()
        {
            connection.execute(
                "INSERT INTO settings(id, json) VALUES(1, ?1)",
                [serde_json::to_string(&AppSettings::default())?],
            )?;
        }
        Ok(())
    }

    pub fn get_settings(&self) -> Result<AppSettings> {
        let connection = self.connection()?;
        let json: String = connection.query_row("SELECT json FROM settings WHERE id = 1", [], |row| row.get(0))?;
        Ok(serde_json::from_str(&json).unwrap_or_default())
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<()> {
        validate_settings(settings)?;
        let connection = self.connection()?;
        connection.execute("UPDATE settings SET json = ?1 WHERE id = 1", [serde_json::to_string(settings)?])?;
        Ok(())
    }

    pub fn insert_or_touch(&self, item: NewClipboardItem, deduplicate: bool) -> Result<i64> {
        let mut connection = self.connection()?;
        let transaction = connection.transaction()?;
        if deduplicate {
            if let Some(id) = transaction
                .query_row(
                    "SELECT id FROM clipboard_items WHERE content_hash = ?1",
                    [&item.content_hash],
                    |row| row.get::<_, i64>(0),
                )
                .optional()?
            {
                transaction.execute(
                    "UPDATE clipboard_items SET last_copied_at = ?1, copy_count = copy_count + 1, source_app = COALESCE(?2, source_app), source_title = COALESCE(?3, source_title) WHERE id = ?4",
                    params![Utc::now().to_rfc3339(), item.source_app, item.source_title, id],
                )?;
                transaction.commit()?;
                return Ok(id);
            }
        }

        let now = Utc::now().to_rfc3339();
        transaction.execute(
            r#"INSERT INTO clipboard_items(
                content_type, content_text, binary_path, content_hash, source_app, source_title,
                is_sensitive, is_encrypted, created_at, last_copied_at, expires_at
            ) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9, ?10)"#,
            params![
                item.content_type,
                item.content_text,
                item.binary_path,
                item.content_hash,
                item.source_app,
                item.source_title,
                item.is_sensitive as i32,
                item.is_encrypted as i32,
                now,
                item.expires_at,
            ],
        )?;
        let id = transaction.last_insert_rowid();
        transaction.commit()?;
        Ok(id)
    }

    pub fn list_items(&self, query: &ClipQuery, key: Option<&[u8; 32]>) -> Result<Vec<ClipboardItem>> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            r#"SELECT id, content_type, content_text, binary_path, source_app, source_title,
                      is_pinned, is_sensitive, is_encrypted, copy_count, created_at, last_copied_at, expires_at
               FROM clipboard_items ORDER BY is_pinned DESC, last_copied_at DESC"#,
        )?;
        let rows = statement.query_map([], |row| {
            Ok(RawItem {
                id: row.get(0)?,
                content_type: row.get(1)?,
                content_text: row.get(2)?,
                binary_path: row.get(3)?,
                source_app: row.get(4)?,
                source_title: row.get(5)?,
                is_pinned: row.get::<_, i64>(6)? != 0,
                is_sensitive: row.get::<_, i64>(7)? != 0,
                is_encrypted: row.get::<_, i64>(8)? != 0,
                copy_count: row.get(9)?,
                created_at: row.get(10)?,
                last_copied_at: row.get(11)?,
                expires_at: row.get(12)?,
            })
        })?;

        let search = query.search.as_deref().unwrap_or_default().to_lowercase();
        let requested_tag = query.tag.as_deref().map(str::to_lowercase);
        let mut filtered = Vec::new();
        for row in rows {
            let raw = row?;
            if query.kind.as_ref().is_some_and(|kind| kind != &raw.content_type) {
                continue;
            }
            if query.pinned_only.unwrap_or(false) && !raw.is_pinned {
                continue;
            }
            if query.sensitive_only.unwrap_or(false) && !raw.is_sensitive {
                continue;
            }
            let tags = self.tags_for_connection(&connection, raw.id)?;
            if let Some(tag) = &requested_tag {
                if !tags.iter().any(|value| value.to_lowercase() == *tag) {
                    continue;
                }
            }
            let item = raw.into_public(tags, key);
            if !search.is_empty() {
                let haystack = format!(
                    "{} {} {} {}",
                    item.content_text.as_deref().unwrap_or_default(),
                    item.source_app.as_deref().unwrap_or_default(),
                    item.source_title.as_deref().unwrap_or_default(),
                    item.tags.join(" ")
                )
                .to_lowercase();
                if !haystack.contains(&search) {
                    continue;
                }
            }
            filtered.push(item);
        }
        let offset = query.offset.unwrap_or(0);
        let limit = query.limit.unwrap_or(300).min(2_000);
        Ok(filtered.into_iter().skip(offset).take(limit).collect())
    }

    pub fn get_item(&self, id: i64, key: Option<&[u8; 32]>) -> Result<ClipboardItem> {
        let connection = self.connection()?;
        let raw = connection
            .query_row(
                r#"SELECT id, content_type, content_text, binary_path, source_app, source_title,
                          is_pinned, is_sensitive, is_encrypted, copy_count, created_at, last_copied_at, expires_at
                   FROM clipboard_items WHERE id = ?1"#,
                [id],
                |row| {
                    Ok(RawItem {
                        id: row.get(0)?, content_type: row.get(1)?, content_text: row.get(2)?, binary_path: row.get(3)?,
                        source_app: row.get(4)?, source_title: row.get(5)?, is_pinned: row.get::<_, i64>(6)? != 0,
                        is_sensitive: row.get::<_, i64>(7)? != 0, is_encrypted: row.get::<_, i64>(8)? != 0,
                        copy_count: row.get(9)?, created_at: row.get(10)?, last_copied_at: row.get(11)?, expires_at: row.get(12)?,
                    })
                },
            )
            .optional()?
            .ok_or(ClipNestError::NotFound)?;
        let tags = self.tags_for_connection(&connection, id)?;
        Ok(raw.into_public(tags, key))
    }

    pub fn raw_text(&self, id: i64, key: Option<&[u8; 32]>) -> Result<Option<String>> {
        let item = self.get_item(id, key)?;
        if item.is_encrypted && key.is_none() {
            return Err(ClipNestError::VaultLocked);
        }
        Ok(item.content_text)
    }

    pub fn toggle_pin(&self, id: i64) -> Result<bool> {
        let connection = self.connection()?;
        let current: bool = connection
            .query_row("SELECT is_pinned FROM clipboard_items WHERE id = ?1", [id], |row| Ok(row.get::<_, i64>(0)? != 0))
            .optional()?
            .ok_or(ClipNestError::NotFound)?;
        let next = !current;
        connection.execute("UPDATE clipboard_items SET is_pinned = ?1 WHERE id = ?2", params![next as i32, id])?;
        Ok(next)
    }

    pub fn delete_item(&self, id: i64) -> Result<Option<String>> {
        let connection = self.connection()?;
        let path = connection
            .query_row("SELECT binary_path FROM clipboard_items WHERE id = ?1", [id], |row| row.get::<_, Option<String>>(0))
            .optional()?
            .flatten();
        connection.execute("DELETE FROM clipboard_items WHERE id = ?1", [id])?;
        Ok(path)
    }

    pub fn clear_history(&self, keep_pinned: bool) -> Result<(usize, Vec<String>)> {
        let connection = self.connection()?;
        let condition = if keep_pinned { "WHERE is_pinned = 0" } else { "" };
        let mut statement = connection.prepare(&format!("SELECT binary_path FROM clipboard_items {condition}"))?;
        let paths = statement
            .query_map([], |row| row.get::<_, Option<String>>(0))?
            .filter_map(|row| row.ok().flatten())
            .collect::<Vec<_>>();
        let count = connection.execute(&format!("DELETE FROM clipboard_items {condition}"), [])?;
        Ok((count, paths))
    }

    pub fn add_tag(&self, item_id: i64, tag: &str) -> Result<()> {
        let tag = tag.trim().trim_start_matches('#');
        if tag.is_empty() || tag.len() > 40 {
            return Err(ClipNestError::InvalidInput("tag must contain 1–40 characters".into()));
        }
        let mut connection = self.connection()?;
        let transaction = connection.transaction()?;
        transaction.execute("INSERT OR IGNORE INTO tags(name) VALUES(?1)", [tag])?;
        let tag_id: i64 = transaction.query_row("SELECT id FROM tags WHERE name = ?1 COLLATE NOCASE", [tag], |row| row.get(0))?;
        transaction.execute(
            "INSERT OR IGNORE INTO clipboard_item_tags(clipboard_item_id, tag_id) VALUES(?1, ?2)",
            params![item_id, tag_id],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn remove_tag(&self, item_id: i64, tag: &str) -> Result<()> {
        let connection = self.connection()?;
        connection.execute(
            "DELETE FROM clipboard_item_tags WHERE clipboard_item_id = ?1 AND tag_id IN (SELECT id FROM tags WHERE name = ?2 COLLATE NOCASE)",
            params![item_id, tag],
        )?;
        Ok(())
    }

    pub fn list_tags(&self) -> Result<Vec<String>> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT name FROM tags ORDER BY name COLLATE NOCASE")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        let tags = rows.collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(tags)
    }

    pub fn list_templates(&self) -> Result<Vec<Template>> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, name, body, created_at, updated_at FROM templates ORDER BY updated_at DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(Template {
                id: row.get(0)?,
                name: row.get(1)?,
                body: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        })?;
        let templates = rows.collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(templates)
    }

    pub fn save_template(&self, id: Option<i64>, name: &str, body: &str) -> Result<Template> {
        if name.trim().is_empty() || body.trim().is_empty() {
            return Err(ClipNestError::InvalidInput("template name and body are required".into()));
        }
        let connection = self.connection()?;
        let now = Utc::now().to_rfc3339();
        let id = match id {
            Some(id) => {
                connection.execute("UPDATE templates SET name = ?1, body = ?2, updated_at = ?3 WHERE id = ?4", params![name.trim(), body, now, id])?;
                id
            }
            None => {
                connection.execute("INSERT INTO templates(name, body, created_at, updated_at) VALUES(?1, ?2, ?3, ?3)", params![name.trim(), body, now])?;
                connection.last_insert_rowid()
            }
        };
        connection.query_row("SELECT id, name, body, created_at, updated_at FROM templates WHERE id = ?1", [id], |row| {
            Ok(Template { id: row.get(0)?, name: row.get(1)?, body: row.get(2)?, created_at: row.get(3)?, updated_at: row.get(4)? })
        }).map_err(Into::into)
    }

    pub fn delete_template(&self, id: i64) -> Result<()> {
        self.connection()?.execute("DELETE FROM templates WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn template(&self, id: i64) -> Result<Template> {
        self.connection()?
            .query_row("SELECT id, name, body, created_at, updated_at FROM templates WHERE id = ?1", [id], |row| {
                Ok(Template { id: row.get(0)?, name: row.get(1)?, body: row.get(2)?, created_at: row.get(3)?, updated_at: row.get(4)? })
            })
            .optional()?
            .ok_or(ClipNestError::NotFound)
    }

    pub fn cleanup(&self, settings: &AppSettings) -> Result<Vec<String>> {
        let connection = self.connection()?;
        let now = Utc::now();
        let retention_cutoff = (now - Duration::days(settings.retention_days.max(1))).to_rfc3339();
        let mut paths = Vec::new();
        {
            let mut statement = connection.prepare(
                "SELECT binary_path FROM clipboard_items WHERE is_pinned = 0 AND (last_copied_at < ?1 OR (expires_at IS NOT NULL AND expires_at < ?2))",
            )?;
            paths.extend(statement.query_map(params![retention_cutoff, now.to_rfc3339()], |row| row.get::<_, Option<String>>(0))?.filter_map(|row| row.ok().flatten()));
        }
        connection.execute(
            "DELETE FROM clipboard_items WHERE is_pinned = 0 AND (last_copied_at < ?1 OR (expires_at IS NOT NULL AND expires_at < ?2))",
            params![retention_cutoff, now.to_rfc3339()],
        )?;

        let count: i64 = connection.query_row("SELECT COUNT(*) FROM clipboard_items", [], |row| row.get(0))?;
        if count > settings.max_items as i64 {
            let excess = count - settings.max_items as i64;
            let mut statement = connection.prepare(
                "SELECT binary_path FROM clipboard_items WHERE is_pinned = 0 ORDER BY last_copied_at ASC LIMIT ?1",
            )?;
            paths.extend(statement.query_map([excess], |row| row.get::<_, Option<String>>(0))?.filter_map(|row| row.ok().flatten()));
            connection.execute(
                "DELETE FROM clipboard_items WHERE id IN (SELECT id FROM clipboard_items WHERE is_pinned = 0 ORDER BY last_copied_at ASC LIMIT ?1)",
                [excess],
            )?;
        }
        Ok(paths)
    }

    pub fn stats(&self, images_dir: &Path, monitoring: bool, vault_unlocked: bool, backend: String) -> Result<AppStats> {
        let connection = self.connection()?;
        let total_items = connection.query_row("SELECT COUNT(*) FROM clipboard_items", [], |row| row.get(0))?;
        let pinned_items = connection.query_row("SELECT COUNT(*) FROM clipboard_items WHERE is_pinned = 1", [], |row| row.get(0))?;
        let sensitive_items = connection.query_row("SELECT COUNT(*) FROM clipboard_items WHERE is_sensitive = 1", [], |row| row.get(0))?;
        let image_items = connection.query_row("SELECT COUNT(*) FROM clipboard_items WHERE content_type = 'image'", [], |row| row.get(0))?;
        let db_bytes = fs::metadata(&self.path).map(|meta| meta.len()).unwrap_or(0);
        let image_bytes = fs::read_dir(images_dir)
            .ok()
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| entry.metadata().ok())
            .map(|meta| meta.len())
            .sum::<u64>();
        Ok(AppStats { total_items, pinned_items, sensitive_items, image_items, storage_bytes: db_bytes + image_bytes, monitoring, vault_unlocked, backend })
    }

    pub fn meta_get(&self, key: &str) -> Result<Option<String>> {
        Ok(self.connection()?.query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| row.get(0)).optional()?)
    }

    pub fn meta_set(&self, key: &str, value: &str) -> Result<()> {
        self.connection()?.execute(
            "INSERT INTO meta(key, value) VALUES(?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn export_backup(&self, path: &Path, key: Option<&[u8; 32]>) -> Result<()> {
        let items = self.list_items(&ClipQuery { limit: Some(100_000), ..Default::default() }, key)?;
        if items.iter().any(|item| item.is_encrypted && item.content_text.is_none()) {
            return Err(ClipNestError::VaultLocked);
        }
        let mut item_values = Vec::with_capacity(items.len());
        for item in items {
            let image_data = item
                .binary_path
                .as_deref()
                .filter(|_| item.content_type == "image")
                .and_then(|image_path| fs::read(image_path).ok())
                .map(|bytes| STANDARD.encode(bytes));
            let mut value = serde_json::to_value(&item)?;
            if let Some(object) = value.as_object_mut() {
                object.insert("imageDataBase64".into(), serde_json::to_value(image_data)?);
            }
            item_values.push(value);
        }
        let payload = serde_json::json!({
            "format": "clipnest-backup-v1",
            "version": 1,
            "exportedAt": Utc::now().to_rfc3339(),
            "settings": self.get_settings()?,
            "items": item_values,
            "templates": self.list_templates()?,
        });
        fs::write(path, serde_json::to_vec_pretty(&payload)?)?;
        Ok(())
    }

    pub fn import_backup(&self, path: &Path, images_dir: &Path) -> Result<usize> {
        let payload: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
        if let Some(settings) = payload.get("settings") {
            if let Ok(settings) = serde_json::from_value::<AppSettings>(settings.clone()) {
                self.save_settings(&settings)?;
            }
        }
        if let Some(templates) = payload.get("templates") {
            for template in serde_json::from_value::<Vec<Template>>(templates.clone()).unwrap_or_default() {
                let _ = self.save_template(None, &template.name, &template.body);
            }
        }
        fs::create_dir_all(images_dir)?;
        let items = payload.get("items").and_then(serde_json::Value::as_array).cloned().unwrap_or_default();
        let mut imported = 0;
        for value in items {
            let item: ClipboardItem = serde_json::from_value(value.clone())?;
            let (text, binary_path, hash) = if item.content_type == "image" {
                let Some(encoded) = value.get("imageDataBase64").and_then(serde_json::Value::as_str) else { continue };
                let bytes = STANDARD.decode(encoded).map_err(|error| ClipNestError::InvalidInput(error.to_string()))?;
                let hash = crate::hash_text(&format!("image:{}", STANDARD.encode(&bytes)));
                let image_path = images_dir.join(format!("{hash}.png"));
                fs::write(&image_path, bytes)?;
                (None, Some(image_path.to_string_lossy().into_owned()), hash)
            } else {
                let text = item.content_text.unwrap_or_default();
                let hash = crate::hash_text(&format!("{}:{text}", item.content_type));
                (Some(text), None, hash)
            };
            self.insert_or_touch(NewClipboardItem {
                content_type: item.content_type,
                content_text: text,
                binary_path,
                content_hash: hash,
                source_app: item.source_app,
                source_title: item.source_title,
                is_sensitive: item.is_sensitive,
                is_encrypted: false,
                expires_at: item.expires_at,
            }, true)?;
            imported += 1;
        }
        Ok(imported)
    }

    fn tags_for_connection(&self, connection: &Connection, item_id: i64) -> Result<Vec<String>> {
        let mut statement = connection.prepare(
            "SELECT tags.name FROM tags JOIN clipboard_item_tags ON tags.id = clipboard_item_tags.tag_id WHERE clipboard_item_tags.clipboard_item_id = ?1 ORDER BY tags.name",
        )?;
        let rows = statement.query_map([item_id], |row| row.get::<_, String>(0))?;
        let tags = rows.collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(tags)
    }
}

#[derive(Debug)]
struct RawItem {
    id: i64,
    content_type: String,
    content_text: Option<String>,
    binary_path: Option<String>,
    source_app: Option<String>,
    source_title: Option<String>,
    is_pinned: bool,
    is_sensitive: bool,
    is_encrypted: bool,
    copy_count: i64,
    created_at: String,
    last_copied_at: String,
    expires_at: Option<String>,
}

impl RawItem {
    fn into_public(self, tags: Vec<String>, key: Option<&[u8; 32]>) -> ClipboardItem {
        let content_text = if self.is_encrypted {
            match (self.content_text.as_deref(), key) {
                (Some(ciphertext), Some(key)) => crypto::decrypt_text(ciphertext, key).ok(),
                _ => None,
            }
        } else {
            self.content_text
        };
        let preview = if self.is_encrypted && content_text.is_none() {
            "🔒 Locked sensitive item".to_string()
        } else if self.content_type == "image" {
            "Image captured from clipboard".to_string()
        } else {
            content_text
                .as_deref()
                .unwrap_or_default()
                .chars()
                .take(450)
                .collect()
        };
        ClipboardItem {
            id: self.id,
            content_type: self.content_type,
            content_text,
            binary_path: self.binary_path,
            source_app: self.source_app,
            source_title: self.source_title,
            is_pinned: self.is_pinned,
            is_sensitive: self.is_sensitive,
            is_encrypted: self.is_encrypted,
            copy_count: self.copy_count,
            created_at: self.created_at,
            last_copied_at: self.last_copied_at,
            expires_at: self.expires_at,
            tags,
            preview,
        }
    }
}

fn validate_settings(settings: &AppSettings) -> Result<()> {
    if !(250..=5_000).contains(&settings.poll_interval_ms) {
        return Err(ClipNestError::InvalidInput("poll interval must be between 250 and 5000 ms".into()));
    }
    if !(100..=100_000).contains(&settings.max_items) {
        return Err(ClipNestError::InvalidInput("max items must be between 100 and 100000".into()));
    }
    if !(1..=3_650).contains(&settings.retention_days) {
        return Err(ClipNestError::InvalidInput("retention days must be between 1 and 3650".into()));
    }
    if !matches!(settings.sensitive_policy.as_str(), "never" | "expire" | "encrypted") {
        return Err(ClipNestError::InvalidInput("invalid sensitive policy".into()));
    }
    Ok(())
}
