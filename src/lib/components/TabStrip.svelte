<script lang="ts">
  import type { Pane } from "../state/workspace.svelte";
  import { workspace } from "../state/workspace.svelte";

  interface Props {
    pane: Pane;
    index: number;
    onfocus: () => void;
  }

  let { pane, index, onfocus }: Props = $props();

  function onAuxClick(event: MouseEvent, tabIndex: number) {
    if (event.button === 1) {
      event.preventDefault();
      pane.closeTab(tabIndex);
    }
  }
</script>

<div class="tabbar" role="toolbar" tabindex="-1" aria-label="Pane tabs" onmousedown={onfocus}>
  <div class="strip" role="tablist" aria-label="Folder tabs">
    {#each pane.tabs as tab, tabIndex (tab.id)}
      <div
        class="tab"
        class:active={tabIndex === pane.active}
        role="tab"
        aria-selected={tabIndex === pane.active}
        tabindex="-1"
        title={tab.path}
        onclick={() => pane.selectTab(tabIndex)}
        onauxclick={(event) => onAuxClick(event, tabIndex)}
        onkeydown={(event) => {
          if (event.key === "Enter") pane.selectTab(tabIndex);
        }}
      >
        {#if tab.kind === "settings"}
          <svg class="tab-gear" viewBox="0 0 16 16" aria-hidden="true">
            <path d="M3 5h10M3 8h10M3 11h10" />
            <circle cx="6" cy="5" r="1.3" />
            <circle cx="10" cy="8" r="1.3" />
            <circle cx="7" cy="11" r="1.3" />
          </svg>
        {/if}
        <span class="label truncate">{tab.label}</span>
        {#if pane.tabs.length > 1}
          <button
            class="close"
            title="Close tab (Ctrl+W)"
            aria-label="Close tab"
            onclick={(event) => {
              event.stopPropagation();
              pane.closeTab(tabIndex);
            }}
          >
            <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M2.5 2.5l5 5M7.5 2.5l-5 5" /></svg>
          </button>
        {/if}
      </div>
    {/each}
  </div>

  <div class="actions">
    <button class="icon-btn small" title="New tab (Ctrl+T)" aria-label="New tab" onclick={() => pane.addTab()}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>
    </button>
    <button
      class="icon-btn small"
      title="Split pane (Ctrl+\)"
      aria-label="Split pane"
      onclick={() => workspace.addPane(pane.tab?.path)}
    >
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <rect x="2" y="3" width="12" height="10" rx="2" />
        <path d="M8 3v10" />
      </svg>
    </button>
    {#if workspace.panes.length > 1}
      <button
        class="icon-btn small"
        title="Close pane"
        aria-label="Close pane"
        onclick={() => workspace.closePane(index)}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>
      </button>
    {/if}
  </div>
</div>

<style>
  .tabbar {
    display: flex;
    align-items: stretch;
    height: 34px;
    padding: 0 6px 0 4px;
    gap: 4px;
    background: color-mix(in srgb, var(--bg-panel) 70%, transparent);
    border-bottom: 1px solid var(--border);
  }

  .strip {
    display: flex;
    align-items: stretch;
    gap: 2px;
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .strip::-webkit-scrollbar {
    display: none;
  }

  .tab {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 92px;
    max-width: 200px;
    padding: 0 8px 0 11px;
    border-radius: 7px 7px 0 0;
    color: var(--text-dim);
    position: relative;
    transition: background var(--dur) var(--ease), color var(--dur) var(--ease);
  }

  .tab:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  .tab.active {
    background: var(--bg-app);
    color: var(--text);
  }

  .tab.active::after {
    content: "";
    position: absolute;
    left: 10px;
    right: 10px;
    bottom: 0;
    height: 2px;
    border-radius: 2px;
    background: var(--accent);
  }

  .label {
    flex: 1;
    font-size: 12px;
  }

  .tab-gear {
    width: 12px;
    height: 12px;
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.2;
    stroke-linecap: round;
    opacity: 0.8;
  }

  .close {
    flex: none;
    width: 16px;
    height: 16px;
    display: grid;
    place-items: center;
    border-radius: 4px;
    color: var(--text-faint);
    opacity: 0;
  }

  .tab:hover .close,
  .tab.active .close {
    opacity: 1;
  }

  .close:hover {
    background: var(--bg-active);
    color: var(--text);
  }

  .close svg {
    width: 8px;
    height: 8px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.3;
    stroke-linecap: round;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 2px;
    flex: none;
  }

  .icon-btn.small {
    width: 24px;
    height: 24px;
  }

  .actions svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
