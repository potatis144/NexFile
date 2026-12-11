<script lang="ts">
  import { onMount } from "svelte";
  import {
    backgroundMenu,
    openEntry,
    selectionMenu,
    selectionOf,
    transferPaths,
  } from "../actions";
  import { startDragOut, type Entry, type SortKey } from "../ipc/api";
  import { clipboard } from "../state/clipboard.svelte";
  import { dialog } from "../state/dialog.svelte";
  import { drag } from "../state/drag.svelte";
  import { icons } from "../state/icons.svelte";
  import { settings } from "../state/settings.svelte";
  import { ui } from "../state/ui.svelte";
  import type { Tab } from "../state/workspace.svelte";
  import type { ListApi } from "../types";
  import { formatBytes, formatDate } from "../util/format";
  import FileGlyph from "./FileGlyph.svelte";

  interface Props {
    tab: Tab;
    active: boolean;
    onfocus: () => void;
    onready: (api: ListApi) => void;
  }

  let { tab, active, onfocus, onready }: Props = $props();

  let scroller = $state<HTMLDivElement | undefined>();
  let viewport = $state(560);
  let frame = 0;
  let typeBuffer = "";
  let typeTimer: ReturnType<typeof setTimeout> | undefined;

  const rowHeight = $derived(settings.data.rowHeight);
  const total = $derived(tab.listing.total);
  const revision = $derived(tab.listing.revision);
  const start = $derived(Math.max(0, Math.floor(tab.scrollTop / rowHeight) - 10));
  const end = $derived(
    Math.min(total, Math.ceil((tab.scrollTop + viewport) / rowHeight) + 10),
  );

  const rows = $derived.by(() => {
    void revision;
    const visible: Array<{ index: number; entry: Entry }> = [];
    for (let index = start; index < end; index++) {
      const entry = tab.listing.entryAt(index);
      if (entry) visible.push({ index, entry });
    }
    return visible;
  });

  const emptyMessage = $derived(
    tab.filter ? "No files match this filter" : "This folder is empty",
  );

  $effect(() => {
    void tab.listing.id;
    tab.listing.ensureRange(start, end);
  });

  $effect(() => {
    if (settings.data.iconStyle !== "shell") return;
    icons.ensure(rows.map((row) => row.entry));
  });

  onMount(() => {
    onready({ focus: () => scroller?.focus() });
    window.addEventListener("pointermove", onWindowPointerMove);
    window.addEventListener("pointerup", onWindowPointerUp);
    window.addEventListener("pointerout", onWindowPointerOut);
    window.addEventListener("pointercancel", cancelPointer);
    return () => {
      window.removeEventListener("pointermove", onWindowPointerMove);
      window.removeEventListener("pointerup", onWindowPointerUp);
      window.removeEventListener("pointerout", onWindowPointerOut);
      window.removeEventListener("pointercancel", cancelPointer);
    };
  });

  $effect(() => {
    const element = scroller;
    if (!element) return;
    const observer = new ResizeObserver(() => {
      viewport = element.clientHeight;
    });
    observer.observe(element);
    viewport = element.clientHeight;
    return () => observer.disconnect();
  });

  $effect(() => {
    const element = scroller;
    if (!element) return;
    if (Math.abs(element.scrollTop - tab.scrollTop) > 1) {
      element.scrollTop = tab.scrollTop;
    }
  });

  $effect(() => {
    void total;
    const element = scroller;
    if (!element || total === 0) return;
    const max = Math.max(0, total * rowHeight - viewport);
    if (tab.scrollTop > max) {
      tab.scrollTop = max;
      element.scrollTop = max;
    }
  });

  function onScroll() {
    const element = scroller;
    if (!element) return;
    tab.scrollTop = element.scrollTop;
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      tab.listing.ensureRange(start, end);
    });
  }

  function nested(path: string, over: string): boolean {
    const from = path.toLowerCase().replace(/\\+$/, "");
    const to = over.toLowerCase().replace(/\\+$/, "");
    return to === from || to.startsWith(`${from}\\`);
  }

  let pointer: { x: number; y: number; paths: string[] } | null = null;

  function onRowPointerDown(event: PointerEvent, entry: Entry) {
    if (event.button !== 0) return;
    const paths = tab.selection.has(entry.path)
      ? selectionOf(tab).map((item) => item.path)
      : [entry.path];
    pointer = { x: event.clientX, y: event.clientY, paths };
  }

  function onWindowPointerMove(event: PointerEvent) {
    if (!pointer) return;
    if (!drag.active) {
      if (Math.hypot(event.clientX - pointer.x, event.clientY - pointer.y) < 6) return;
      drag.begin(pointer.paths);
    }
    drag.x = event.clientX;
    drag.y = event.clientY;
    if (
      event.clientX < 0 ||
      event.clientY < 0 ||
      event.clientX > window.innerWidth ||
      event.clientY > window.innerHeight
    ) {
      void startNativeDrag([...drag.paths], dragMode(event));
      return;
    }
    const element = document.elementFromPoint(event.clientX, event.clientY) as HTMLElement | null;
    const drop = element?.closest<HTMLElement>("[data-drop-path]");
    drag.over = drop?.dataset.dropPath ?? null;
  }

  function onWindowPointerOut(event: PointerEvent) {
    if (!pointer || !drag.active || event.relatedTarget) return;
    void startNativeDrag([...drag.paths], dragMode(event));
  }

  function dragMode(event: PointerEvent): "move" | "copy" {
    const base = settings.data.dragAction;
    const move = base === "move" ? !event.ctrlKey : event.ctrlKey;
    return move ? "move" : "copy";
  }

  async function startNativeDrag(paths: string[], mode: "move" | "copy") {
    if (drag.outbound || !paths.length) return;
    drag.outbound = true;
    cancelPointer();
    try {
      await startDragOut(paths, mode);
    } catch {
      ui.notify("Could not drag these items out");
    } finally {
      drag.outbound = false;
      drag.reset();
    }
  }

  function onWindowPointerUp(event: PointerEvent) {
    if (!pointer) return;
    const active = drag.active;
    const paths = drag.paths;
    const over = drag.over;
    cancelPointer();
    if (!active || !over) return;
    if (paths.some((path) => nested(path, over))) {
      ui.notify("Cannot drop a folder into itself");
      return;
    }
    const base = settings.data.dragAction;
    const move = base === "move" ? !event.ctrlKey : event.ctrlKey;
    void transferPaths(over, paths, move);
  }

  function cancelPointer() {
    pointer = null;
    if (drag.active) drag.reset();
  }

  function onContextMenu(event: MouseEvent) {
    event.preventDefault();
    onfocus();
    const target = event.target as HTMLElement;
    const row = target.closest<HTMLElement>("[data-row-index]");
    if (row) {
      const index = Number(row.dataset.rowIndex);
      const entry = tab.listing.entryAt(index);
      if (entry) {
        if (!tab.selection.has(entry.path)) tab.selectOnly(index, entry);
        else tab.cursor = index;
        ui.openMenu(event.clientX, event.clientY, selectionMenu(tab));
        return;
      }
    }
    tab.clearSelection();
    ui.openMenu(event.clientX, event.clientY, backgroundMenu(tab));
  }

  function onRowClick(event: MouseEvent, index: number, entry: Entry) {
    onfocus();
    scroller?.focus();
    if (event.shiftKey) {
      tab.cursor = index;
      void tab.selectRange(tab.anchor, index);
    } else if (event.ctrlKey || event.metaKey) {
      tab.toggleAt(index, entry);
    } else {
      tab.selectOnly(index, entry);
      if (settings.data.singleClickOpen) openEntry(tab, entry);
    }
  }

  function ensureVisible(index: number) {
    const element = scroller;
    if (!element) return;
    const top = index * rowHeight;
    const bottom = top + rowHeight;
    if (top < element.scrollTop) element.scrollTop = top;
    else if (bottom > element.scrollTop + element.clientHeight) {
      element.scrollTop = bottom - element.clientHeight;
    }
    tab.scrollTop = element.scrollTop;
  }

  async function moveTo(target: number, extend = false) {
    if (total === 0) return;
    const index = Math.max(0, Math.min(total - 1, target));
    tab.cursor = index;
    ensureVisible(index);
    if (extend) {
      await tab.selectRange(tab.anchor, index);
      return;
    }
    await tab.listing.loadRange(index, index);
    const entry = tab.listing.entryAt(index);
    if (entry) {
      tab.selection = new Set([entry.path]);
      tab.anchor = index;
    }
  }

  function typeahead(char: string) {
    if (total === 0) return;
    typeBuffer += char.toLowerCase();
    if (typeTimer) clearTimeout(typeTimer);
    typeTimer = setTimeout(() => {
      typeBuffer = "";
    }, 650);
    const prefix = typeBuffer;
    if (!prefix) return;
    for (let offset = 0; offset < total; offset++) {
      const index = (tab.cursor + offset) % total;
      const entry = tab.listing.entryAt(index);
      if (entry && entry.name.toLowerCase().startsWith(prefix)) {
        void moveTo(index);
        return;
      }
    }
  }

  function onKeydown(event: KeyboardEvent) {
    if (dialog.current) return;
    const key = event.key;
    const control = event.ctrlKey || event.metaKey;

    switch (key) {
      case "ArrowDown":
        event.preventDefault();
        void moveTo(tab.cursor + 1, event.shiftKey);
        return;
      case "ArrowUp":
        event.preventDefault();
        void moveTo(tab.cursor - 1, event.shiftKey);
        return;
      case "Home":
        event.preventDefault();
        void moveTo(0, event.shiftKey);
        return;
      case "End":
        event.preventDefault();
        void moveTo(total - 1, event.shiftKey);
        return;
      case "PageDown":
        event.preventDefault();
        void moveTo(tab.cursor + Math.max(1, Math.floor(viewport / rowHeight) - 1), event.shiftKey);
        return;
      case "PageUp":
        event.preventDefault();
        void moveTo(tab.cursor - Math.max(1, Math.floor(viewport / rowHeight) - 1), event.shiftKey);
        return;
      case "Enter": {
        event.preventDefault();
        const entry = tab.listing.entryAt(tab.cursor);
        if (entry) openEntry(tab, entry);
        return;
      }
      case "Backspace":
        event.preventDefault();
        tab.up();
        return;
      case "Escape":
        if (drag.active) {
          cancelPointer();
          return;
        }
        tab.clearSelection();
        return;
    }

    if (control || event.altKey || key.length !== 1 || key === " ") return;
    typeahead(key);
  }

  function sortBy(key: SortKey) {
    if (tab.sortKey === key) tab.sortDesc = !tab.sortDesc;
    else {
      tab.sortKey = key;
      tab.sortDesc = false;
    }
    tab.scrollTop = 0;
    if (scroller) scroller.scrollTop = 0;
  }

  function homePath(): string {
    return settings.data.favorites[0]?.items[0]?.path ?? "C:\\";
  }
