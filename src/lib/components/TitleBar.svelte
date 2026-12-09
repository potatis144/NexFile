<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";

  const win = getCurrentWindow();
  let maximized = $state(false);

  onMount(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;

    const sync = () => {
      win
        .isMaximized()
        .then((value) => {
          if (!disposed) maximized = value;
        })
        .catch(() => {});
    };

    sync();
    win
      .onResized(sync)
      .then((off) => {
        if (disposed) off();
        else unlisten = off;
      })
      .catch(() => {});

    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  const minimize = () => win.minimize().catch(() => {});
  const toggleMaximize = () => win.toggleMaximize().catch(() => {});
  const close = () => win.close().catch(() => {});
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="brand" data-tauri-drag-region>
    <svg class="mark" viewBox="0 0 24 24" aria-hidden="true">
      <rect x="1" y="1" width="22" height="22" rx="6.5" fill="#152238" />
      <path
        d="M7 17V7l10 10V7"
        fill="none"
        stroke="#e9f2ff"
        stroke-width="2.1"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
      <path
        d="M7 7l10 10"
        fill="none"
        stroke="var(--accent)"
        stroke-width="1.5"
        opacity="0.85"
      />
    </svg>
    <span class="name">NexFile</span>
  </div>

  <div class="drag" data-tauri-drag-region role="presentation" ondblclick={toggleMaximize}></div>

  <div class="controls">
    <button class="win-btn" onclick={minimize} title="Minimize" aria-label="Minimize">
      <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M2 5h6" /></svg>
    </button>
    <button
      class="win-btn"
      onclick={toggleMaximize}
      title={maximized ? "Restore" : "Maximize"}
      aria-label={maximized ? "Restore" : "Maximize"}
    >
      {#if maximized}
        <svg viewBox="0 0 10 10" aria-hidden="true">
          <rect x="2" y="3.5" width="4.5" height="4.5" />
          <path d="M3.5 3.5V2h4.5v4.5H6.5" />
        </svg>
      {:else}
        <svg viewBox="0 0 10 10" aria-hidden="true"><rect x="2" y="2" width="6" height="6" /></svg>
      {/if}
    </button>
    <button class="win-btn close" onclick={close} title="Close" aria-label="Close">
      <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M2.2 2.2l5.6 5.6M7.8 2.2L2.2 7.8" /></svg>
    </button>
  </div>
</header>

<style>
  .titlebar {
    display: flex;
    align-items: center;
    height: 38px;
    padding-left: 12px;
    background: color-mix(in srgb, var(--bg-panel) 55%, transparent);
    border-bottom: 1px solid var(--border);
    user-select: none;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
  }

  .mark {
    width: 18px;
    height: 18px;
  }

  .name {
    font-family: var(--font-display);
    font-size: 12.5px;
    font-weight: 600;
    letter-spacing: 0.2px;
    color: var(--text);
  }

  .drag {
    flex: 1;
    height: 100%;
  }

  .controls {
    display: flex;
    height: 100%;
  }

  .win-btn {
    width: 46px;
    height: 100%;
    display: grid;
    place-items: center;
    color: var(--text-dim);
    transition: background var(--dur) var(--ease), color var(--dur) var(--ease);
  }

  .win-btn svg {
    width: 10px;
    height: 10px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.1;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .win-btn:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  .win-btn.close:hover {
    background: #c42b1c;
    color: #fff;
  }
</style>
