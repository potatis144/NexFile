<script lang="ts">
  import type { Drive } from "../ipc/api";
  import { settings } from "../state/settings.svelte";
  import { workspace } from "../state/workspace.svelte";
  import { formatBytes, samePath } from "../util/format";

  interface Props {
    drives: Drive[];
    currentPath: string;
    onnavigate: (path: string) => void;
    onpalette: () => void;
  }

  let { drives, currentPath, onnavigate, onpalette }: Props = $props();

  function driveActive(root: string): boolean {
    return currentPath.toLowerCase().startsWith(root.toLowerCase());
  }

  function usage(drive: Drive): number {
    if (!drive.total) return 0;
    return Math.min(100, Math.max(0, Math.round(((drive.total - drive.free) / drive.total) * 100)));
  }

  function addCurrent() {
    if (currentPath) settings.addFavorite(currentPath);
  }
</script>

<aside class="sidebar" style={`width:${settings.data.sidebarWidth}px`}>
  <div class="scroll">
    <section class="section">
      <header class="section-head">
        <span>Drives</span>
        <span class="count">{drives.length}</span>
      </header>
      {#each drives as drive (drive.path)}
        <button
          class="drive"
          class:active={driveActive(drive.path)}
          onclick={() => onnavigate(drive.path)}
          title={`${drive.label} - ${formatBytes(drive.free)} free`}
        >
          <span class="drive-icon">
            <svg viewBox="0 0 20 20" aria-hidden="true">
              <rect x="2.5" y="5" width="15" height="10" rx="2.5" />
              <circle cx="14" cy="10" r="1.4" />
              <path d="M6 10h4" />
            </svg>
          </span>
          <span class="drive-text">
            <span class="drive-label truncate">{drive.label}</span>
            <span class="drive-meta">{formatBytes(drive.free)} free of {formatBytes(drive.total)}</span>
          </span>
          <span class="usage" aria-hidden="true">
            <span class="usage-fill" style={`width:${usage(drive)}%`}></span>
          </span>
        </button>
      {/each}
    </section>

    <section class="section">
      <header class="section-head">
        <span>Favorites</span>
        <button class="icon-btn tiny" title="Add the current folder" aria-label="Add the current folder" onclick={addCurrent}>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>
        </button>
      </header>

      {#each settings.data.favorites as group (group.id)}
        <div class="group">
          <button class="group-head" onclick={() => settings.toggleGroup(group.id)}>
            <span class="group-chevron" class:collapsed={group.collapsed}>
              <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 4.5L6 8l3.5-3.5" /></svg>
            </span>
            <span class="group-name truncate">{group.name}</span>
            <span class="count">{group.items.length}</span>
          </button>

          {#if !group.collapsed}
            {#each group.items as item (item.path)}
              <div class="favorite" class:active={samePath(currentPath, item.path)}>
                <button class="favorite-main" title={item.path} onclick={() => onnavigate(item.path)}>
                  <span class="folder-icon">
                    <svg viewBox="0 0 20 20" aria-hidden="true">
                      <path d="M2.5 6.5A1.5 1.5 0 0 1 4 5h4l1.6 2H16a1.5 1.5 0 0 1 1.5 1.5v6A1.5 1.5 0 0 1 16 16H4a1.5 1.5 0 0 1-1.5-1.5z" />
                    </svg>
                  </span>
                  <span class="favorite-label truncate">{item.label}</span>
                </button>
                <button
                  class="remove"
                  title="Remove from favorites"
                  aria-label="Remove from favorites"
                  onclick={() => settings.removeFavorite(item.path)}
                >
                  <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M2.5 2.5l5 5M7.5 2.5l-5 5" /></svg>
                </button>
              </div>
            {/each}
          {/if}
        </div>
      {/each}
    </section>
  </div>

  <footer class="sidebar-foot">
    <button class="palette-btn" onclick={onpalette} title="Open the command palette">
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <circle cx="7" cy="7" r="4.5" />
        <path d="M10.5 10.5L14 14" />
      </svg>
      <span>Commands</span>
      <kbd>Ctrl K</kbd>
    </button>
    <button
      class="settings-btn"
      title="Settings (Ctrl+,)"
      aria-label="Open settings"
      onclick={() => workspace.openSettings()}
    >
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d="M3 5h10M3 8h10M3 11h10" />
        <circle cx="6" cy="5" r="1.3" />
        <circle cx="10" cy="8" r="1.3" />
        <circle cx="7" cy="11" r="1.3" />
      </svg>
    </button>
  </footer>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 186px;
    max-width: 360px;
    background: color-mix(in srgb, var(--bg-panel) 78%, transparent);
    border-right: 1px solid var(--border);
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 8px 8px 10px;
  }

  .section {
    margin-bottom: 14px;
  }

  .section-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 24px;
    padding: 0 6px;
    margin-bottom: 2px;
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--text-faint);
  }

  .count {
    font-size: 10px;
    font-weight: 500;
    color: var(--text-faint);
    opacity: 0.8;
  }

  .icon-btn.tiny {
    width: 20px;
    height: 20px;
  }

  .icon-btn.tiny svg,
  .remove svg,
  .group-chevron svg,
  .palette-btn svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .drive {
    position: relative;
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 7px 8px 10px;
    border-radius: 7px;
    text-align: left;
    transition: background var(--dur) var(--ease);
  }

  .drive:hover,
  .favorite:hover {
    background: var(--bg-hover);
  }

  .drive.active,
  .favorite.active {
    background: var(--bg-selected);
  }

  .drive-icon {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    background: var(--bg-active);
    color: var(--text-dim);
    flex: none;
  }

  .drive-icon svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.3;
  }

  .drive-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
    gap: 1px;
  }

  .drive-label {
    font-size: 12px;
    color: var(--text);
  }

  .drive-meta {
    font-size: 10.5px;
    color: var(--text-faint);
  }

  .usage {
    position: absolute;
    left: 39px;
    right: 10px;
    bottom: 5px;
    height: 2px;
    border-radius: 2px;
    background: var(--bg-active);
    overflow: hidden;
  }

  .usage-fill {
    display: block;
    height: 100%;
    border-radius: 2px;
    background: var(--accent);
    opacity: 0.75;
  }

  .group {
    margin-top: 2px;
  }

  .group-head {
    display: flex;
    align-items: center;
    gap: 5px;
    width: 100%;
    height: 24px;
    padding: 0 6px;
    border-radius: 5px;
    color: var(--text-dim);
    font-size: 11px;
    text-align: left;
  }

  .group-head:hover {
    background: var(--bg-hover);
  }

  .group-chevron {
    display: grid;
    place-items: center;
    width: 12px;
    flex: none;
    transition: transform var(--dur) var(--ease);
  }

  .group-chevron.collapsed {
    transform: rotate(-90deg);
  }

  .group-name {
    flex: 1;
  }

  .favorite {
    display: flex;
    align-items: center;
    border-radius: 7px;
  }

  .favorite-main {
    display: flex;
    align-items: center;
    gap: 9px;
    flex: 1;
    min-width: 0;
    height: 28px;
    padding: 0 6px 0 10px;
    text-align: left;
    color: var(--text);
    font-size: 12px;
  }

  .folder-icon {
    display: grid;
    place-items: center;
    width: 16px;
    height: 16px;
    color: var(--accent);
    opacity: 0.85;
    flex: none;
  }

  .folder-icon svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linejoin: round;
  }

  .favorite-label {
    flex: 1;
  }

  .remove {
    flex: none;
    width: 22px;
    height: 22px;
    margin-right: 3px;
    display: grid;
    place-items: center;
    border-radius: 5px;
    color: var(--text-faint);
    opacity: 0;
  }

  .favorite:hover .remove {
    opacity: 1;
  }

  .remove:hover {
    background: var(--bg-active);
    color: var(--text);
  }

  .sidebar-foot {
    flex: none;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px;
    border-top: 1px solid var(--border);
  }

  .palette-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
    min-width: 0;
    height: 30px;
    padding: 0 9px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--bg-input);
    color: var(--text-dim);
    font-size: 11.5px;
  }

  .settings-btn {
    flex: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--bg-input);
    color: var(--text-dim);
  }

  .settings-btn:hover {
    border-color: var(--border-strong);
    color: var(--text);
  }

  .settings-btn svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.2;
    stroke-linecap: round;
  }

  .palette-btn:hover {
    border-color: var(--border-strong);
    color: var(--text);
  }

  .palette-btn span {
    flex: 1;
    text-align: left;
  }

  .palette-btn kbd {
    font-family: var(--font-ui);
    font-size: 10px;
    color: var(--text-faint);
    border: 1px solid var(--border);
    border-radius: 4px;
    padding: 1px 4px;
  }
</style>
