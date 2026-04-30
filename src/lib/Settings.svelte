<script>
  import { onMount } from 'svelte';
  import { getSettings, saveSettings } from './api.js';
  import { formatBytes } from './store.js';

  let { onClose } = $props();

  let limitGb = $state(50);
  let theme = $state('light');
  let saving = $state(false);
  let saved = $state(false);
  let loading = $state(true);

  onMount(async () => {
    try {
      const s = await getSettings();
      limitGb = s.global_storage_limit_gb;
      theme = s.theme;
    } finally {
      loading = false;
    }
  });

  async function handleSave(e) {
    e.preventDefault();
    saving = true;
    try {
      await saveSettings({ global_storage_limit_gb: Number(limitGb), theme });
      saved = true;
      setTimeout(() => saved = false, 2000);
    } catch (err) {
      alert('Error saving settings: ' + err);
    } finally {
      saving = false;
    }
  }
</script>

<div role="dialog" aria-modal="true" aria-label="Settings" tabindex="-1" class="fixed inset-0 bg-black/40 z-50 flex items-center justify-center p-4" onclick={onClose} onkeydown={(e) => e.key === 'Escape' && onClose()}>
  <div class="card w-full max-w-md shadow-xl" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()} role="presentation">
    <div class="flex items-center justify-between px-6 py-4 border-b border-gray-200 dark:border-gray-700">
      <h2 class="text-base font-semibold text-gray-900 dark:text-gray-100">Settings</h2>
      <button aria-label="Close settings" onclick={onClose} class="btn-ghost p-1.5">
        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/>
        </svg>
      </button>
    </div>

    {#if loading}
      <div class="p-8 flex justify-center">
        <svg class="w-5 h-5 animate-spin text-blue-500" fill="none" viewBox="0 0 24 24">
          <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"/>
          <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z"/>
        </svg>
      </div>
    {:else}
      <form onsubmit={handleSave} class="p-6 space-y-5">
        <div>
          <label class="label" for="storelimit">Global Version Storage Limit (GB)</label>
          <input
            id="storelimit"
            class="input"
            type="number"
            min="1"
            max="10000"
            step="1"
            bind:value={limitGb}
          />
          <p class="text-xs text-gray-400 mt-1">
            Total size of all stored versions across all backups. Current limit: {formatBytes(limitGb * 1_073_741_824)}.
          </p>
        </div>

        <div>
          <label class="label" for="theme">Theme</label>
          <select id="theme" class="input" bind:value={theme}>
            <option value="light">Light</option>
            <option value="dark">Dark</option>
          </select>
        </div>

        <div class="flex justify-end gap-3">
          <button type="button" onclick={onClose} class="btn-secondary">Close</button>
          <button type="submit" disabled={saving} class="btn-primary disabled:opacity-60">
            {#if saved}Saved ✓{:else if saving}Saving...{:else}Save{/if}
          </button>
        </div>
      </form>
    {/if}
  </div>
</div>
