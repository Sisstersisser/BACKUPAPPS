use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BackupProfile {
    pub id: String,
    pub name: String,
    pub source_path: String,
    pub destination_path: String,
    pub os: String,
    pub created_at: String,
    pub last_updated: Option<String>,
    pub version_history_limit: i64,
    pub exclusions: Vec<String>,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BackupVersion {
    pub id: String,
    pub backup_id: String,
    pub timestamp: String,
    pub path: String,
    pub size_bytes: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DiffEntry {
    pub path: String,
    pub kind: DiffKind,
    pub action: DiffAction,
    pub move_to: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DiffKind {
    Deleted,
    Added,
    Modified,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DiffAction {
    Delete,
    Keep,
    Move,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DiffResult {
    pub entries: Vec<DiffEntry>,
    pub has_deletions: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DriveInfo {
    pub path: String,
    pub label: String,
    pub free_bytes: u64,
    pub total_bytes: u64,
    pub is_removable: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StorageStats {
    pub total_versions_bytes: i64,
    pub limit_bytes: i64,
    pub backups_count: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppSettings {
    pub global_storage_limit_gb: f64,
    pub theme: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateBackupInput {
    pub name: String,
    pub source_path: String,
    pub destination_path: String,
    pub os: String,
    pub version_history_limit: i64,
    pub exclusions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateBackupInput {
    pub id: String,
    pub name: String,
    pub source_path: String,
    pub destination_path: String,
    pub os: String,
    pub version_history_limit: i64,
    pub exclusions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApplyDiffInput {
    pub backup_id: String,
    pub entries: Vec<DiffEntry>,
}
