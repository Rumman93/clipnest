use thiserror::Error;

#[derive(Debug, Error)]
pub enum ClipNestError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("clipboard error: {0}")]
    Clipboard(String),
    #[error("crypto error: {0}")]
    Crypto(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("item not found")]
    NotFound,
    #[error("vault is locked")]
    VaultLocked,
}

pub type Result<T> = std::result::Result<T, ClipNestError>;

impl serde::Serialize for ClipNestError {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
