<script lang="ts">
  import { onMount } from "svelte";
  import {
    applyIntegration,
    integrationStatus,
    integrationTest,
    restoreIntegration,
    type IntegrationStatus,
  } from "../ipc/api";
  import { integration } from "../state/integration.svelte";
  import { ui } from "../state/ui.svelte";

  let status = $state<IntegrationStatus | null>(null);
  let contextMenu = $state(true);
  let folderHandler = $state(false);
  let startup = $state(false);
  let loading = $state(true);
  let busy = $state(false);
  let error = $state("");
  let note = $state("");

  onMount(load);

  async function load() {
    loading = true;
    error = "";
    try {
      const next = await integrationStatus();
      applyStatus(next);
    } catch (cause) {
      error = typeof cause === "string" ? cause : "Could not read the integration state";
    } finally {
      loading = false;
    }
  }

  function applyStatus(next: IntegrationStatus) {
    status = next;
    contextMenu = next.contextMenu;
    folderHandler = next.folderHandler;
    startup = next.startup;
  }

  async function apply() {
    busy = true;
    error = "";
    note = "";
    try {
      const next = await applyIntegration({ contextMenu, folderHandler, startup });
      applyStatus(next);
      note = folderHandler
        ? "Applied. Double-click a desktop folder to test; use Restore defaults if it still opens Explorer."
        : "Applied.";
    } catch (cause) {
      error = typeof cause === "string" ? cause : "Could not apply the integration settings";
    } finally {
      busy = false;
    }
  }

  async function restoreDefaults() {
    busy = true;
    error = "";
    note = "";
    try {
      const next = await restoreIntegration();
      applyStatus(next);
      note = "Explorer defaults restored.";
    } catch (cause) {
      error = typeof cause === "string" ? cause : "Could not restore Explorer defaults";
    } finally {
      busy = false;
    }
  }

  async function runTest() {
    busy = true;
    error = "";
    try {
      const path = await integrationTest();
      ui.notify(`Opened test folder: ${path}`);
      note = "A test folder was opened. Close this dialog to see where it went.";
    } catch (cause) {
      error = typeof cause === "string" ? cause : "Could not run the test";
    } finally {
      busy = false;
    }
  }

  function close() {
    if (busy) return;
    integration.closeDialog();
  }
</script>

<svelte:window
  onkeydown={(event) => {
    if (event.key === "Escape") close();
  }}
/>

<div
  class="backdrop"
  role="presentation"
  onmousedown={(event) => {
    if (event.target === event.currentTarget) close();
  }}
