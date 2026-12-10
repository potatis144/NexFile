import {
  loadState,
  saveState,
  systemAppearance,
  windowEffects,
  type KnownFolders,
} from "../ipc/api";
import { basename } from "../util/format";

export type ThemeMode = "system" | "dark" | "light";
export type Tone = "default" | "oled" | "nord" | "warm";
export type UiFont = "segoe" | "inter" | "geist" | "plex";
export type MonoFont = "cascadia" | "jetbrains" | "consolas";
export type IconStyle = "shell" | "line";
export type DeleteMode = "recycle" | "permanent";
export type ConflictDefault = "ask" | "replace" | "skip" | "keep";
export type DragAction = "move" | "copy";
export type StartPanes = 1 | 2 | 4;

export interface MacroDef {
  id: string;
  name: string;
  steps: string[];
  keys: string[];
}

export interface FavoriteItem {
  path: string;
  label: string;
}

export interface FavoriteGroup {
  id: string;
  name: string;
  collapsed: boolean;
  items: FavoriteItem[];
}

export interface SettingsData {
  version: 2;
  theme: ThemeMode;
  tone: Tone;
  accent: string;
  useWindowsAccent: boolean;
  rowHeight: number;
  uiFont: UiFont;
  monoFont: MonoFont;
  iconStyle: IconStyle;
  transparency: boolean;
  animations: boolean;
  sidebarWidth: number;
  showHidden: boolean;
  singleClickOpen: boolean;
  deleteMode: DeleteMode;
  conflictDefault: ConflictDefault;
  dragAction: DragAction;
  restoreSession: boolean;
  watchChanges: boolean;
  startPanes: StartPanes;
  integrationNoticeShown: boolean;
  uiScale: number;
  updateCheck: boolean;
  lastUpdateCheck: number;
  latestVersion: string;
  updateNotified: string;
  keybindings: Record<string, string[]>;
  macros: MacroDef[];
  lastPath: string;
  favorites: FavoriteGroup[];
}

const UI_FONTS: Record<UiFont, string> = {
  segoe: '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif',
  inter: '"Inter Variable", Inter, "Segoe UI", system-ui, sans-serif',
  geist: '"Geist Variable", Geist, "Segoe UI", system-ui, sans-serif',
  plex: '"IBM Plex Sans", "Segoe UI", system-ui, sans-serif',
};

const DISPLAY_FONTS: Record<UiFont, string> = {
  segoe: '"Segoe UI Variable Display", "Segoe UI", system-ui, sans-serif',
  inter: '"Inter Variable", Inter, "Segoe UI", system-ui, sans-serif',
  geist: '"Geist Variable", Geist, "Segoe UI", system-ui, sans-serif',
  plex: '"IBM Plex Sans", "Segoe UI", system-ui, sans-serif',
};

const MONO_FONTS: Record<MonoFont, string> = {
  cascadia: '"Cascadia Mono", "Cascadia Code", Consolas, monospace',
  jetbrains: '"JetBrains Mono Variable", "JetBrains Mono", Consolas, monospace',
  consolas: 'Consolas, "Courier New", monospace',
};

export const UI_FONT_OPTIONS: Array<{ value: UiFont; label: string }> = [
  { value: "segoe", label: "Segoe UI Variable" },
  { value: "inter", label: "Inter" },
  { value: "geist", label: "Geist" },
  { value: "plex", label: "IBM Plex Sans" },
];

export const MONO_FONT_OPTIONS: Array<{ value: MonoFont; label: string }> = [
  { value: "cascadia", label: "Cascadia Mono" },
  { value: "jetbrains", label: "JetBrains Mono" },
  { value: "consolas", label: "Consolas" },
];

function defaults(): SettingsData {
  return {
    version: 2,
    theme: "system",
    tone: "default",
    accent: "#4cc2ff",
    useWindowsAccent: true,
    rowHeight: 30,
    uiFont: "segoe",
    monoFont: "cascadia",
    iconStyle: "shell",
    transparency: true,
    animations: true,
    sidebarWidth: 238,
    showHidden: false,
    singleClickOpen: false,
    deleteMode: "recycle",
    conflictDefault: "ask",
    dragAction: "move",
    restoreSession: true,
    watchChanges: true,
    startPanes: 2,
    integrationNoticeShown: false,
    uiScale: 1,
    updateCheck: true,
    lastUpdateCheck: 0,
    latestVersion: "",
    updateNotified: "",
    keybindings: {},
    macros: [],
    lastPath: "",
    favorites: [],
  };
}

function uid(): string {
  return Math.random().toString(36).slice(2, 10);
}

function samePath(a: string, b: string): boolean {
  const norm = (value: string) => value.toLowerCase().replace(/\\+$/, "");
  return norm(a) === norm(b);
}

function readableOn(color: string): string {
  const luminance = hexLuminance(color);
  return luminance !== null && luminance > 0.62 ? "#04121b" : "#ffffff";
}

function usableAccent(color: string): boolean {
  const luminance = hexLuminance(color);
  return luminance !== null && luminance > 0.08;
}

function hexLuminance(color: string): number | null {
  const hex = color.replace("#", "").trim();
  if (!/^[0-9a-fA-F]{6}$/.test(hex)) return null;
  const red = Number.parseInt(hex.slice(0, 2), 16);
  const green = Number.parseInt(hex.slice(2, 4), 16);
  const blue = Number.parseInt(hex.slice(4, 6), 16);
  if (!Number.isFinite(red) || !Number.isFinite(green) || !Number.isFinite(blue)) {
    return null;
  }
  return (0.299 * red + 0.587 * green + 0.114 * blue) / 255;
}

