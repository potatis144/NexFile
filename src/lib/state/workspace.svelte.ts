import { closeListing, openListing, readListing, type Entry, type SortKey } from "../ipc/api";
import { basename, parentPath } from "../util/format";
import { settings } from "./settings.svelte";

const CHUNK = 400;
const MAX_PANES = 4;

export interface TabSnapshot {
  path: string;
  sortKey: SortKey;
  sortDesc: boolean;
  kind?: TabKind;
}

export type TabKind = "files" | "settings";

export interface PaneSnapshot {
  tabs: TabSnapshot[];
  activeIndex: number;
}

export interface SessionSnapshot {
  panes: PaneSnapshot[];
  activePane: number;
}

function uid(): string {
  return Math.random().toString(36).slice(2, 10);
}

let watchSequence = 1;

export class Listing {
  id = 0;
  total = $state(0);
  error = $state<string | null>(null);
  loading = $state(false);
  revision = $state(0);

  private chunks = new Map<number, Entry[]>();
  private pending = new Map<number, Promise<void>>();
  private token = 0;

  reset() {
    this.token++;
    const previous = this.id;
    this.id = 0;
    if (previous) void closeListing(previous).catch(() => {});
    this.chunks.clear();
    this.pending.clear();
    this.total = 0;
    this.error = null;
    this.loading = false;
    this.revision++;
  }

  async open(
    path: string,
    sortKey: SortKey,
    sortDesc: boolean,
    showHidden: boolean,
    filter: string,
  ) {
    const token = ++this.token;
    const previous = this.id;
    this.id = 0;
    if (previous) void closeListing(previous).catch(() => {});
    this.loading = true;
    this.error = null;
    try {
      const info = await openListing({ path, sortKey, sortDesc, showHidden, filter });
      if (token !== this.token) return;
      this.chunks = new Map([[0, info.entries]]);
      this.pending.clear();
      this.id = info.id;
      this.total = info.total;
    } catch (error) {
      if (token !== this.token) return;
      this.chunks.clear();
      this.pending.clear();
      this.id = 0;
      this.total = 0;
      this.error = typeof error === "string" ? error : "Unable to open this folder";
    } finally {
      if (token === this.token) {
        this.loading = false;
        this.revision++;
      }
    }
  }

  entryAt(index: number): Entry | undefined {
    if (index < 0 || index >= this.total) return undefined;
    const start = Math.floor(index / CHUNK) * CHUNK;
    return this.chunks.get(start)?.[index - start];
  }

  private chunk(start: number): Promise<void> {
    const inFlight = this.pending.get(start);
    if (inFlight) return inFlight;
    if (this.chunks.has(start) || !this.id || start >= this.total) {
      return Promise.resolve();
    }

    const token = this.token;
    const id = this.id;
    const task = readListing(id, start, CHUNK)
      .then((entries) => {
        if (token !== this.token) return;
        this.chunks.set(start, entries);
        this.revision++;
      })
      .catch(() => {})
      .finally(() => {
        this.pending.delete(start);
      });

    this.pending.set(start, task);
    return task;
  }

  ensure(index: number) {
    if (!this.id || index < 0 || index >= this.total) return;
    void this.chunk(Math.floor(index / CHUNK) * CHUNK);
  }

  ensureRange(from: number, to: number) {
    if (!this.id || this.total === 0) return;
    const start = Math.max(0, Math.floor(from / CHUNK) * CHUNK);
    const end = Math.min(this.total - 1, to);
    for (let offset = start; offset <= end; offset += CHUNK) void this.chunk(offset);
  }

  async loadRange(from: number, to: number) {
    if (!this.id || this.total === 0) return;
    const start = Math.max(0, Math.floor(from / CHUNK) * CHUNK);
    const end = Math.min(this.total - 1, to);
    const jobs: Promise<void>[] = [];
    for (let offset = start; offset <= end; offset += CHUNK) jobs.push(this.chunk(offset));
    await Promise.all(jobs);
  }

  async loadAll() {
    await this.loadRange(0, this.total - 1);
  }

  scan(callback: (entry: Entry) => void) {
    for (const chunk of this.chunks.values()) {
      for (const entry of chunk) callback(entry);
    }
  }
}

export class Tab {
  readonly id = uid();
  readonly watchId = watchSequence++;
  kind = $state<TabKind>("files");
  path = $state("");
  history = $state<string[]>([]);
  index = $state(-1);
  sortKey = $state<SortKey>("name");
  sortDesc = $state(false);
  filter = $state("");
  selection = $state.raw<Set<string>>(new Set());
  cursor = $state(0);
  anchor = $state(0);
  scrollTop = $state(0);
  reloadNonce = $state(0);
  listing = new Listing();

