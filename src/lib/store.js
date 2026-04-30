import { writable, derived } from 'svelte/store';

export const backups = writable([]);
export const selectedBackupId = writable(null);
export const loading = writable(false);
export const error = writable(null);
export const theme = writable('light');

export const selectedBackup = derived(
  [backups, selectedBackupId],
  ([$backups, $id]) => $backups.find(b => b.id === $id) ?? null
);

export function setError(msg, durationMs = 5000) {
  error.set(msg);
  if (durationMs > 0) setTimeout(() => error.set(null), durationMs);
}

export function formatBytes(bytes) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1_048_576) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1_073_741_824) return `${(bytes / 1_048_576).toFixed(1)} MB`;
  return `${(bytes / 1_073_741_824).toFixed(2)} GB`;
}

export function formatDate(iso) {
  if (!iso) return '—';
  const d = new Date(iso);
  return d.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' });
}

export function formatDateTime(iso) {
  if (!iso) return '—';
  const d = new Date(iso);
  return d.toLocaleString(undefined, {
    year: 'numeric', month: 'short', day: 'numeric',
    hour: '2-digit', minute: '2-digit'
  });
}