</script>

<div class="file-list" class:active style={`--row-h:${rowHeight}px`}>
  <div class="head">
    <button class="col name" onclick={() => sortBy("name")}>
      <span>Name</span>
      {#if tab.sortKey === "name"}
        <span class="arrow" class:desc={tab.sortDesc}>
          <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 3l3.2 4.4H2.8z" /></svg>
        </span>
      {/if}
    </button>
    <button class="col num" onclick={() => sortBy("size")}>
      <span>Size</span>
      {#if tab.sortKey === "size"}
        <span class="arrow" class:desc={tab.sortDesc}>
          <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 3l3.2 4.4H2.8z" /></svg>
        </span>
      {/if}
    </button>
    <button class="col type" onclick={() => sortBy("type")}>
      <span>Type</span>
      {#if tab.sortKey === "type"}
        <span class="arrow" class:desc={tab.sortDesc}>
          <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 3l3.2 4.4H2.8z" /></svg>
        </span>
      {/if}
    </button>
    <button class="col date" onclick={() => sortBy("modified")}>
      <span>Modified</span>
      {#if tab.sortKey === "modified"}
        <span class="arrow" class:desc={tab.sortDesc}>
          <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 3l3.2 4.4H2.8z" /></svg>
        </span>
      {/if}
    </button>
  </div>

  <div
    class="scroller"
    class:drop-pane={drag.active && drag.over === tab.path}
    bind:this={scroller}
    tabindex="0"
    role="listbox"
    aria-multiselectable="true"
    aria-label={`Files in ${tab.path}`}
    data-drop-path={tab.path}
    data-drop-kind="pane"
    onscroll={onScroll}
    onkeydown={onKeydown}
    oncontextmenu={(event) => onContextMenu(event)}
    onmousedown={() => onfocus()}
  >
    <div class="spacer" style={`height:${total * rowHeight}px`}>
      {#each rows as row (row.entry.path)}
        <div
          class="row"
          class:selected={tab.selection.has(row.entry.path)}
          class:cursor={row.index === tab.cursor}
          class:dimmed={row.entry.hidden}
          class:cut={clipboard.cut && clipboard.paths.includes(row.entry.path)}
          class:drop={drag.active && row.entry.isDir && drag.over === row.entry.path}
          style={`transform:translateY(${row.index * rowHeight}px)`}
          role="option"
          tabindex="-1"
          aria-selected={tab.selection.has(row.entry.path)}
          data-row-index={row.index}
          data-entry-path={row.entry.path}
          data-entry-dir={row.entry.isDir ? "1" : "0"}
          data-drop-path={row.entry.isDir ? row.entry.path : undefined}
          data-drop-kind={row.entry.isDir ? "folder" : undefined}
          onpointerdown={(event) => onRowPointerDown(event, row.entry)}
          onclick={(event) => onRowClick(event, row.index, row.entry)}
          onkeydown={(event) => onKeydown(event)}
          ondblclick={() => openEntry(tab, row.entry)}
        >
          <span class="cell name">
            <FileGlyph entry={row.entry} />
            <span class="fname truncate">{row.entry.name}</span>
          </span>
          <span class="cell num">{row.entry.isDir ? "" : formatBytes(row.entry.size)}</span>
          <span class="cell type truncate">
            {row.entry.isDir ? "Folder" : row.entry.ext ? row.entry.ext.toUpperCase() : "File"}
          </span>
          <span class="cell date">{formatDate(row.entry.modified)}</span>
        </div>
      {/each}
    </div>

    {#if total === 0 && !tab.listing.loading && !tab.listing.error}
      <div class="notice">
        <span class="notice-icon">
          <svg viewBox="0 0 20 20" aria-hidden="true">
            <path d="M2.5 6.5A1.5 1.5 0 0 1 4 5h4l1.6 2H16a1.5 1.5 0 0 1 1.5 1.5v6A1.5 1.5 0 0 1 16 16H4a1.5 1.5 0 0 1-1.5-1.5z" />
          </svg>
        </span>
        <p>{emptyMessage}</p>
      </div>
    {/if}

    {#if tab.listing.loading && total === 0}
      <div class="notice">
        <span class="spinner" aria-hidden="true"></span>
        <p>Loading…</p>
      </div>
    {/if}

    {#if tab.listing.error}
      <div class="notice error">
        <p>{tab.listing.error}</p>
        <div class="notice-actions">
          <button class="btn" onclick={() => tab.refresh()}>Retry</button>
          <button class="btn" onclick={() => tab.navigate(homePath())}>Go home</button>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .file-list {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    min-width: 0;
    background: var(--bg-app);
  }

  .head,
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 84px 104px 138px;
    align-items: center;
    padding: 0 10px;
  }

  .head {
    flex: none;
    height: 26px;
    border-bottom: 1px solid var(--border);
    background: color-mix(in srgb, var(--bg-panel) 40%, transparent);
    padding-right: 18px;
  }

  .col {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 100%;
    padding: 0 6px;
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--text-faint);
    text-align: left;
    border-radius: 4px;
  }

  .col:hover {
    color: var(--text-dim);
    background: var(--bg-hover);
  }

  .col.num,
  .col.date {
    justify-content: flex-end;
  }

  .col.num {
    padding-right: 14px;
  }

  .arrow {
    display: grid;
    place-items: center;
  }

  .arrow svg {
    width: 9px;
    height: 9px;
    fill: currentColor;
  }

  .arrow.desc {
    transform: rotate(180deg);
  }

  .scroller {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    outline: none;
    scrollbar-gutter: stable;
  }

  .scroller:focus-visible {
    box-shadow: inset 0 0 0 1px var(--accent-line);
  }

  .spacer {
    position: relative;
    width: 100%;
  }

  .row {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: var(--row-h);
    cursor: default;
    border-radius: 0;
    contain: layout style;
  }

  .row:hover {
    background: var(--bg-hover);
  }

  .row.selected {
    background: var(--bg-selected);
  }

  .row.cut {
    opacity: 0.55;
  }

  .row.drop {
    background: var(--accent-soft);
    box-shadow: inset 0 0 0 1px var(--accent-line);
  }

  .scroller.drop-pane {
    box-shadow: inset 0 0 0 2px var(--accent-line);
  }

  .file-list.active .row.cursor {
    box-shadow: inset 2px 0 0 var(--accent);
  }

  .row.dimmed {
    opacity: 0.62;
  }

  .cell {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    color: var(--text);
  }

  .cell.name {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding-right: 12px;
  }

  .cell.num {
    text-align: right;
    padding-right: 14px;
    color: var(--text-dim);
    font-variant-numeric: tabular-nums;
    font-size: 11.5px;
  }

  .cell.type,
  .cell.date {
    color: var(--text-dim);
    font-size: 11.5px;
  }

  .cell.date {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .fname {
    min-width: 0;
  }

  .notice {
    position: sticky;
    top: 30%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 40px 20px;
    color: var(--text-faint);
    pointer-events: none;
  }

  .notice p {
    margin: 0;
    font-size: 12px;
  }

  .notice.error {
    pointer-events: auto;
  }

  .notice.error p {
    max-width: 420px;
    text-align: center;
    color: var(--text-dim);
    font-size: 12.5px;
    line-height: 1.45;
  }

  .notice-actions {
    display: flex;
    gap: 8px;
  }

  .notice-icon {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 12px;
    background: var(--bg-hover);
  }

  .notice-icon svg {
    width: 24px;
    height: 24px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.2;
    stroke-linejoin: round;
  }

  .spinner {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    border: 2px solid var(--border-strong);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