  constructor(
    path: string,
    sortKey: SortKey = "name",
    sortDesc = false,
    kind: TabKind = "files",
  ) {
    this.path = path;
    this.kind = kind;
    this.history = [path];
    this.index = 0;
    this.sortKey = sortKey;
    this.sortDesc = sortDesc;
  }

  get label(): string {
    if (this.kind === "settings") return "Settings";
    return basename(this.path) || this.path;
  }

  navigate(path: string, push = true) {
    if (!path) return;
    if (this.kind === "settings") {
      this.kind = "files";
      this.history = [];
      this.index = -1;
    }
    if (push && path === this.path) {
      this.refresh();
      return;
    }
    this.path = path;
    this.filter = "";
    this.selection = new Set();
    this.cursor = 0;
    this.anchor = 0;
    this.scrollTop = 0;
    if (push) {
      this.history = [...this.history.slice(0, this.index + 1), path];
      this.index = this.history.length - 1;
    }
    this.listing.reset();
    settings.data.lastPath = path;
    settings.saveSoon();
    workspace.touch();
  }

  convertToFiles(path: string) {
    this.kind = "files";
    this.path = path;
    this.history = [path];
    this.index = 0;
    this.filter = "";
    this.selection = new Set();
    this.cursor = 0;
    this.anchor = 0;
    this.scrollTop = 0;
    this.listing.reset();
    this.refresh();
    workspace.touch();
  }

  canBack() {
    return this.index > 0;
  }

  canForward() {
    return this.index < this.history.length - 1;
  }

  back() {
    if (!this.canBack()) return;
    this.index--;
    this.navigate(this.history[this.index], false);
  }

  forward() {
    if (!this.canForward()) return;
    this.index++;
    this.navigate(this.history[this.index], false);
  }

  up() {
    this.navigate(parentPath(this.path));
  }

  refresh() {
    this.reloadNonce++;
  }

  selectOnly(index: number, entry: Entry) {
    this.selection = new Set([entry.path]);
    this.cursor = index;
    this.anchor = index;
  }

  toggleAt(index: number, entry: Entry) {
    const next = new Set(this.selection);
    if (next.has(entry.path)) next.delete(entry.path);
    else next.add(entry.path);
    this.selection = next;
    this.cursor = index;
    this.anchor = index;
  }

  clearSelection() {
    this.selection = new Set();
  }

  async selectRange(from: number, to: number) {
    const low = Math.max(0, Math.min(from, to));
    const high = Math.min(this.listing.total - 1, Math.max(from, to));
    if (high < low) return;
    await this.listing.loadRange(low, high);
    const next = new Set<string>();
    for (let index = low; index <= high; index++) {
      const entry = this.listing.entryAt(index);
      if (entry) next.add(entry.path);
    }
    this.selection = next;
  }

  async selectAll() {
    await this.listing.loadAll();
    const next = new Set<string>();
    this.listing.scan((entry) => next.add(entry.path));
    this.selection = next;
  }

  selectedBytes() {
    if (!this.selection.size) return 0;
    let total = 0;
    this.listing.scan((entry) => {
      if (!entry.isDir && this.selection.has(entry.path)) total += entry.size;
    });
    return total;
  }
}

export class Pane {
  readonly id = uid();
  tabs = $state<Tab[]>([]);
  active = $state(0);

  constructor(tabs: Tab[], active = 0) {
    this.tabs = tabs;
    this.active = Math.min(Math.max(0, active), Math.max(0, tabs.length - 1));
  }

  get tab(): Tab | undefined {
    return this.tabs[this.active];
  }

  addTab(path?: string, activate = true) {
    const target = path ?? this.tab?.path ?? settings.data.lastPath ?? "C:\\";
    this.tabs.push(new Tab(target));
    if (activate) this.active = this.tabs.length - 1;
    workspace.touch();
  }

  closeTab(index: number) {
    if (this.tabs.length <= 1) return;
    this.tabs.splice(index, 1);
    if (this.active >= this.tabs.length) this.active = this.tabs.length - 1;
    else if (index < this.active) this.active--;
    workspace.touch();
  }

  selectTab(index: number) {
    if (index < 0 || index >= this.tabs.length) return;
    this.active = index;
    workspace.touch();
  }

  cycleTab(delta: number) {
    if (!this.tabs.length) return;
    this.selectTab((this.active + delta + this.tabs.length) % this.tabs.length);
  }
}

class Workspace {
  panes = $state<Pane[]>([]);
  activePane = $state(0);
  revision = $state(0);

  touch() {
    this.revision++;
  }

  get activeTab(): Tab | undefined {
    return this.panes[this.activePane]?.tab;
  }

