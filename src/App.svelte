<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { getVersion } from "@tauri-apps/api/app";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import {
    copyCurrentPath,
    copySelection,
    deleteSelection,
    newFile,
    newFolder,
    pasteInto,
    renameEntry,
    selectionOf,
    transferPaths,
  } from "./lib/actions";
  import { COMMANDS, keysFor, normalizeKey } from "./lib/commands";
  import {
    getKnownFolders,
    initialPath,
    integrationStatus,
    listDrives,
    loadState,
    openTerminal,
    readClipboardText,
    saveState,
    type Drive,
    type TransferDone,
    type TransferProgress,
  } from "./lib/ipc/api";
  import { archivers } from "./lib/state/archivers.svelte";
  import { dialog } from "./lib/state/dialog.svelte";
  import { drag } from "./lib/state/drag.svelte";
  import { integration } from "./lib/state/integration.svelte";
  import { properties } from "./lib/state/properties.svelte";
  import { settings } from "./lib/state/settings.svelte";
  import { transfers } from "./lib/state/transfers.svelte";
  import { ui } from "./lib/state/ui.svelte";
  import type { MenuItem } from "./lib/state/ui.svelte";
  import {
    workspace,
    type SessionSnapshot,
  } from "./lib/state/workspace.svelte";
  import type { PaneApi } from "./lib/types";
  import { fetchLatestVersion, isNewer } from "./lib/updates";
  import { samePath } from "./lib/util/format";
  import CommandPalette from "./lib/components/CommandPalette.svelte";
  import ContextMenu from "./lib/components/ContextMenu.svelte";
  import DialogHost from "./lib/components/DialogHost.svelte";
  import IntegrationDialog from "./lib/components/IntegrationDialog.svelte";
  import Pane from "./lib/components/Pane.svelte";
  import PropertiesDialog from "./lib/components/PropertiesDialog.svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import StatusBar from "./lib/components/StatusBar.svelte";
  import TitleBar from "./lib/components/TitleBar.svelte";
  import TransferPanel from "./lib/components/TransferPanel.svelte";

  let drives = $state<Drive[]>([]);
  let ready = $state(false);
  let paletteOpen = $state(false);
  let appVersion = $state("0.2.0");
  let pendingExternalPath: string | null = null;
  const paneApis = new Map<string, PaneApi>();

  $effect(() => {
    const scale = settings.data.uiScale;
    if (!settings.ready) return;
    void getCurrentWebview().setZoom(scale).catch(() => {});
  });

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
      void archivers.load();
      appVersion = await getVersion().catch(() => "0.2.0");
      const session = settings.data.restoreSession
        ? await loadState<SessionSnapshot>("session").catch(() => null)
        : null;
      if (disposed) return;
      const fallback =
        settings.data.lastPath || known?.home || driveList[0]?.path || "C:\\";
      workspace.initFrom(session, fallback);
      ready = true;

      const initial = await initialPath().catch(() => null);
      if (disposed) return;
      if (initial) openExternalPath(initial);
      else if (pendingExternalPath) openExternalPath(pendingExternalPath);

      if (!settings.data.integrationNoticeShown) {
        settings.data.integrationNoticeShown = true;
        settings.saveSoon();
        void integrationStatus()
          .then((state) => {
            if (state.contextMenu || state.folderHandler) {
              ui.notify(
                "NexFile is handling folder opens. Change this in Settings → Windows integration.",
                9000,
              );
            }
          })
          .catch(() => {});
      }

      if (
        settings.data.updateCheck &&
        Date.now() - settings.data.lastUpdateCheck > 86_400_000
      ) {
        void fetchLatestVersion()
          .then((latest) => {
            settings.data.lastUpdateCheck = Date.now();
            if (latest) {
              settings.data.latestVersion = latest;
              if (
                isNewer(latest, appVersion) &&
                settings.data.updateNotified !== latest
              ) {
                ui.notify(
                  `NexFile ${latest} is available. See Settings → About.`,
                  9000,
                );
                settings.data.updateNotified = latest;
              }
            }
            settings.saveSoon();
          })
          .catch(() => {
            settings.data.lastUpdateCheck = Date.now();
            settings.saveSoon();
          });
      }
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

    void listen<string>("integration:open-path", (event) => {
      openExternalPath(event.payload);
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
        if (drag.outbound) return;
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

  function openExternalPath(path: string) {
    if (!path) return;
    if (!ready) {
      pendingExternalPath = path;
      return;
    }
    const pane = workspace.panes[workspace.activePane];
    if (!pane) {
      workspace.newTab(0, path);
      focusActiveList();
      return;
    }
    const tab = pane.tab;
    if (tab && tab.kind === "files") {
      tab.navigate(path);
    } else {
      const fileTab = pane.tabs.find((candidate) => candidate.kind === "files");
      if (fileTab) {
        pane.active = pane.tabs.indexOf(fileTab);
        fileTab.navigate(path);
        workspace.touch();
      } else {
        pane.addTab(path);
      }
    }
    focusActiveList();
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
    if (ui.recordingShortcut) return;
    if (dialog.current || integration.open || properties.path) return;

    const target = event.target as HTMLElement | null;
    const typing =
      !!target &&
      (target.tagName === "INPUT" ||
        target.tagName === "TEXTAREA" ||
        target.isContentEditable);
    const control = event.ctrlKey || event.metaKey;
    const binding = normalizeKey(event);

    if (paletteOpen) {
      const paletteCommand = COMMANDS.find((command) => command.id === "palette");
      if (
        paletteCommand &&
        binding &&
        keysFor(paletteCommand, settings.data.keybindings).includes(binding)
      ) {
        event.preventDefault();
        paletteOpen = false;
      }
      return;
    }

    if (event.key === "Escape") {
      if (ui.menu) {
        ui.closeMenu();
        return;
      }
      if (drag.active) {
        drag.reset();
        return;
      }
    }

    if (binding) {
      const inList = !!target?.closest(".file-list");
      const filesTab = workspace.activeTab;
      const fileCommands = new Set([
        "filter",
        "edit-path",
        "terminal",
        "copy-path",
        "back",
        "forward",
        "up",
      ]);

      for (const command of COMMANDS) {
        if (!keysFor(command, settings.data.keybindings).includes(binding)) continue;
        if (command.scope === "files" && !inList) continue;
        if (typing && !command.allowInInput) continue;
        if (
          (command.scope === "files" || fileCommands.has(command.id)) &&
          filesTab?.kind !== "files"
        ) {
          continue;
        }
        event.preventDefault();
        event.stopPropagation();
        executeCommand(command.id);
        return;
      }

      if (!typing) {
        const macro = settings.data.macros.find((entry) => entry.keys.includes(binding));
        if (macro) {
          event.preventDefault();
          event.stopPropagation();
          runMacro(macro.steps);
          return;
        }
      }
    }

    if (event.key === "Backspace" && !typing && !control) {
      event.preventDefault();
    }
  }

  function onMouseUp(event: MouseEvent) {
    if (event.button !== 3 && event.button !== 4) return;
    if (dialog.current || integration.open || properties.path) return;
    const target = event.target as HTMLElement | null;
    if (!target?.closest("[data-pane]")) return;
    event.preventDefault();
    event.stopPropagation();
    const binding = event.button === 3 ? "MouseBack" : "MouseForward";
    const command = COMMANDS.find((entry) =>
      keysFor(entry, settings.data.keybindings).includes(binding),
    );
    if (command) executeCommand(command.id);
  }

  function runMacro(steps: string[]) {
    steps.forEach((id, index) => {
      setTimeout(() => executeCommand(id), index * 120);
    });
  }

  function executeCommand(id: string) {
    const tab = workspace.activeTab;
    const filesTab = tab?.kind === "files" ? tab : undefined;
    const pane = workspace.panes[workspace.activePane];

    switch (id) {
      case "palette":
        paletteOpen = !paletteOpen;
        break;
      case "settings":
        workspace.openSettings();
        break;
      case "refresh":
        filesTab?.refresh();
        break;
      case "toggle-hidden":
        settings.toggleHidden();
        break;
      case "terminal":
        if (filesTab) void openTerminal(filesTab.path).catch(() => {});
        break;
      case "copy-path":
        if (filesTab) copyCurrentPath(filesTab);
        break;
      case "back":
      case "mouse-back":
        filesTab?.back();
        break;
      case "forward":
      case "mouse-forward":
        filesTab?.forward();
        break;
      case "up":
        filesTab?.up();
        break;
      case "new-tab":
        workspace.newTab();
        focusActiveList();
        break;
      case "close-tab":
        workspace.closeActiveTab();
        break;
      case "next-tab":
        pane?.cycleTab(1);
        break;
      case "prev-tab":
        pane?.cycleTab(-1);
        break;
      case "split-pane":
        workspace.addPane(filesTab?.path);
        focusActiveList();
        break;
      case "switch-pane":
        workspace.cyclePane(1);
        focusActiveList();
        break;
      case "copy":
        if (filesTab) copySelection(filesTab, false);
        break;
      case "cut":
        if (filesTab) copySelection(filesTab, true);
        break;
      case "paste":
        if (filesTab) void pasteInto(filesTab);
        break;
      case "delete":
        if (filesTab) deleteSelection(filesTab, false);
        break;
      case "delete-permanent":
        if (filesTab) deleteSelection(filesTab, false, true);
        break;
      case "rename":
        if (filesTab) {
          const entries = selectionOf(filesTab);
          if (entries.length === 1) renameEntry(filesTab, entries[0]);
        }
        break;
      case "new-folder":
        if (filesTab) newFolder(filesTab);
        break;
      case "new-file":
        if (filesTab) newFile(filesTab);
        break;
      case "select-all":
        if (filesTab) void filesTab.selectAll();
        break;
      case "filter":
        paneApis.get(workspace.activePaneId)?.focusFilter();
        break;
      case "edit-path":
        paneApis.get(workspace.activePaneId)?.editPath();
        break;
    }
  }
</script>

<svelte:window onkeydown={onKeydown} onmouseupcapture={onMouseUp} />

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
<PropertiesDialog />
{#if integration.open}
  <IntegrationDialog />
{/if}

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
