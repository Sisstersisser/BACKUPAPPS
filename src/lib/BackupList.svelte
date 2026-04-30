<script>
  import { backups, selectedBackupId, formatDate } from './store.js';

  let { onNew } = $props();

  function selectBackup(id) {
    selectedBackupId.set(id);
  }
</script>

<aside class="flex flex-col w-72 min-w-[220px] border-r border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 h-full">
  <div class="flex items-center justify-between px-4 py-3 border-b border-gray-200 dark:border-gray-700">
    <span class="text-xs font-semibold text-gray-500 dark:text-gray-400 uppercase tracking-widest">Backups</span>
    <button
      onclick={onNew}
      class="w-7 h-7 flex items-center justify-center rounded-md bg-blue-600 text-white hover:bg-blue-700 transition-colors text-lg leading-none"
      title="New backup"
    >+</button>
  </div>

  <div class="flex-1 overflow-y-auto">
    {#if $backups.length === 0}
      <div class="flex flex-col items-center justify-center h-full text-gray-400 dark:text-gray-500 px-4 py-12 text-center">
        <svg class="w-10 h-10 mb-3 opacity-40" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5"
                d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z"/>
        </svg>
        <p class="text-sm">No backups yet</p>
        <p class="text-xs mt-1">Click + to create one</p>
      </div>
    {:else}
      {#each $backups as backup (backup.id)}
        <button
          onclick={() => selectBackup(backup.id)}
          class="w-full text-left px-4 py-3 flex flex-col gap-0.5 hover:bg-gray-50 dark:hover:bg-gray-700/50 transition-colors border-b border-gray-100 dark:border-gray-700/50
                 {$selectedBackupId === backup.id ? 'bg-blue-50 dark:bg-blue-900/30 border-l-2 border-l-blue-500' : ''}"
        >
          <div class="flex items-center gap-2 min-w-0">
            <svg class="w-4 h-4 text-blue-500 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                    d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z"/>
            </svg>
            <span class="text-sm font-medium text-gray-800 dark:text-gray-100 truncate">{backup.name}</span>
          </div>
          <div class="flex items-center gap-2 pl-6">
            <span class="text-[11px] text-gray-400 dark:text-gray-500">
              {formatDate(backup.last_updated ?? backup.created_at)}
            </span>
            <span class="text-[10px] px-1.5 py-0.5 rounded bg-gray-100 dark:bg-gray-700 text-gray-500 dark:text-gray-400">
              {backup.os}
            </span>
          </div>
        </button>
      {/each}
    {/if}
  </div>
</aside>
