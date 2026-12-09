<script lang="ts">
  import type { Drive } from "../ipc/api";
  import { settings } from "../state/settings.svelte";
  import { workspace } from "../state/workspace.svelte";
  import { formatBytes } from "../util/format";

  interface Props {
    drives: Drive[];
  }

  let { drives }: Props = $props();

  const tab = $derived(workspace.panes[workspace.activePane]?.tab);
  const selectedBytes = $derived.by(() => {
    const current = tab;
    if (!current) return 0;
    void current.listing.revision;
    return current.selectedBytes();
  });
  const drive = $derived.by(() => {
    const current = tab;
    if (!current) return undefined;
    const path = current.path.toLowerCase();
    return drives.find((entry) => path.startsWith(entry.path.toLowerCase()));
  });
</script>

<footer class="statusbar">
  {#if tab}
    {#if tab.kind === "settings"}
      <span class="stat">Settings</span>
    {:else}
      <span class="stat">{tab.listing.total} items</span>
      {#if tab.selection.size}
        <span class="dot">·</span>
        <span class="stat">{tab.selection.size} selected</span>
        {#if selectedBytes > 0}
          <span class="dot">·</span>
          <span class="stat dim">{formatBytes(selectedBytes)}</span>
        {/if}
      {/if}
      {#if tab.listing.loading}
        <span class="pulse" aria-label="Loading"></span>
      {/if}
    {/if}
  {:else}
    <span class="stat dim">Starting…</span>
  {/if}

  <span class="spacer"></span>

  {#if drive}
    <span class="stat dim">{formatBytes(drive.free)} free of {formatBytes(drive.total)}</span>
    <span class="dot">·</span>
  {/if}

  <button
    class="icon-btn tiny"
    title="Toggle light and dark"
    aria-label="Toggle light and dark"
    onclick={() => settings.toggleTheme()}
  >
    {#if settings.data.theme === "light"}
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <circle cx="8" cy="8" r="3.2" />
        <path d="M8 1.5v1.6M8 12.9v1.6M1.5 8h1.6M12.9 8h1.6M3.4 3.4l1.1 1.1M11.5 11.5l1.1 1.1M12.6 3.4l-1.1 1.1M4.5 11.5l-1.1 1.1" />
      </svg>
    {:else}
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d="M13.2 9.6A5.6 5.6 0 1 1 6.4 2.8a4.6 4.6 0 0 0 6.8 6.8z" />
      </svg>
    {/if}
  </button>
</footer>

<style>
  .statusbar {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 6px 0 12px;
    border-top: 1px solid var(--border);
    background: color-mix(in srgb, var(--bg-panel) 60%, transparent);
    font-size: 10.5px;
    color: var(--text-dim);
    user-select: none;
  }

  .stat {
    white-space: nowrap;
  }

  .dot {
    color: var(--text-faint);
  }

  .dim {
    color: var(--text-faint);
  }

  .spacer {
    flex: 1;
  }

  .icon-btn.tiny {
    width: 22px;
    height: 22px;
  }

  .icon-btn.tiny svg {
    width: 13px;
    height: 13px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .pulse {
    width: 8px;
    height: 8px;
    margin-left: 2px;
    border-radius: 50%;
    background: var(--accent);
    animation: pulse 1.1s ease-in-out infinite;
  }

  @keyframes pulse {
    0%,
    100% {
      opacity: 0.25;
      transform: scale(0.8);
    }
    50% {
      opacity: 0.9;
      transform: scale(1);
    }
  }
</style>