>
  <div class="dialog" role="dialog" aria-modal="true" aria-label="Windows integration">
    <header>
      <div>
        <h2>Windows integration</h2>
        <p class="sub">Choose how NexFile hooks into Explorer. Everything here is per-user and reversible.</p>
      </div>
      <button class="icon-btn" aria-label="Close" title="Close" onclick={close}>
        <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M2.5 2.5l5 5M7.5 2.5l-5 5" /></svg>
      </button>
    </header>

    {#if loading}
      <p class="loading">Reading integration state…</p>
    {:else}
      <div class="option">
        <div class="meta">
          <span class="label">Open in NexFile from Explorer</span>
          <span class="hint">Adds a context menu entry to folders, folder backgrounds and drives.</span>
        </div>
        <button
          class="switch"
          class:on={contextMenu}
          role="switch"
          aria-checked={contextMenu}
          aria-label="Open in NexFile from Explorer context menus"
          onclick={() => (contextMenu = !contextMenu)}
        >
          <span></span>
        </button>
      </div>

      <div class="option">
        <div class="meta">
          <span class="label">Use NexFile when opening folders</span>
          <span class="hint">
            Experimental. Sets NexFile as the default open action for shell folders. Special shell
            locations are handed back to Explorer.
          </span>
        </div>
        <button
          class="switch"
          class:on={folderHandler}
          role="switch"
          aria-checked={folderHandler}
          aria-label="Use NexFile when opening folders"
          onclick={() => (folderHandler = !folderHandler)}
        >
          <span></span>
        </button>
      </div>

      {#if folderHandler}
        <div class="warning">
          Windows has no official default-file-manager setting. This changes the open verb for
          <strong>Folder</strong>, <strong>Directory</strong> and <strong>Drive</strong>. Win+E, the
          taskbar icon and Open/Save dialogs still use Explorer. If anything looks wrong, press
          <strong>Restore defaults</strong>.
        </div>
      {/if}

      <div class="option">
        <div class="meta">
          <span class="label">Start NexFile with Windows</span>
          <span class="hint">Adds NexFile to this user's startup entries.</span>
        </div>
        <button
          class="switch"
          class:on={startup}
          role="switch"
          aria-checked={startup}
          aria-label="Start NexFile with Windows"
          onclick={() => (startup = !startup)}
        >
          <span></span>
        </button>
      </div>

      {#if status}
        <div class="status">
          <span class:on={status.contextMenu}>Context menu {status.contextMenu ? "on" : "off"}</span>
          <span class:on={status.folderHandler}>Folder opens {status.folderHandler ? "on" : "off"}</span>
          <span class:on={status.startup}>Startup {status.startup ? "on" : "off"}</span>
        </div>
        <p class="exe truncate" title={status.exePath}>{status.exePath}</p>
      {/if}

      {#if note}
        <p class="note">{note}</p>
      {/if}
      {#if error}
        <p class="error">{error}</p>
      {/if}
    {/if}

    <footer>
      <button class="btn" onclick={restoreDefaults} disabled={busy}>Restore defaults</button>
      <span class="spacer"></span>
      <button class="btn" onclick={runTest} disabled={busy}>Test</button>
      <button class="btn" onclick={close} disabled={busy}>Close</button>
      <button class="btn primary" onclick={apply} disabled={busy || loading}>
        {busy ? "Working…" : "Apply"}
      </button>
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 75;
    display: grid;
    place-items: center;
    padding: 24px;
    background: color-mix(in srgb, #000 38%, transparent);
    backdrop-filter: blur(6px);
  }

  .dialog {
    width: min(620px, calc(100vw - 48px));
    max-height: calc(100vh - 48px);
    overflow-y: auto;
    padding: 20px;
    border-radius: 13px;
    border: 1px solid var(--border-strong);
    background: var(--bg-elev);
    box-shadow: var(--shadow-2);
  }

  header {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    margin-bottom: 14px;
  }

  header > div {
    flex: 1;
  }

  h2 {
    margin: 0 0 4px;
    font-family: var(--font-display);
    font-size: 15px;
    font-weight: 600;
    color: var(--text);
  }

  .sub {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.45;
    color: var(--text-faint);
  }

  .icon-btn svg {
    width: 10px;
    height: 10px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.3;
    stroke-linecap: round;
  }

  .option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    padding: 11px 0;
    border-top: 1px solid var(--border);
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .label {
    font-size: 12.5px;
    color: var(--text);
  }

  .hint {
    font-size: 11px;
    line-height: 1.4;
    color: var(--text-faint);
  }

  .warning {
    margin: 2px 0 8px;
    padding: 10px 12px;
    border-radius: 8px;
    border: 1px solid color-mix(in srgb, #ffb86c 35%, transparent);
    background: color-mix(in srgb, #ffb86c 9%, transparent);
    color: color-mix(in srgb, #ffcf99 80%, var(--text));
    font-size: 11px;
    line-height: 1.5;
  }

  .switch {
    position: relative;
    width: 34px;
    height: 19px;
    flex: none;
    border-radius: 10px;
    background: var(--bg-active);
    border: 1px solid var(--border-strong);
    transition: background var(--dur) var(--ease);
  }

  .switch span {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 13px;
    height: 13px;
    border-radius: 50%;
    background: var(--text-dim);
    transition: transform var(--dur) var(--ease), background var(--dur) var(--ease);
  }

  .switch.on {
    background: var(--accent);
    border-color: transparent;
  }

  .switch.on span {
    transform: translateX(15px);
    background: var(--accent-contrast);
  }

  .status {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    margin-top: 14px;
    padding-top: 12px;
    border-top: 1px solid var(--border);
    font-size: 10.5px;
    color: var(--text-faint);
  }

  .status .on {
    color: var(--ok);
  }

  .exe {
    margin: 6px 0 0;
    font-family: var(--font-mono);
    font-size: 10px;
    color: var(--text-faint);
  }

  .note {
    margin: 10px 0 0;
    font-size: 11px;
    color: var(--ok);
  }

  .error {
    margin: 10px 0 0;
    font-size: 11px;
    color: var(--danger);
  }

  .loading {
    padding: 20px 0;
    font-size: 12px;
    color: var(--text-faint);
  }

  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 16px;
    padding-top: 14px;
    border-top: 1px solid var(--border);
  }

  .spacer {
    flex: 1;
  }
</style>
