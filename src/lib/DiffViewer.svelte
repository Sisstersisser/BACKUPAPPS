<script>
  import { untrack } from 'svelte';
  import { pickFolder } from './api.js';

  let { diff, onConfirm, onCancel } = $props();

  // untrack: intentionally snapshot diff entries once at mount for independent row state
  let entries = $state(untrack(() => diff?.entries?.map(e => ({ ...e })) ?? []));

  const deletions = $derived(entries.filter(e => e.kind === 'deleted'));
  const changes = $derived(entries.filter(e => e.kind !== 'deleted'));

  function setActionAll(action) {
    entries = entries.map(e => e.kind === 'deleted' ? { ...e, action } : e);
  }

  async function browseMoveDest(idx) {
    const p = await pickFolder('Move to folder...');
    if (p) {
      entries = entries.map((e, i) => i === idx ? { ...e, move_to: p } : e);
    }
  }

  function setAction(idx, action) {
    entries = entries.map((e, i) => i === idx ? { ...e, action } : e);
  }

  function confirm() {
    onConfirm(entries);
  }

  const actionBadge = {
    delete: 'bg-red-100 text-red-700 dark:bg-red-900/30 dark:text-red-400',
    keep: 'bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400',
    move: 'bg-blue-100 text-blue-700 dark:bg-blue-900/30 dark:text-blue-400',
  };
</script>

<div role="dialog" aria-modal="true" aria-label="Review changes" tabindex="-1" class="fixed inset-0 bg-black/50 z-50 flex items-center justify-center p-4">
  <div class="card w-full max-w-2xl max-h-[90vh] flex flex-col shadow-2xl">
    <!-- Header -->
    <div class="px-6 py-4 border-b border-gray-200 dark:border-gray-700">
      <h2 class="text-base font-semibold text-gray-900 dark:text-gray-100">Review Changes</h2>
      <p class="text-sm text-gray-500 dark:text-gray-400 mt-0.5">
        {deletions.length} file{deletions.length !== 1 ? 's' : ''} will be deleted from source.
        Choose what to do with each.
      </p>
    </div>

    <!-- Bulk actions for deletions -->
    {#if deletions.length > 0}
      <div class="px-6 py-2 bg-amber-50 dark:bg-amber-900/20 border-b border-amber-200 dark:border-amber-800 flex items-center gap-3 flex-wrap">
        <span class="text-xs font-medium text-amber-700 dark:text-amber-300">Bulk:</span>
        <button onclick={() => setActionAll('keep')} class="btn-secondary text-xs py-1">Keep all</button>
        <button onclick={() => setActionAll('delete')} class="btn-danger text-xs py-1">Delete all</button>
      </div>
    {/if}

    <!-- Entries -->
    <div class="flex-1 overflow-y-auto divide-y divide-gray-100 dark:divide-gray-700/50">
      {#if deletions.length === 0 && changes.length === 0}
        <div class="p-8 text-center text-gray-400">No changes detected.</div>
      {/if}

      <!-- Deletions -->
      {#each entries as entry, i (entry.path)}
        {#if entry.kind === 'deleted'}
          <div class="px-4 py-3 flex flex-col gap-2 sm:flex-row sm:items-center sm:gap-4">
            <div class="flex-1 min-w-0">
              <div class="flex items-center gap-1.5">
                <span class="text-red-500 text-sm">✕</span>
                <span class="text-sm font-mono text-gray-700 dark:text-gray-300 truncate">{entry.path}</span>
              </div>
              <span class="text-xs text-gray-400">Deleted from source</span>
            </div>
            <div class="flex items-center gap-2 flex-shrink-0">
              <div class="flex rounded-md overflow-hidden border border-gray-200 dark:border-gray-600 text-xs">
                <button
                  onclick={() => setAction(i, 'keep')}
                  class="px-2.5 py-1.5 transition-colors {entry.action === 'keep' ? 'bg-green-600 text-white' : 'bg-white dark:bg-gray-800 text-gray-600 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700'}"
                >Keep</button>
                <button
                  onclick={() => setAction(i, 'delete')}
                  class="px-2.5 py-1.5 border-l border-gray-200 dark:border-gray-600 transition-colors {entry.action === 'delete' ? 'bg-red-600 text-white' : 'bg-white dark:bg-gray-800 text-gray-600 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700'}"
                >Delete</button>
                <button
                  onclick={() => setAction(i, 'move')}
                  class="px-2.5 py-1.5 border-l border-gray-200 dark:border-gray-600 transition-colors {entry.action === 'move' ? 'bg-blue-600 text-white' : 'bg-white dark:bg-gray-800 text-gray-600 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700'}"
                >Move</button>
              </div>
              {#if entry.action === 'move'}
                <button onclick={() => browseMoveDest(i)} class="btn-secondary text-xs py-1">
                  {entry.move_to ? '📂 ' + entry.move_to.split('/').pop() : 'Pick folder...'}
                </button>
              {/if}
            </div>
          </div>
        {/if}
      {/each}

      <!-- Other changes (added/modified — shown read-only) -->
      {#if changes.length > 0}
        <div class="px-4 py-2 bg-gray-50 dark:bg-gray-800/50 text-xs font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-wide">
          Other changes ({changes.length})
        </div>
        {#each entries as entry}
          {#if entry.kind !== 'deleted'}
            <div class="px-4 py-2.5 flex items-center gap-3">
              <span class="text-xs w-16 text-center px-1.5 py-0.5 rounded font-medium {entry.kind === 'added' ? 'bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400' : 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900/30 dark:text-yellow-400'}">
                {entry.kind === 'added' ? 'New' : 'Changed'}
              </span>
              <span class="text-sm font-mono text-gray-600 dark:text-gray-400 truncate">{entry.path}</span>
            </div>
          {/if}
        {/each}
      {/if}
    </div>

    <!-- Footer -->
    <div class="px-6 py-4 border-t border-gray-200 dark:border-gray-700 flex justify-end gap-3">
      <button onclick={onCancel} class="btn-secondary">Cancel</button>
      <button onclick={confirm} class="btn-primary">Apply & Run Backup</button>
    </div>
  </div>
</div>
