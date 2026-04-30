<script>
  import { onMount } from 'svelte';
  import '../app.css';

  import BackupList from '$lib/BackupList.svelte';
  import BackupDetails from '$lib/BackupDetails.svelte';
  import BackupForm from '$lib/BackupForm.svelte';
  import DiffViewer from '$lib/DiffViewer.svelte';
  import VersionHistory from '$lib/VersionHistory.svelte';
  import Settings from '$lib/Settings.svelte';

  import {
    backups, selectedBackupId, selectedBackup, error, theme, setError
  } from '$lib/store.js';
  import {
    listBackups, createBackup, updateBackup, deleteBackup, applyBackup, getSettings
  } from '$lib/api.js';

  // Modal state
  let showForm = $state(false);
  let editingBackup = $state(null);
  let pendingDiff = $state(null);
  let showHistory = $state(null);
  let showSettings = $state(false);
  let runningBackup = $state(false);
  let successMsg = $state(null);

  onMount(async () => {
    await loadBackups();
    try {
      const s = await getSettings();
      theme.set(s.theme);
      applyTheme(s.theme);
    } catch {}
  });

  async function loadBackups() {
    try {
      const list = await listBackups();
      backups.set(list);
    } catch (e) {
      setError('Failed to load backups: ' + e);
    }
  }

  function applyTheme(t) {
    if (t === 'dark') {
      document.documentElement.classList.add('dark');
    } else {
      document.documentElement.classList.remove('dark');
    }
  }

  $effect(() => {
    applyTheme($theme);
  });

  // New backup
  function openNewForm() {
    editingBackup = null;
    showForm = true;
  }

  // Edit backup
  function openEditForm(backup) {
    editingBackup = backup;
    showForm = true;
  }

  async function handleSaveBackup(input) {
    try {
      if (editingBackup) {
        const updated = await updateBackup(input);
        backups.update(list => list.map(b => b.id === updated.id ? updated : b));
        selectedBackupId.set(updated.id);
      } else {
        const created = await createBackup(input);
        backups.update(list => [...list, created]);
        selectedBackupId.set(created.id);
      }
      showForm = false;
    } catch (e) {
      setError('Save failed: ' + e);
    }
  }

  // Delete backup
  async function handleDelete(backup) {
    if (!confirm(`Delete backup "${backup.name}"? This only removes the profile, not the files on disk.`)) return;
    try {
      await deleteBackup(backup.id);
      backups.update(list => list.filter(b => b.id !== backup.id));
      selectedBackupId.set(null);
    } catch (e) {
      setError('Delete failed: ' + e);
    }
  }

  // Run backup flow: receives dry-run diff from BackupDetails
  function handleDiffReady(diff) {
    pendingDiff = diff;
  }

  async function handleConfirmDiff(entries) {
    if (!$selectedBackup) return;
    pendingDiff = null;
    runningBackup = true;
    try {
      await applyBackup({ backup_id: $selectedBackup.id, entries });
      await loadBackups();
      successMsg = `Backup "${$selectedBackup?.name}" completed successfully.`;
      setTimeout(() => successMsg = null, 4000);
    } catch (e) {
      setError('Backup failed: ' + e);
    } finally {
      runningBackup = false;
    }
  }

  function handleCancelDiff() {
    pendingDiff = null;
  }
</script>

<div class="flex flex-col h-screen select-none overflow-hidden">
  <!-- Top Bar -->
  <header class="flex items-center gap-3 px-4 py-2.5 bg-white dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700 shadow-sm flex-shrink-0">
    <svg class="w-5 h-5 text-blue-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
            d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12"/>
    </svg>
    <span class="font-semibold text-gray-800 dark:text-gray-100 text-sm tracking-wide">BackupApp</span>

    <div class="flex-1"></div>

    <!-- Refresh -->
    <button onclick={loadBackups} class="btn-ghost text-xs gap-1">
      <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
              d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"/>
      </svg>
      Refresh
    </button>

    <!-- Settings -->
    <button aria-label="Open settings" onclick={() => showSettings = true} class="btn-ghost">
      <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
              d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z"/>
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"/>
      </svg>
    </button>
  </header>

  <!-- Error banner -->
  {#if $error}
    <div class="flex items-center gap-2 px-4 py-2.5 bg-red-50 dark:bg-red-900/30 border-b border-red-200 dark:border-red-800 text-sm text-red-700 dark:text-red-300 flex-shrink-0">
      <svg class="w-4 h-4 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20">
        <path fill-rule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-7 4a1 1 0 11-2 0 1 1 0 012 0zm-1-9a1 1 0 00-1 1v4a1 1 0 102 0V6a1 1 0 00-1-1z" clip-rule="evenodd"/>
      </svg>
      {$error}
    </div>
  {/if}

  <!-- Success banner -->
  {#if successMsg}
    <div class="flex items-center gap-2 px-4 py-2.5 bg-green-50 dark:bg-green-900/30 border-b border-green-200 dark:border-green-800 text-sm text-green-700 dark:text-green-300 flex-shrink-0">
      <svg class="w-4 h-4 flex-shrink-0" fill="currentColor" viewBox="0 0 20 20">
        <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd"/>
      </svg>
      {successMsg}
    </div>
  {/if}

  <!-- Running indicator -->
  {#if runningBackup}
    <div class="flex items-center gap-2 px-4 py-2 bg-blue-50 dark:bg-blue-900/30 border-b border-blue-200 dark:border-blue-800 text-sm text-blue-700 dark:text-blue-300 flex-shrink-0">
      <svg class="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
        <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"/>
        <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z"/>
      </svg>
      Running backup...
    </div>
  {/if}

  <!-- Main layout -->
  <div class="flex flex-1 min-h-0">
    <BackupList onNew={openNewForm} />
    <BackupDetails
      onEdit={openEditForm}
      onDelete={handleDelete}
      onRunBackup={handleDiffReady}
      onViewHistory={(b) => showHistory = b}
    />
  </div>

  <!-- Modals -->
  {#if showForm}
    <BackupForm
      backup={editingBackup}
      onSave={handleSaveBackup}
      onCancel={() => showForm = false}
    />
  {/if}

  {#if pendingDiff}
    <DiffViewer
      diff={pendingDiff}
      onConfirm={handleConfirmDiff}
      onCancel={handleCancelDiff}
    />
  {/if}

  {#if showHistory}
    <VersionHistory
      backup={showHistory}
      onClose={() => showHistory = null}
    />
  {/if}

  {#if showSettings}
    <Settings onClose={() => showSettings = false} />
  {/if}
</div>
