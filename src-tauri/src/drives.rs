use crate::models::DriveInfo;
use std::path::Path;

#[cfg(target_os = "macos")]
pub fn detect_drives() -> Vec<DriveInfo> {
    use std::fs;
    let mut drives = Vec::new();
    if let Ok(entries) = fs::read_dir("/Volumes") {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let label = entry.file_name().to_string_lossy().to_string();
                if label == "Macintosh HD" || label.starts_with('.') {
                    continue;
                }
                let (free, total) = disk_space(&path);
                drives.push(DriveInfo {
                    path: path.to_string_lossy().to_string(),
                    label,
                    free_bytes: free,
                    total_bytes: total,
                    is_removable: true,
                });
            }
        }
    }
    drives
}

#[cfg(target_os = "linux")]
pub fn detect_drives() -> Vec<DriveInfo> {
    use std::fs;
    let mut drives = Vec::new();
    let user = std::env::var("USER").unwrap_or_else(|_| "user".into());
    let search_roots = vec![
        format!("/media/{}", user),
        "/media".to_string(),
        "/mnt".to_string(),
        "/run/media".to_string(),
    ];
    for root in &search_roots {
        let root_path = Path::new(root);
        if !root_path.exists() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(root_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let label = entry.file_name().to_string_lossy().to_string();
                    if label.starts_with('.') {
                        continue;
                    }
                    // Check if it looks like a subdirectory of /run/media/<user>
                    if root == "/run/media" {
                        // entries here are usernames, recurse one level
                        if let Ok(sub) = fs::read_dir(&path) {
                            for sub_entry in sub.flatten() {
                                let sub_path = sub_entry.path();
                                if sub_path.is_dir() {
                                    let sub_label = sub_entry.file_name().to_string_lossy().to_string();
                                    let (free, total) = disk_space(&sub_path);
                                    drives.push(DriveInfo {
                                        path: sub_path.to_string_lossy().to_string(),
                                        label: sub_label,
                                        free_bytes: free,
                                        total_bytes: total,
                                        is_removable: true,
                                    });
                                }
                            }
                        }
                        continue;
                    }
                    let (free, total) = disk_space(&path);
                    drives.push(DriveInfo {
                        path: path.to_string_lossy().to_string(),
                        label,
                        free_bytes: free,
                        total_bytes: total,
                        is_removable: true,
                    });
                }
            }
        }
    }
    drives.dedup_by(|a, b| a.path == b.path);
    drives
}

#[cfg(target_os = "windows")]
pub fn detect_drives() -> Vec<DriveInfo> {
    use std::path::PathBuf;
    let mut drives = Vec::new();
    for letter in b'D'..=b'Z' {
        let path = PathBuf::from(format!("{}:\\", letter as char));
        if path.exists() {
            let label = format!("Drive ({}:)", letter as char);
            let (free, total) = disk_space(&path);
            drives.push(DriveInfo {
                path: path.to_string_lossy().to_string(),
                label,
                free_bytes: free,
                total_bytes: total,
                is_removable: true,
            });
        }
    }
    drives
}

fn disk_space(path: &Path) -> (u64, u64) {
    #[cfg(unix)]
    {
        use std::ffi::CString;
        use std::mem::MaybeUninit;
        if let Ok(cpath) = CString::new(path.to_string_lossy().as_bytes()) {
            unsafe {
                let mut stat: MaybeUninit<libc::statvfs> = MaybeUninit::uninit();
                if libc::statvfs(cpath.as_ptr(), stat.as_mut_ptr()) == 0 {
                    let s = stat.assume_init();
                    let free = s.f_bavail * s.f_frsize;
                    let total = s.f_blocks * s.f_frsize;
                    return (free, total);
                }
            }
        }
        (0, 0)
    }
    #[cfg(windows)]
    {
        (0, 0)
    }
}
