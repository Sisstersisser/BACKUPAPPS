<script>
  import { onMount } from 'svelte';
  import { listVersions, restoreVersion } from './api.js';
  import { formatDateTime, formatBytes } from './store.js';

  let { backup, onClose } = $props();

  let versions = $state([]);
  let loading = $state(true);
  let restoring = $state(null);
  let err = $state(null);

  onMount(async () => {
    try {
      versions = await listVersions(backup.id);
    } catch (e) {
      err = String(e);
    } finally {
      loading = false;
    }
  });

  async function handleRestore(v) {
    if (!confirm(`Restore backup to version from ${formatDateTime(v.timestamp)}? This will overwrite current backup data.`)) return;
    restoring = v.id;
    try {
      await restoreVersion(v.id);
      alert('Restore complete.');
    } catch (e) {
      alert('Restore failed: ' + e);
    } finally {
      restoring = null;
    }
  }
</script>

<div role="dialog" aria-modal="true" aria-label="Version history" tabindex="-1" class="fixed inset-0 bg-black/40 z-50 flex items-center justify-center p-4" onclick={onClose} onkeydown={(e) => e.key === 'Escape' && onClose()}>
  <div class="card w-full max-w-xl max-h-[80vh] flex flex-col shadow-xl" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()} role="presentation">
    <div class="flex items-center justify-between px-6 py-4 border-b border-gray-200 dark:border-gray-700">
      <div>
        <h2 class="text-base font-semibold text-gray-900 dark:text-gray-100">Version History</h2>
        <p class="text-xs text-gray-500 dark:text-gray-400 mt-0.5">{backup.name}</p>
      </div>
      <button aria-label="Close history" onclick={onClose} class="btn-ghost p-1.5">
        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/>
        </svg>
      </button>
    </div>

    <div class="flex-1 overflow-y-auto">
      {#if loading}
        <div class="flex justify-center py-12">
          <svg class="w-6 h-6 animate-spin text-blue-500" fill="none" viewBox="0 0 24 24">
            <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"/>
            <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z"/>
          </svg>
        </div>
      {:else if err}
        <div class="p-6 text-red-500 text-sm">{err}</div>
      {:else if versions.length === 0}
        <div class="p-8 text-center text-gray-400 text-sm">No versions recorded yet. Run a backup first.</div>
      {:else}
        <table class="w-full text-sm">
          <thead>
            <tr class="border-b border-gray-200 dark:border-gray-700 text-left">
              <th class="px-4 py-2 text-xs font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wide">#</th>
              <th class="px-4 py-2 text-xs font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wide">Timestamp</th>
              <th class="px-4 py-2 text-xs font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wide">Size</th>
              <th class="px-4 py-2"></th>
            </tr>
          </thead>
          <tbody class="divide-y divide-gray-100 dark:divide-gray-700/50">
            {#each versions as v, i (v.id)}
              <tr class="hover:bg-gray-50 dark:hover:bg-gray-700/30">
                <td class="px-4 py-2.5 text-gray-400 dark:text-gray-500 font-mono">{i + 1}</td>
                <td class="px-4 py-2.5 text-gray-700 dark:text-gray-300">{formatDateTime(v.timestamp)}</td>
                <td class="px-4 py-2.5 text-gray-500 dark:text-gray-400">{formatBytes(v.size_bytes)}</td>
                <td class="px-4 py-2.5 text-right">
                  <button
                    onclick={() => handleRestore(v)}
                    disabled={restoring === v.id}
                    class="btn-secondary text-xs py-1 disabled:opacity-50"
                  >
                    {restoring === v.id ? 'Restoring...' : 'Restore'}
                  </button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
  </div>
</div>
