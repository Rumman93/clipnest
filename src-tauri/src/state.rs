use parking_lot::RwLock;
use std::{path::PathBuf, sync::atomic::{AtomicBool, Ordering}};

use crate::database::Database;

pub struct AppState {
    pub db: Database,
    pub images_dir: PathBuf,
    pub monitoring: AtomicBool,
    pub vault_key: RwLock<Option<[u8; 32]>>,
}

impl AppState {
    pub fn new(db: Database, images_dir: PathBuf, monitoring: bool) -> Self {
        Self {
            db,
            images_dir,
            monitoring: AtomicBool::new(monitoring),
            vault_key: RwLock::new(None),
        }
    }

    pub fn is_monitoring(&self) -> bool {
        self.monitoring.load(Ordering::Relaxed)
    }

    pub fn set_monitoring(&self, enabled: bool) {
        self.monitoring.store(enabled, Ordering::Relaxed);
    }

    pub fn key(&self) -> Option<[u8; 32]> {
        *self.vault_key.read()
    }
}