class SettingsStore {
  data = $state<SettingsData>(defaults());
  system = $state({ dark: true, accent: "#4cc2ff", mica: false });
  ready = $state(false);
  private timer: ReturnType<typeof setTimeout> | undefined;

  async load() {
    try {
      const saved = await loadState<Record<string, unknown>>("settings");
      if (saved && typeof saved === "object") {
        const merged: SettingsData = { ...defaults() };
        for (const key of Object.keys(merged) as Array<keyof SettingsData>) {
          if (key in saved && saved[key] !== undefined && saved[key] !== null) {
            (merged as unknown as Record<string, unknown>)[key] = saved[key];
          }
        }
        merged.version = 2;
        merged.favorites = Array.isArray(saved.favorites)
          ? (saved.favorites as FavoriteGroup[])
          : [];
        if (!Array.isArray(saved.favorites)) merged.favorites = [];
        if (saved.accent === null || saved.accent === undefined) {
          merged.useWindowsAccent = true;
          merged.accent = "#4cc2ff";
        }
        if (typeof saved.rowHeight !== "number") merged.rowHeight = 30;
        if (typeof merged.sidebarWidth !== "number") merged.sidebarWidth = 238;
        this.data = merged;
      }
    } catch {
      this.data = defaults();
    }

    try {
      const [appearance, mica] = await Promise.all([systemAppearance(), windowEffects()]);
      this.system = {
        dark: appearance.dark,
        accent: usableAccent(appearance.accent) ? appearance.accent : "#4cc2ff",
        mica,
      };
    } catch {
      // keep the defaults when the shell is unavailable
    }

    this.ready = true;
    this.applyTheme();
  }

  applyTheme() {
    const dark =
      this.data.theme === "system" ? this.system.dark : this.data.theme === "dark";
    const root = document.documentElement;

    root.dataset.theme = dark ? "dark" : "light";
    root.dataset.tone = this.data.tone;
    root.dataset.motion = this.data.animations ? "on" : "off";
    root.dataset.mica =
      this.system.mica && this.data.transparency ? "true" : "false";

    const accent = this.data.useWindowsAccent ? this.system.accent : this.data.accent;
    root.style.setProperty("--accent", accent);
    root.style.setProperty("--accent-contrast", readableOn(accent));
    root.style.setProperty("--font-ui", UI_FONTS[this.data.uiFont] ?? UI_FONTS.segoe);
    root.style.setProperty(
      "--font-display",
      DISPLAY_FONTS[this.data.uiFont] ?? DISPLAY_FONTS.segoe,
    );
    root.style.setProperty(
      "--font-mono",
      MONO_FONTS[this.data.monoFont] ?? MONO_FONTS.cascadia,
    );
  }

  saveSoon() {
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      void saveState("settings", $state.snapshot(this.data));
    }, 450);
  }

  set<K extends keyof SettingsData>(key: K, value: SettingsData[K]) {
    this.data[key] = value;
    this.saveSoon();
  }

  setTheme(mode: ThemeMode) {
    this.data.theme = mode;
    this.applyTheme();
    this.saveSoon();
  }

  toggleTheme() {
    const dark = document.documentElement.dataset.theme === "dark";
    this.setTheme(dark ? "light" : "dark");
  }

  toggleHidden() {
    this.data.showHidden = !this.data.showHidden;
    this.saveSoon();
  }

  resetPreferences() {
    const favorites = this.data.favorites;
    this.data = defaults();
    this.data.favorites = favorites;
    this.applyTheme();
    this.saveSoon();
  }

  initFavorites(known: KnownFolders) {
    if (this.data.favorites.length) return;
    const items: FavoriteItem[] = [];
    const add = (path: string | null | undefined, label: string) => {
      if (path) items.push({ path, label });
    };
    add(known.home, "Home");
    add(known.desktop, "Desktop");
    add(known.documents, "Documents");
    add(known.downloads, "Downloads");
    add(known.pictures, "Pictures");
    add(known.music, "Music");
    add(known.videos, "Videos");
    this.data.favorites = [{ id: uid(), name: "Quick access", collapsed: false, items }];
    this.saveSoon();
  }

  hasFavorite(path: string): boolean {
    return this.data.favorites.some((group) =>
      group.items.some((item) => samePath(item.path, path)),
    );
  }

  addFavorite(path: string, label?: string) {
    if (!path) return;
    if (!this.data.favorites.length) {
      this.data.favorites = [
        { id: uid(), name: "Favorites", collapsed: false, items: [] },
      ];
    }
    if (this.hasFavorite(path)) return;
    this.data.favorites[0].items.push({ path, label: label || basename(path) });
    this.saveSoon();
  }

  removeFavorite(path: string) {
    for (const group of this.data.favorites) {
      group.items = group.items.filter((item) => !samePath(item.path, path));
    }
    this.saveSoon();
  }

  toggleGroup(id: string) {
    const group = this.data.favorites.find((entry) => entry.id === id);
    if (group) {
      group.collapsed = !group.collapsed;
      this.saveSoon();
    }
  }
}

export const settings = new SettingsStore();
