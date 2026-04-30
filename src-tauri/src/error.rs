use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error, Serialize)]
#[serde(tag = "kind", content = "message")]
pub enum AppError {
    #[error("Source folder not found: {0}")]
    SourceNotFound(String),

    #[error("Database error: {0}")]
    Db(String),

    #[error("I/O error: {0}")]
    Io(String),

    #[error("Backup error: {0}")]
    Backup(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Storage limit exceeded")]
    StorageLimitExceeded,
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError::Db(e.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e.to_string())
    }
}

// Tauri requires commands to return a serializable error.
// We use the string representation so the frontend can display it.
impl From<AppError> for String {
    fn from(e: AppError) -> Self {
        e.to_string()
    }
}
