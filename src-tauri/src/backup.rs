use std::path::{Path, PathBuf};
use std::process::Command;
use std::fs;
use chrono::Local;
use uuid::Uuid;
use crate::models::{BackupProfile, BackupVersion, DiffEntry, DiffKind, DiffAction, DiffResult};
use crate::error::AppError;

pub fn run_dry_run(profile: &BackupProfile) -> Result<DiffResult, AppError> {
    validate_source(profile)?;

    #[cfg(windows)]
    return windows_dry_run(profile);

    #[cfg(not(windows))]
    return unix_dry_run(profile);
}

pub fn run_backup(profile: &BackupProfile, entries: &[DiffEntry]) -> Result<BackupVersion, AppError> {
    validate_source(profile)?;
    ensure_dest(profile)?;

    #[cfg(windows)]
    return windows_backup(profile, entries);

    #[cfg(not(windows))]
    return unix_backup(profile, entries);
}

pub fn restore_version(version_path: &str, destination: &str) -> Result<(), AppError> {
    let src = Path::new(version_path);
    let dst = Path::new(destination);
    if !src.exists() {
        return Err(AppError::NotFound(format!("Version path not found: {}", version_path)));
    }

    #[cfg(not(windows))]
    {
        let status = Command::new("rsync")
            .args(["-a", "--delete",
                   &format!("{}/", src.to_string_lossy()),
                   &dst.to_string_lossy()])
            .status()
            .map_err(|e| AppError::Io(e.to_string()))?;
        if !status.success() {
            return Err(AppError::Backup("rsync restore failed".into()));
        }
    }

    #[cfg(windows)]
    {
        let _ = (version_path, destination);
        return Err(AppError::Backup("Windows restore not yet implemented".into()));
    }

    Ok(())
}

pub fn prune_old_versions(paths_to_delete: Vec<String>) {
    for path in paths_to_delete {
        if Path::new(&path).exists() {
            let _ = fs::remove_dir_all(&path);
        }
    }
}

fn validate_source(profile: &BackupProfile) -> Result<(), AppError> {
    if !Path::new(&profile.source_path).exists() {
        return Err(AppError::SourceNotFound(profile.source_path.clone()));
    }
    Ok(())
}

fn ensure_dest(profile: &BackupProfile) -> Result<(), AppError> {
    fs::create_dir_all(&profile.destination_path)
        .map_err(|e| AppError::Io(format!("Cannot create destination: {}", e)))?;
    Ok(())
}

// ── Unix (macOS + Linux) ─────────────────────────────────────────────────────