  get activePaneId(): string {
    return this.panes[this.activePane]?.id ?? "";
  }

  initFrom(session: SessionSnapshot | null, fallback: string) {
    if (session && Array.isArray(session.panes) && session.panes.length) {
      const panes = session.panes
        .slice(0, MAX_PANES)
        .map((pane) => {
          const tabs = (pane.tabs ?? [])
            .filter(
              (tab) =>
                tab &&
                (tab.kind === "settings" ||
                  (typeof tab.path === "string" && tab.path.length > 0)),
            )
            .map(
              (tab) =>
                new Tab(
                  tab.path ?? "",
                  tab.sortKey ?? "name",
                  !!tab.sortDesc,
                  tab.kind === "settings" ? "settings" : "files",
                ),
            );
          return new Pane(tabs, pane.activeIndex ?? 0);
        })
        .filter((pane) => pane.tabs.length > 0);

      this.panes = panes.length ? panes : this.defaultPanes(fallback);
      this.activePane = Math.min(
        Math.max(0, session.activePane ?? 0),
        this.panes.length - 1,
      );
    } else {
      this.panes = this.defaultPanes(fallback);
      this.activePane = 0;
    }
    this.touch();
  }

  private defaultPanes(fallback: string): Pane[] {
    const count = settings.data.startPanes;
    if (count === 1) return [new Pane([new Tab(fallback)])];
    if (count === 4) {
      return Array.from({ length: 4 }, () => new Pane([new Tab(fallback)]));
    }
    return [new Pane([new Tab(fallback)]), new Pane([new Tab(fallback)])];
  }

  snapshot(): SessionSnapshot {
    return {
      activePane: this.activePane,
      panes: this.panes.map((pane) => ({
        activeIndex: pane.active,
        tabs: pane.tabs.map((tab) => ({
          path: tab.path,
          sortKey: tab.sortKey,
          sortDesc: tab.sortDesc,
          kind: tab.kind,
        })),
      })),
    };
  }

  setActive(index: number) {
    if (index >= 0 && index < this.panes.length) this.activePane = index;
  }

  addPane(path?: string) {
    if (this.panes.length >= MAX_PANES) return;
    const target = path ?? this.activeTab?.path ?? "C:\\";
    this.panes.push(new Pane([new Tab(target)]));
    this.activePane = this.panes.length - 1;
    this.touch();
  }

  closePane(index: number) {
    if (this.panes.length <= 1) return;
    this.panes.splice(index, 1);
    if (this.activePane >= this.panes.length) this.activePane = this.panes.length - 1;
    else if (index < this.activePane) this.activePane--;
    this.touch();
  }

  cyclePane(delta = 1) {
    if (this.panes.length < 2) return;
    this.activePane = (this.activePane + delta + this.panes.length) % this.panes.length;
    this.touch();
  }

  navigate(paneIndex: number, path: string) {
    const pane = this.panes[paneIndex];
    if (!pane) return;
    this.activePane = paneIndex;
    pane.tab?.navigate(path);
  }

  newTab(paneIndex = this.activePane, path?: string) {
    this.panes[paneIndex]?.addTab(path);
    this.setActive(paneIndex);
    this.touch();
  }

  closeActiveTab() {
    const pane = this.panes[this.activePane];
    if (!pane) return;
    pane.closeTab(pane.active);
    this.touch();
  }

  openSettings() {
    for (let index = 0; index < this.panes.length; index++) {
      const pane = this.panes[index];
      const tabIndex = pane.tabs.findIndex((tab) => tab.kind === "settings");
      if (tabIndex >= 0) {
        this.activePane = index;
        pane.active = tabIndex;
        this.touch();
        return;
      }
    }

    const pane = this.panes[this.activePane];
    if (!pane) {
      this.panes = [new Pane([new Tab("", "name", false, "settings")])];
      this.activePane = 0;
      this.touch();
      return;
    }
    pane.tabs.push(new Tab("", "name", false, "settings"));
    pane.active = pane.tabs.length - 1;
    this.touch();
  }

  closeSettings() {
    for (let index = 0; index < this.panes.length; index++) {
      const pane = this.panes[index];
      const tabIndex = pane.tabs.findIndex((tab) => tab.kind === "settings");
      if (tabIndex < 0) continue;
      if (pane.tabs.length > 1) {
        pane.closeTab(tabIndex);
        this.activePane = index;
      } else {
        const fallback =
          settings.data.lastPath ||
          settings.data.favorites[0]?.items[0]?.path ||
          "C:\\";
        pane.tabs[tabIndex].convertToFiles(fallback);
        this.activePane = index;
      }
      this.touch();
      return;
    }
  }
}

export const workspace = new Workspace();
