import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

export async function listBackups() {
  return invoke('list_backups');
}

export async function createBackup(input) {
  return invoke('create_backup', { input });
}

export async function updateBackup(input) {
  return invoke('update_backup', { input });
}

export async function deleteBackup(id) {
  return invoke('delete_backup', { id });
}

export async function dryRunBackup(id) {
  return invoke('dry_run_backup', { id });
}

export async function applyBackup(input) {
  return invoke('apply_backup', { input });
}

export async function listVersions(backupId) {
  return invoke('list_versions', { backupId });
}

export async function restoreVersion(versionId) {
  return invoke('restore_version', { versionId });
}

export async function detectDrives() {
  return invoke('detect_drives');
}

export async function getStorageStats() {
  return invoke('get_storage_stats');
}

export async function getSettings() {
  return invoke('get_settings');
}

export async function saveSettings(settings) {
  return invoke('save_settings', { settings });
}

export async function detectOs() {
  return invoke('detect_os');
}

export async function pickFolder(title = 'Select Folder') {
  return open({ directory: true, multiple: false, title });
}
