<script>
  import { onMount, untrack } from 'svelte';
  import { pickFolder, detectDrives, detectOs } from './api.js';

  let { backup = null, onSave, onCancel } = $props();

  const isEdit = $derived(!!backup);

  // untrack: intentionally snapshot prop values once at mount, not reactive
  let name = $state(untrack(() => backup?.name ?? ''));
  let sourcePath = $state(untrack(() => backup?.source_path ?? ''));
  let destinationPath = $state(untrack(() => backup?.destination_path ?? ''));
  let os = $state(untrack(() => backup?.os ?? ''));
  let versionLimit = $state(untrack(() => backup?.version_history_limit ?? 5));
  let exclusions = $state(
    untrack(() => backup?.exclusions?.length ? backup.exclusions.join('\n') : 'node_modules\n.git\n*.DS_Store\n__pycache__\n.env')
  );
  let saving = $state(false);
  let drives = $state([]);
  let detectedDrive = $state(null);

  onMount(async () => {
    if (!os) os = await detectOs().catch(() => 'Unknown');
    drives = await detectDrives().catch(() => []);
    if (drives.length > 0 && !destinationPath) {
      detectedDrive = drives[0];
    }
  });

  $effect(() => {
    if (detectedDrive && name && !destinationPath) {
      destinationPath = `${detectedDrive.path.replace(/\/$/, '')}/Backups/${name}`;
    }
  });

  async function browseSource() {
    const p = await pickFolder('Select Source Folder');
    if (p) sourcePath = p;
  }

  async function browseDestination() {
    const p = await pickFolder('Select Destination Folder');
    if (p) destinationPath = p;
  }

  async function handleSubmit(e) {
    e.preventDefault();
    if (!name.trim() || !sourcePath.trim() || !destinationPath.trim()) return;
    saving = true;
    try {
      const input = {
        ...(isEdit ? { id: backup.id } : {}),
        name: name.trim(),
        source_path: sourcePath.trim(),
        destination_path: destinationPath.trim(),
        os,
        version_history_limit: Number(versionLimit),
        exclusions: exclusions.split('\n').map(s => s.trim()).filter(Boolean),
      };
      await onSave(input);
    } finally {
      saving = false;
    }
  }
</script>

<div role="dialog" aria-modal="true" aria-label="Backup form" tabindex="-1" class="fixed inset-0 bg-black/40 z-50 flex items-center justify-center p-4" onclick={onCancel} onkeydown={(e) => e.key === 'Escape' && onCancel()}>
  <div class="card w-full max-w-lg max-h-[90vh] overflow-y-auto shadow-xl" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()} role="presentation">
    <div class="flex items-center justify-between px-6 py-4 border-b border-gray-200 dark:border-gray-700">
      <h2 class="text-base font-semibold text-gray-900 dark:text-gray-100">
        {isEdit ? 'Edit Backup' : 'New Backup'}
      </h2>
      <button aria-label="Close form" onclick={onCancel} class="btn-ghost p-1.5 rounded-md">
        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/>
        </svg>
      </button>
    </div>

    <form onsubmit={handleSubmit} class="p-6 space-y-4">
      <!-- Name -->
      <div>
        <label class="label" for="bname">Backup Name <span class="text-red-500">*</span></label>
        <input id="bname" class="input" bind:value={name} placeholder="e.g. Work Documents" required />
      </div>

      <!-- Source -->
      <div>
        <label class="label" for="src">Source Folder <span class="text-red-500">*</span></label>
        <div class="flex gap-2">
          <input id="src" class="input" bind:value={sourcePath} placeholder="/Users/me/Documents" required />
          <button type="button" onclick={browseSource} class="btn-secondary flex-shrink-0">Browse</button>
        </div>
      </div>

      <!-- Destination -->
      <div>
        <label class="label" for="dst">Destination Folder <span class="text-red-500">*</span></label>
        {#if drives.length > 0 && detectedDrive}
          <p class="text-xs text-green-600 dark:text-green-400 mb-1">
            Detected external drive: <strong>{detectedDrive.label}</strong> ({detectedDrive.path}) — path pre-filled below, confirm or change.
          </p>
        {:else if drives.length === 0}
          <p class="text-xs text-amber-600 dark:text-amber-400 mb-1">No external drives detected. Enter path manually or Browse.</p>
        {/if}
        <div class="flex gap-2">
          <input id="dst" class="input" bind:value={destinationPath} placeholder="/Volumes/USB/Backups/name" required />
          <button type="button" onclick={browseDestination} class="btn-secondary flex-shrink-0">Browse</button>
        </div>
        {#if drives.length > 1}
          <div class="mt-2 flex flex-wrap gap-1">
            <span class="text-xs text-gray-500">Other drives:</span>
            {#each drives.slice(1) as drv}
              <button
                type="button"
                onclick={() => { detectedDrive = drv; destinationPath = `${drv.path.replace(/\/$/, '')}/Backups/${name}`; }}
                class="text-xs px-2 py-0.5 rounded bg-gray-100 dark:bg-gray-700 hover:bg-blue-100 dark:hover:bg-blue-900/30 text-gray-600 dark:text-gray-300"
              >{drv.label}</button>
            {/each}
          </div>
        {/if}
      </div>

      <!-- OS -->
      <div>
        <label class="label" for="bos">Operating System</label>
        <select id="bos" class="input" bind:value={os}>
          <option>macOS</option>
          <option>Linux</option>
          <option>Windows</option>
        </select>
      </div>

      <!-- Version limit -->
      <div>
        <label class="label" for="vlimit">Version History Limit</label>
        <input id="vlimit" class="input" type="number" min="1" max="50" bind:value={versionLimit} />
        <p class="text-xs text-gray-400 mt-1">Maximum number of past versions to keep per backup.</p>
      </div>

      <!-- Exclusions -->
      <div>
        <label class="label" for="excl">Exclusions (one per line)</label>
        <textarea
          id="excl"
          class="input font-mono text-xs"
          rows="5"
          bind:value={exclusions}
          placeholder="node_modules&#10;.git&#10;*.DS_Store"
        ></textarea>
        <p class="text-xs text-gray-400 mt-1">Glob patterns to exclude from backup (e.g. <code>*.tmp</code>, <code>node_modules</code>).</p>
      </div>

      <div class="flex justify-end gap-3 pt-2">
        <button type="button" onclick={onCancel} class="btn-secondary">Cancel</button>
        <button type="submit" disabled={saving} class="btn-primary disabled:opacity-60">
          {#if saving}Saving...{:else}{isEdit ? 'Save Changes' : 'Create Backup'}{/if}
        </button>
      </div>
    </form>
  </div>
</div>
