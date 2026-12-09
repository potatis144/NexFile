# NexFile

A modern, local-first Windows file navigator built with Tauri 2, Rust and Svelte 5.
Two panes side by side, tabs, Miller columns (next), and the visual calm of the Windows 11
shell rather than the chrome of a 2003 file manager.

Status: **M2.5 — Settings**. Browsing, navigation, sorting, selection, filtering, session restore,
live refresh, file operations, transfers, clipboard interop, drag and drop, context menus and a
full settings tab work. Miller columns, preview, and the native shell-menu fallback are next.

## Screenshots

![NexFile dual-pane file manager in dark theme](img/nexfile-main.png)

| Appearance settings | Light theme |
| --- | --- |
| ![NexFile settings tab](img/nexfile-settings.png) | ![NexFile in light theme](img/nexfile-light.png) |

## Requirements

- Windows 10 (1809+) or Windows 11
- Node.js 20+ and npm
- Rust stable with the MSVC target
- Visual Studio 2022 Build Tools with **Desktop development with C++**
- WebView2 Runtime (preinstalled on Windows 11)

## Develop

```powershell
npm install
npm run tauri dev
```

Checks:

```powershell
npm run build     # svelte-check + vite build
cargo test --manifest-path src-tauri/Cargo.toml
```

Release installer (NSIS, current-user):

```powershell
npm run tauri build
```

## What works

- Frameless window with custom title bar and Windows 11 Mica when available
- Sidebar with drive usage bars and grouped favorites
- Up to four panes, tabs per pane, per-tab history
- Virtualized details list: name, size, type, modified
- Windows shell icons or NexFile's colored line icon set
- Natural name sorting, sortable columns, folders first
- Keyboard navigation and multi-select
- Per-folder filter (`Ctrl+F`) applied server-side over the full listing
- Live folder refresh through a filesystem watcher
- Session and settings restore (JSON in `%LOCALAPPDATA%\NexFile`)
- `Ctrl+K` command palette over actions, drives, favorites and typed paths
- Settings tab (`Ctrl+,`): theme mode, tone presets, accent, density, bundled fonts,
  icon style, transparency, animations, click behavior, delete and conflict defaults,
  drag default, session/watcher toggles, start layout, sidebar width, shortcut reference,
  config folder, copy settings JSON, reset
- Light/dark themes following Windows, Windows accent or a custom accent
- New folder, rename, delete to Recycle Bin, permanent delete with confirmation
- Copy/cut/paste with real `CF_HDROP` clipboard interop in both directions
- Transfer engine with progress, speed, ETA, pause, cancel and error reporting
- Conflict handling: replace, skip, or keep both, applied to the whole batch
- Context menu on items and empty space
- Drag and drop between panes and from Explorer into either pane or a folder
- Properties dialog and Open with from the context menu
- Browser context menu suppressed; text fields get a small Cut/Copy/Paste menu

## Keyboard

| Keys | Action |
| --- | --- |
| `Ctrl+K` | Command palette |
| `Ctrl+,` | Settings |
| `Ctrl+L` | Edit the path |
| `Ctrl+F` | Filter the current folder |
| `Ctrl+T` / `Ctrl+W` | New / close tab |
| `Ctrl+\` | Split pane |
| `Ctrl+Tab` / `Tab` (in a list) | Switch pane |
| `Alt+Left` / `Alt+Right` / `Alt+Up` | Back / forward / parent |
| `Enter` / double-click | Open |
| `Backspace` | Parent folder |
| `F2` | Rename |
| `Delete` / `Shift+Delete` | Recycle / delete permanently |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copy / cut / paste |
| `Ctrl+Shift+N` | New folder |
| `Ctrl+A` | Select all (loads the full listing) |
| `F5` | Refresh |

## Layout

```
src/App.svelte                  app shell, shortcuts, session + settings wiring
src/lib/actions.ts              selection-aware file actions and menu definitions
src/lib/components/             TitleBar, Sidebar, Pane, TabStrip, PathBar, FileList,
                                StatusBar, CommandPalette, ContextMenu, TransferPanel,
                                DialogHost, SettingsView, Segmented, FileGlyph
src/lib/state/                  settings, workspace/tabs/listings, icon cache, clipboard,
                                transfers, drag, dialogs, UI store
src/lib/ipc/api.ts              typed Tauri command wrappers
src/lib/util/                   path math, formatting, fuzzy matching, clipboard
src-tauri/src/listing.rs        directory reads, natural sort, paged listing cache
src-tauri/src/ops.rs            folder/rename/delete, transfer engine, clipboard files
src-tauri/src/icons.rs          shell icon extraction (HICON -> PNG data URI)
src-tauri/src/system.rs         drives, known folders, open/reveal/terminal/appearance
src-tauri/src/watch.rs          debounced non-recursive folder watcher
src-tauri/src/store.rs          settings/session JSON persistence
```

Large folders are read and sorted once in Rust, then fetched in 400-entry chunks as the
list scrolls, so a 100k-file folder stays responsive. Transfers run on a background thread
and stream progress events to the panel.

## Notes

- No network calls, accounts, telemetry or sync.
- Nothing here runs elevated; access-denied folders surface as an error with a retry.
- Settings and session live in `%LOCALAPPDATA%\NexFile`; settings use schema version 2.
- Cut uses NexFile's own move intent; Explorer sees the clipboard as a normal file copy.
- Fonts: Segoe UI Variable ships with Windows; Inter, Geist, IBM Plex Sans and
  JetBrains Mono are bundled through Fontsource.
- Miller columns, dragging out to Explorer, the native "More options" shell menu (WinRAR,
  7-Zip and other shell extensions) and archive handling are still open.

## License

MIT © 2026 Potatis