#[cfg(not(windows))]
fn unix_dry_run(profile: &BackupProfile) -> Result<DiffResult, AppError> {
    let src = format!("{}/", profile.source_path.trim_end_matches('/'));
    let dst = profile.destination_path.trim_end_matches('/');

    let mut args: Vec<String> = vec![
        "-avn".into(),
        "--delete".into(),
        "--out-format=%i %n".into(),
    ];
    for excl in &profile.exclusions {
        args.push(format!("--exclude={}", excl));
    }
    args.push(src);
    args.push(dst.into());

    let output = Command::new("rsync")
        .args(&args)
        .output()
        .map_err(|e| AppError::Io(e.to_string()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(AppError::Backup(format!("rsync dry-run failed: {}", stderr)));
    }

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let entries = parse_rsync_output(&stdout);
    let has_deletions = entries.iter().any(|e| e.kind == DiffKind::Deleted);

    Ok(DiffResult { entries, has_deletions })
}

#[cfg(not(windows))]
fn unix_backup(profile: &BackupProfile, entries: &[DiffEntry]) -> Result<BackupVersion, AppError> {
    let timestamp = Local::now().format("%Y-%m-%dT%H-%M-%S").to_string();
    let version_dir = PathBuf::from(&profile.destination_path)
        .join("versions")
        .join(&timestamp);

    fs::create_dir_all(&version_dir)
        .map_err(|e| AppError::Io(e.to_string()))?;

    // Hard-link previous snapshot into the new version dir for efficiency
    let latest_link = PathBuf::from(&profile.destination_path).join("latest");
    let link_dest_arg = if latest_link.exists() {
        Some(format!("--link-dest={}", latest_link.to_string_lossy()))
    } else {
        None
    };

    // Build excludes: items the user chose to keep or move from the diff
    let mut force_excludes: Vec<String> = Vec::new();
    let mut moves: Vec<(String, String)> = Vec::new();

    for entry in entries {
        if entry.kind == DiffKind::Deleted {
            match entry.action {
                DiffAction::Keep => {
                    force_excludes.push(format!("--exclude={}", entry.path.trim_start_matches('/')));
                }
                DiffAction::Move => {
                    if let Some(dest) = &entry.move_to {
                        moves.push((entry.path.clone(), dest.clone()));
                        force_excludes.push(format!("--exclude={}", entry.path.trim_start_matches('/')));
                    }
                }
                DiffAction::Delete => {}
            }
        }
    }

    // Copy kept/moved files before rsync removes them from backup
    for (rel_path, move_dest) in &moves {
        let full_src = PathBuf::from(&profile.destination_path)
            .join(rel_path.trim_start_matches('/'));
        if full_src.exists() {
            let dest_dir = Path::new(move_dest);
            if let Some(parent) = dest_dir.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::copy(&full_src, dest_dir);
        }
    }

    let src = format!("{}/", profile.source_path.trim_end_matches('/'));
    let dst = profile.destination_path.trim_end_matches('/').to_string();

    let mut version_args: Vec<String> = vec![
        "-av".into(),
        "--delete".into(),
    ];
    if let Some(link) = link_dest_arg.clone() {
        version_args.push(link);
    }
    version_args.push(format!("--backup-dir={}", version_dir.to_string_lossy()));
    for excl in &profile.exclusions {
        version_args.push(format!("--exclude={}", excl));
    }
    version_args.extend(force_excludes.clone());
    version_args.push(src.clone());
    version_args.push(dst.clone());

    let status = Command::new("rsync")
        .args(&version_args)
        .status()
        .map_err(|e| AppError::Io(e.to_string()))?;

    if !status.success() {
        return Err(AppError::Backup("rsync backup failed".into()));
    }

    // Update the 'latest' symlink
    let _ = fs::remove_file(&latest_link);
    let _ = std::os::unix::fs::symlink(&profile.destination_path, &latest_link);

    let size = dir_size(&version_dir);

    let version = BackupVersion {
        id: Uuid::new_v4().to_string(),
        backup_id: profile.id.clone(),
        timestamp: Local::now().to_rfc3339(),
        path: version_dir.to_string_lossy().to_string(),
        size_bytes: size as i64,
    };
    Ok(version)
}

#[cfg(not(windows))]
fn parse_rsync_output(output: &str) -> Vec<DiffEntry> {
    let mut entries = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("sending") || line.starts_with("sent") {
            continue;
        }
        // rsync --out-format="%i %n" produces lines like:
        //   *deleting   path/to/file
        //   >f+++++++++ path/to/newfile
        //   >f.st...... path/to/changed
        if line.starts_with("*deleting") {
            let path = line["*deleting".len()..].trim().to_string();
            if !path.is_empty() {
                entries.push(DiffEntry {
                    path: format!("/{}", path),
                    kind: DiffKind::Deleted,
                    action: DiffAction::Delete,
                    move_to: None,
                });
            }
        } else if let Some(rest) = line.strip_prefix('>') {
            // New or changed file
            let parts: Vec<&str> = rest.splitn(2, ' ').collect();
            if parts.len() == 2 {
                let flags = parts[0];
                let path = parts[1].trim().to_string();
                if path.is_empty() { continue; }
                let kind = if flags.contains('+') {
                    DiffKind::Added
                } else {
                    DiffKind::Modified
                };
                entries.push(DiffEntry {
                    path: format!("/{}", path),
                    kind,
                    action: DiffAction::Keep,
                    move_to: None,
                });
            }
        }
    }
    entries
}

// ── Windows (stub) ────────────────────────────────────────────────────────────

#[cfg(windows)]
fn windows_dry_run(_profile: &BackupProfile) -> Result<DiffResult, AppError> {
    Err(AppError::Backup("Windows backup not yet implemented in this version".into()))
}

#[cfg(windows)]
fn windows_backup(_profile: &BackupProfile, _entries: &[DiffEntry]) -> Result<BackupVersion, AppError> {
    Err(AppError::Backup("Windows backup not yet implemented in this version".into()))
}

// ── Helpers ──────────────────────────────────────────────────────────────────

fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                total += p.metadata().map(|m| m.len()).unwrap_or(0);
            } else if p.is_dir() {
                total += dir_size(&p);
            }
        }
    }
    total
}
