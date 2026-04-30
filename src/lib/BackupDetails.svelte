<script>
  import { selectedBackup, formatDate, formatDateTime } from './store.js';
  import { dryRunBackup, listVersions } from './api.js';

  let { onEdit, onDelete, onRunBackup, onViewHistory } = $props();

  let runningDryRun = $state(false);
  let contextMenuOpen = $state(false);

  async function handleRunBackup() {
    if (!$selectedBackup) return;
    runningDryRun = true;
    try {
      const diff = await dryRunBackup($selectedBackup.id);
      onRunBackup(diff);
    } catch (e) {
      alert('Error: ' + e);
    } finally {
      runningDryRun = false;
    }
  }

  function closeMenu() {
    contextMenuOpen = false;
  }
</script>

<svelte:window onclick={closeMenu} />

<div class="flex-1 flex flex-col bg-gray-50 dark:bg-gray-900 h-full overflow-y-auto">
  {#if !$selectedBackup}
    <div class="flex flex-col items-center justify-center h-full text-gray-400 dark:text-gray-500">
      <svg class="w-16 h-16 mb-4 opacity-30" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1"
              d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z"/>
      </svg>
      <p class="text-sm">Select a backup to view details</p>
    </div>
  {:else}
    {@const b = $selectedBackup}
    <div class="p-6 max-w-2xl">
      <!-- Header -->
      <div class="flex items-start justify-between mb-6">
        <div>
          <h1 class="text-xl font-semibold text-gray-900 dark:text-gray-100">{b.name}</h1>
          <p class="text-sm text-gray-500 dark:text-gray-400 mt-0.5">
            Created {formatDate(b.created_at)} · Last run {formatDateTime(b.last_updated)}
          </p>
        </div>
        <!-- Context menu button -->
        <div class="relative">
          <button
            aria-label="More options"
            onclick={(e) => { e.stopPropagation(); contextMenuOpen = !contextMenuOpen; }}
            class="w-8 h-8 flex items-center justify-center rounded-md text-gray-400 hover:bg-gray-200 dark:hover:bg-gray-700 transition-colors"
          >
            <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
              <path d="M6 10a2 2 0 11-4 0 2 2 0 014 0zm6 0a2 2 0 11-4 0 2 2 0 014 0zm6 0a2 2 0 11-4 0 2 2 0 014 0z"/>
            </svg>
          </button>
          {#if contextMenuOpen}
            <div
              role="menu"
              tabindex="-1"
              aria-label="Backup options menu"
              class="absolute right-0 top-9 w-44 card shadow-lg z-10 py-1 text-sm"
              onclick={(e) => e.stopPropagation()}
              onkeydown={(e) => e.key === 'Escape' && closeMenu()}
            >
              <button onclick={() => { onEdit(b); closeMenu(); }}
                      class="w-full text-left px-4 py-2 hover:bg-gray-50 dark:hover:bg-gray-700 flex items-center gap-2">
                <svg class="w-4 h-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                        d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5M18.5 2.5a2.121 2.121 0 013 3L12 15l-4 1 1-4 9.5-9.5z"/>
                </svg>
                Edit
              </button>
              <button onclick={() => { onViewHistory(b); closeMenu(); }}
                      class="w-full text-left px-4 py-2 hover:bg-gray-50 dark:hover:bg-gray-700 flex items-center gap-2">
                <svg class="w-4 h-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                        d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z"/>
                </svg>
                Version History
              </button>
              <hr class="my-1 border-gray-200 dark:border-gray-700">
              <button onclick={() => { onDelete(b); closeMenu(); }}
                      class="w-full text-left px-4 py-2 hover:bg-red-50 dark:hover:bg-red-900/20 text-red-600 flex items-center gap-2">
                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                        d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"/>
                </svg>
                Delete
              </button>
            </div>
          {/if}
        </div>
      </div>

      <!-- Details card -->
      <div class="card p-4 mb-4 space-y-3">
        <div>
          <p class="label">Source</p>
          <p class="text-sm font-mono text-gray-700 dark:text-gray-300 break-all">{b.source_path}</p>
        </div>
        <div>
          <p class="label">Destination</p>
          <p class="text-sm font-mono text-gray-700 dark:text-gray-300 break-all">{b.destination_path}</p>
        </div>
        <div class="flex gap-6">
          <div>
            <p class="label">OS</p>
            <p class="text-sm text-gray-700 dark:text-gray-300">{b.os}</p>
          </div>
          <div>
            <p class="label">Version limit</p>
            <p class="text-sm text-gray-700 dark:text-gray-300">{b.version_history_limit} versions</p>
          </div>
        </div>
        {#if b.exclusions.length > 0}
          <div>
            <p class="label">Exclusions</p>
            <div class="flex flex-wrap gap-1 mt-1">
              {#each b.exclusions as excl}
                <span class="px-2 py-0.5 text-xs rounded bg-gray-100 dark:bg-gray-700 font-mono text-gray-600 dark:text-gray-300">{excl}</span>
              {/each}
            </div>
          </div>
        {/if}
      </div>

      <!-- Run backup button -->
      <button
        onclick={handleRunBackup}
        disabled={runningDryRun}
        class="btn-primary w-full justify-center py-2.5 text-base disabled:opacity-60"
      >
        {#if runningDryRun}
          <svg class="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
            <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"/>
            <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z"/>
          </svg>
          Scanning for changes...
        {:else}
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                  d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12"/>
          </svg>
          Run Backup
        {/if}
      </button>
    </div>
  {/if}
</div>
