<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { transferPaths } from "./lib/actions";
  import {
    getKnownFolders,
    listDrives,
    loadState,
    readClipboardText,
    saveState,
    type Drive,
    type TransferDone,
    type TransferProgress,
  } from "./lib/ipc/api";
  import { dialog } from "./lib/state/dialog.svelte";
  import { drag } from "./lib/state/drag.svelte";
  import { settings } from "./lib/state/settings.svelte";
  import { transfers } from "./lib/state/transfers.svelte";
  import { ui } from "./lib/state/ui.svelte";
  import type { MenuItem } from "./lib/state/ui.svelte";
  import {
    workspace,
    type SessionSnapshot,
  } from "./lib/state/workspace.svelte";
  import type { PaneApi } from "./lib/types";
  import { samePath } from "./lib/util/format";
  import CommandPalette from "./lib/components/CommandPalette.svelte";
  import ContextMenu from "./lib/components/ContextMenu.svelte";
  import DialogHost from "./lib/components/DialogHost.svelte";
  import Pane from "./lib/components/Pane.svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import StatusBar from "./lib/components/StatusBar.svelte";
  import TitleBar from "./lib/components/TitleBar.svelte";
  import TransferPanel from "./lib/components/TransferPanel.svelte";

  let drives = $state<Drive[]>([]);
  let ready = $state(false);
  let paletteOpen = $state(false);
  const paneApis = new Map<string, PaneApi>();

  $effect(() => {
    const theme = settings.data.theme;
    const tone = settings.data.tone;
    const accent = settings.data.accent;
    const useWindowsAccent = settings.data.useWindowsAccent;
    const transparency = settings.data.transparency;
    const animations = settings.data.animations;
    const uiFont = settings.data.uiFont;
    const monoFont = settings.data.monoFont;
    const systemDark = settings.system.dark;
    void theme;
    void tone;
    void accent;
    void useWindowsAccent;
    void transparency;
    void animations;
    void uiFont;
    void monoFont;
    void systemDark;
    if (settings.ready) settings.applyTheme();
  });

  $effect(() => {
    if (!ready) return;
    const revision = workspace.revision;
    void revision;
    const handle = setTimeout(() => {
      void saveState("session", workspace.snapshot());
    }, 550);
    return () => clearTimeout(handle);
  });

  onMount(() => {
    let disposed = false;
    const disposers: Array<() => void> = [];

    void (async () => {
      await settings.load();
      const [driveList, known] = await Promise.all([
        listDrives().catch(() => [] as Drive[]),
        getKnownFolders().catch(() => null),
      ]);
      if (disposed) return;
      drives = driveList;
      if (known) settings.initFavorites(known);
      const session = settings.data.restoreSession
        ? await loadState<SessionSnapshot>("session").catch(() => null)
        : null;
      if (disposed) return;
      const fallback =
        settings.data.lastPath || known?.home || driveList[0]?.path || "C:\\";
      workspace.initFrom(session, fallback);
      ready = true;
    })();

    const driveTimer = setInterval(() => {
      void listDrives()
        .then((value) => {
          if (!disposed) drives = value;
        })
        .catch(() => {});
    }, 30000);
    disposers.push(() => clearInterval(driveTimer));

    void listen<{ watchId: number }>("fs:changed", (event) => {
      const id = event.payload.watchId;
      for (const pane of workspace.panes) {
        for (const tab of pane.tabs) {
          if (tab.watchId === id) tab.refresh();
        }
      }
    }).then((off) => {
      if (disposed) off();
      else disposers.push(off);
    });

    void listen<TransferProgress>("transfer:progress", (event) => {
      transfers.progress(event.payload);
    }).then((off) => {
      if (disposed) off();
      else disposers.push(off);
    });

    void listen<TransferDone>("transfer:done", (event) => {
      transfers.finish(event.payload);
      const dest = event.payload.dest;
      for (const pane of workspace.panes) {
        for (const tab of pane.tabs) {
          if (samePath(tab.path, dest)) tab.refresh();
        }
      }
    }).then((off) => {
      if (disposed) off();
      else disposers.push(off);
    });

    void getCurrentWindow()
      .onDragDropEvent((event) => {
        if (event.payload.type !== "drop") return;
        const { paths, position } = event.payload;
        if (!paths.length) return;
        const scale = window.devicePixelRatio || 1;
        const element = document.elementFromPoint(
          position.x / scale,
          position.y / scale,
        ) as HTMLElement | null;
        const paneElement = element?.closest<HTMLElement>("[data-pane]");
        const parsed = paneElement?.dataset.pane ? Number(paneElement.dataset.pane) : NaN;
        const paneIndex = Number.isFinite(parsed) ? parsed : workspace.activePane;
        const tab = workspace.panes[paneIndex]?.tab ?? workspace.activeTab;
        if (!tab) return;
        const row = element?.closest<HTMLElement>("[data-entry-dir='1']");
        const dest = row?.dataset.entryPath ?? tab.path;
        void transferPaths(dest, paths, false);
      })
      .then((off) => {
        if (disposed) off();
        else disposers.push(off);
      });

    const onContextMenu = (event: MouseEvent) => {
      const target = event.target as HTMLElement | null;
      const field = target?.closest<HTMLElement>(
        "input:not([type]), input[type='text'], input[type='search'], textarea",
      );
      event.preventDefault();
      if (field) {
        ui.openMenu(
          event.clientX,
          event.clientY,
          textMenu(field as HTMLInputElement | HTMLTextAreaElement),
        );
      }
    };
    window.addEventListener("contextmenu", onContextMenu);
    disposers.push(() => window.removeEventListener("contextmenu", onContextMenu));

    return () => {
      disposed = true;
      for (const dispose of disposers) dispose();
    };
  });

  function focusActiveList() {
    requestAnimationFrame(() => paneApis.get(workspace.activePaneId)?.focusList());
  }

  function textMenu(field: HTMLInputElement | HTMLTextAreaElement): MenuItem[] {
    const start = field.selectionStart ?? 0;
    const end = field.selectionEnd ?? 0;
    const hasSelection = end > start;
    const run = (command: "cut" | "copy" | "selectAll") => {
      field.focus();
      document.execCommand(command);
    };
    return [
      { label: "Cut", shortcut: "Ctrl+X", disabled: !hasSelection, run: () => run("cut") },
      { label: "Copy", shortcut: "Ctrl+C", disabled: !hasSelection, run: () => run("copy") },
      { label: "Paste", shortcut: "Ctrl+V", run: () => void pasteIntoField(field) },
      { separator: true },
      { label: "Select all", shortcut: "Ctrl+A", run: () => run("selectAll") },
    ];
  }

  async function pasteIntoField(field: HTMLInputElement | HTMLTextAreaElement) {
    field.focus();
    let text = "";
    try {
      text = await readClipboardText();
    } catch {
      text = "";
    }
    if (!text) {
      try {
        document.execCommand("paste");
      } catch {
        // clipboard access denied
      }
      return;
    }
    const start = field.selectionStart ?? field.value.length;
    const end = field.selectionEnd ?? start;
    field.setRangeText(text, start, end, "end");
    field.dispatchEvent(new Event("input", { bubbles: true }));
  }

  function onKeydown(event: KeyboardEvent) {
    if (dialog.current) return;

    const target = event.target as HTMLElement | null;
    const typing =
      !!target &&
      (target.tagName === "INPUT" ||
        target.tagName === "TEXTAREA" ||
        target.isContentEditable);
    const control = event.ctrlKey || event.metaKey;

    if (control && event.key.toLowerCase() === "k") {
      event.preventDefault();
      paletteOpen = !paletteOpen;
      return;
    }

    if (control && event.key === ",") {
      event.preventDefault();
      workspace.openSettings();
      return;
    }

    if (paletteOpen) return;

    if (control && event.key.toLowerCase() === "l") {
      event.preventDefault();
      paneApis.get(workspace.activePaneId)?.editPath();
      return;
    }

    if (control && event.key.toLowerCase() === "f") {
      event.preventDefault();
      paneApis.get(workspace.activePaneId)?.focusFilter();
      return;
    }

    if (control && !event.shiftKey && event.key.toLowerCase() === "t") {
      event.preventDefault();
      workspace.newTab();
      focusActiveList();
      return;
    }

    if (control && event.key.toLowerCase() === "w" && !typing) {
      event.preventDefault();
      workspace.closeActiveTab();
      return;
    }

    if (control && event.key === "\\") {
      event.preventDefault();
      workspace.addPane(workspace.activeTab?.path);
      focusActiveList();
      return;
    }

    if (event.ctrlKey && event.key === "Tab") {
      event.preventDefault();
      workspace.cyclePane(event.shiftKey ? -1 : 1);
      focusActiveList();
      return;
    }

    if (event.key === "Tab" && !typing && !control && workspace.panes.length > 1 && target?.closest(".file-list")) {
      event.preventDefault();
      workspace.cyclePane(event.shiftKey ? -1 : 1);
      focusActiveList();
      return;
    }

    if (event.key === "F5" && !typing) {
      event.preventDefault();
      workspace.activeTab?.refresh();
      return;
    }

    if (event.altKey && event.key === "ArrowLeft" && !typing) {
      event.preventDefault();
      workspace.activeTab?.back();
      return;
    }

    if (event.altKey && event.key === "ArrowRight" && !typing) {
      event.preventDefault();
      workspace.activeTab?.forward();
      return;
    }

    if (event.altKey && event.key === "ArrowUp" && !typing) {
      event.preventDefault();
      workspace.activeTab?.up();
      return;
    }

    if (event.key === "Backspace" && !typing && !control) {
      event.preventDefault();
      return;
    }

    if (event.key === "Escape") {
      if (ui.menu) {
        ui.closeMenu();
        return;
      }
      if (drag.active) drag.reset();
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="app">
  <TitleBar />

  <div class="workspace">
    <Sidebar
      {drives}
      currentPath={workspace.activeTab?.path ?? ""}
      onnavigate={(path) => workspace.navigate(workspace.activePane, path)}
      onpalette={() => (paletteOpen = true)}
    />

    <main
      class="panes"
      class:n1={workspace.panes.length === 1}
      class:n2={workspace.panes.length === 2}
      class:n3={workspace.panes.length === 3}
      class:n4={workspace.panes.length >= 4}
    >
      {#if !ready}
        <div class="boot">
          <span class="boot-mark"></span>
          <span>Starting NexFile…</span>
        </div>
      {:else}
        {#each workspace.panes as pane, index (pane.id)}
          <Pane
            {pane}
            {index}
            active={index === workspace.activePane}
            onfocus={() => workspace.setActive(index)}
            register={(api) => paneApis.set(pane.id, api)}
          />
        {/each}
      {/if}
    </main>
  </div>

  <StatusBar {drives} />
</div>

<ContextMenu />
<TransferPanel />
<DialogHost />

{#if drag.active}
  <div class="drag-ghost" style={`left:${drag.x + 14}px; top:${drag.y + 16}px`}>
    {drag.count} item{drag.count === 1 ? "" : "s"}
  </div>
{/if}

{#if paletteOpen}
  <CommandPalette
    {drives}
    onclose={() => (paletteOpen = false)}
    onnavigate={(path) => {
      paletteOpen = false;
      workspace.navigate(workspace.activePane, path);
      focusActiveList();
    }}
  />
{/if}

{#if ui.toast}
  <div class="toast" role="status">{ui.toast}</div>
{/if}

<style>
  .app {
    position: relative;
    display: grid;
    grid-template-rows: 38px minmax(0, 1fr) 26px;
    height: 100%;
    min-height: 0;
    overflow: hidden;
    background: var(--bg-app);
    box-shadow: inset 0 0 0 1px var(--border);
  }

  .workspace {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    min-height: 0;
    min-width: 0;
  }

  .panes {
    display: grid;
    gap: 1px;
    min-width: 0;
    min-height: 0;
    background: var(--border);
  }

  .panes.n1 {
    grid-template-columns: minmax(0, 1fr);
  }

  .panes.n2 {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .panes.n3 {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }

  .panes.n4 {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-rows: repeat(2, minmax(0, 1fr));
  }

  .boot {
    grid-column: 1 / -1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    color: var(--text-faint);
    font-size: 12px;
  }

  .boot-mark {
    width: 14px;
    height: 14px;
    border-radius: 4px;
    background: var(--accent);
    animation: breathe 1.4s ease-in-out infinite;
  }

  .toast {
    position: fixed;
    left: 50%;
    bottom: 44px;
    transform: translateX(-50%);
    max-width: min(520px, 80vw);
    padding: 9px 14px;
    border-radius: 9px;
    border: 1px solid var(--border-strong);
    background: var(--bg-elev);
    color: var(--text);
    font-size: 12px;
    box-shadow: var(--shadow-2);
    z-index: 60;
    animation: toast-in 150ms var(--ease);
  }

  .drag-ghost {
    position: fixed;
    z-index: 80;
    pointer-events: none;
    padding: 5px 10px;
    border-radius: 7px;
    background: var(--accent);
    color: var(--accent-contrast);
    font-size: 11.5px;
    font-weight: 600;
    box-shadow: var(--shadow-2);
    transform: translateZ(0);
  }

  @keyframes breathe {
    0%,
    100% {
      opacity: 0.4;
      transform: scale(0.85);
    }
    50% {
      opacity: 1;
      transform: scale(1);
    }
  }

  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translate(-50%, 6px);
    }
  }
</style>
