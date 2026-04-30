mod backup;
mod db;
mod drives;
mod error;
mod models;

use std::sync::Mutex;
use chrono::Local;
use rusqlite::Connection;
use tauri::{Manager, State};
use uuid::Uuid;

use models::*;
use error::AppError;

struct DbConn(Mutex<Connection>);

fn db_path(_app: &tauri::AppHandle) -> String {
    // Store the DB next to the binary/AppImage so it lives on the USB drive.
    // AppImage sets $APPIMAGE to the real .AppImage file path; use its parent dir.
    // For plain binaries use current_exe's parent dir.
    let base = if let Ok(appimage) = std::env::var("APPIMAGE") {
        std::path::PathBuf::from(appimage)
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::path::PathBuf::from("."))
    } else {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| std::path::PathBuf::from("."))
    };
    let data_dir = base.join("data");
    std::fs::create_dir_all(&data_dir).ok();
    data_dir.join("backups.db").to_string_lossy().to_string()
}

#[tauri::command]
fn list_backups(state: State<DbConn>) -> Result<Vec<BackupProfile>, String> {
    let conn = state.0.lock().unwrap();
    db::list_backups(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_backup(
    input: CreateBackupInput,
    state: State<DbConn>,
) -> Result<BackupProfile, String> {
    let now = Local::now().to_rfc3339();
    let profile = BackupProfile {
        id: Uuid::new_v4().to_string(),
        name: input.name,
        source_path: input.source_path,
        destination_path: input.destination_path,
        os: input.os,
        created_at: now.clone(),
        last_updated: Some(now),
        version_history_limit: input.version_history_limit,
        exclusions: input.exclusions,
        metadata: {
            let mut m = std::collections::HashMap::new();
            m.insert("app_version".into(), env!("CARGO_PKG_VERSION").into());
            m
        },
    };
    let conn = state.0.lock().unwrap();
    db::insert_backup(&conn, &profile).map_err(|e| e.to_string())?;
    Ok(profile)
}

#[tauri::command]
fn update_backup(
    input: UpdateBackupInput,
    state: State<DbConn>,
) -> Result<BackupProfile, String> {
    let conn = state.0.lock().unwrap();
    let mut profile = db::get_backup(&conn, &input.id).map_err(|e| e.to_string())?;
    profile.name = input.name;
    profile.source_path = input.source_path;
    profile.destination_path = input.destination_path;
    profile.os = input.os;
    profile.version_history_limit = input.version_history_limit;
    profile.exclusions = input.exclusions;
    profile.last_updated = Some(Local::now().to_rfc3339());
    db::update_backup(&conn, &profile).map_err(|e| e.to_string())?;
    Ok(profile)
}

#[tauri::command]
fn delete_backup(id: String, state: State<DbConn>) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::delete_backup(&conn, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn dry_run_backup(id: String, state: State<DbConn>) -> Result<DiffResult, String> {
    let conn = state.0.lock().unwrap();
    let profile = db::get_backup(&conn, &id).map_err(|e| e.to_string())?;
    drop(conn);
    backup::run_dry_run(&profile).map_err(|e| e.to_string())
}

#[tauri::command]
fn apply_backup(
    input: ApplyDiffInput,
    state: State<DbConn>,
) -> Result<BackupVersion, String> {
    let conn = state.0.lock().unwrap();
    let profile = db::get_backup(&conn, &input.backup_id).map_err(|e| e.to_string())?;

    let limit_gb: f64 = db::get_setting(&conn, "global_storage_limit_gb")
        .unwrap_or_else(|_| "50".into())
        .parse()
        .unwrap_or(50.0);
    let limit_bytes = (limit_gb * 1_073_741_824.0) as i64;
    let used = db::total_versions_size(&conn).unwrap_or(0);
    if used >= limit_bytes {
        return Err(AppError::StorageLimitExceeded.to_string());
    }
    drop(conn);

    let version = backup::run_backup(&profile, &input.entries)
        .map_err(|e| e.to_string())?;

    let conn = state.0.lock().unwrap();
    let mut updated = db::get_backup(&conn, &input.backup_id).map_err(|e| e.to_string())?;
    updated.last_updated = Some(Local::now().to_rfc3339());
    db::update_backup(&conn, &updated).map_err(|e| e.to_string())?;
    db::insert_version(&conn, &version).map_err(|e| e.to_string())?;

    let paths_to_delete = db::delete_oldest_versions(
        &conn,
        &profile.id,
        profile.version_history_limit as usize,
    ).map_err(|e| e.to_string())?;
    drop(conn);

    backup::prune_old_versions(paths_to_delete);

    Ok(version)
}

#[tauri::command]
fn list_versions(backup_id: String, state: State<DbConn>) -> Result<Vec<BackupVersion>, String> {
    let conn = state.0.lock().unwrap();
    db::list_versions(&conn, &backup_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn restore_version(version_id: String, state: State<DbConn>) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT v.path, b.destination_path FROM backup_versions v
         JOIN backups b ON b.id = v.backup_id WHERE v.id = ?1"
    ).map_err(|e| e.to_string())?;
    let (version_path, dest): (String, String) = stmt.query_row(
        rusqlite::params![version_id],
        |row| Ok((row.get(0)?, row.get(1)?))
    ).map_err(|e| e.to_string())?;
    drop(stmt);
    drop(conn);
    backup::restore_version(&version_path, &dest).map_err(|e| e.to_string())
}

#[tauri::command]
fn detect_drives() -> Vec<DriveInfo> {
    drives::detect_drives()
}

#[tauri::command]
fn get_storage_stats(state: State<DbConn>) -> Result<StorageStats, String> {
    let conn = state.0.lock().unwrap();
    let total_bytes = db::total_versions_size(&conn).map_err(|e| e.to_string())?;
    let limit_gb: f64 = db::get_setting(&conn, "global_storage_limit_gb")
        .unwrap_or_else(|_| "50".into())
        .parse()
        .unwrap_or(50.0);
    let backups = db::list_backups(&conn).map_err(|e| e.to_string())?;
    Ok(StorageStats {
        total_versions_bytes: total_bytes,
        limit_bytes: (limit_gb * 1_073_741_824.0) as i64,
        backups_count: backups.len(),
    })
}

#[tauri::command]
fn get_settings(state: State<DbConn>) -> Result<AppSettings, String> {
    let conn = state.0.lock().unwrap();
    let limit_gb: f64 = db::get_setting(&conn, "global_storage_limit_gb")
        .unwrap_or_else(|_| "50".into())
        .parse()
        .unwrap_or(50.0);
    let theme = db::get_setting(&conn, "theme").unwrap_or_else(|_| "light".into());
    Ok(AppSettings { global_storage_limit_gb: limit_gb, theme })
}

#[tauri::command]
fn save_settings(settings: AppSettings, state: State<DbConn>) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::set_setting(&conn, "global_storage_limit_gb", &settings.global_storage_limit_gb.to_string())
        .map_err(|e| e.to_string())?;
    db::set_setting(&conn, "theme", &settings.theme)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn detect_os() -> String {
    if cfg!(target_os = "macos") {
        "macOS".to_string()
    } else if cfg!(target_os = "linux") {
        "Linux".to_string()
    } else if cfg!(target_os = "windows") {
        "Windows".to_string()
    } else {
        "Unknown".to_string()
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let path = db_path(app.handle());
            let conn = db::open(&path).expect("Failed to open database");
            db::migrate(&conn).expect("Database migration failed");
            app.manage(DbConn(Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_backups,
            create_backup,
            update_backup,
            delete_backup,
            dry_run_backup,
            apply_backup,
            list_versions,
            restore_version,
            detect_drives,
            get_storage_stats,
            get_settings,
            save_settings,
            detect_os,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
