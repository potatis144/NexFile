# NexFile

A modern, local-first Windows file navigator built with Tauri 2, Rust and Svelte 5.
Two panes side by side, tabs, Miller columns (next), and the visual calm of the Windows 11
shell rather than the chrome of a 2003 file manager.

Status: **M3 — Windows integration**. Browsing, navigation, sorting, selection, filtering,
session restore, live refresh, file operations, transfers, clipboard interop, drag and drop,
context menus, a full settings tab, and Explorer integration work. Miller columns and preview
are next.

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
- Session and settings restore (JSON in `%LOCALAPPDATA%\NexFileData`)
- `Ctrl+K` command palette over actions, drives, favorites and typed paths
- Settings tab (`Ctrl+,`): theme mode, tone presets, accent, density, **UI scale**,
  bundled fonts, icon style, transparency, animations, click behavior, delete/conflict
  defaults, drag default, session/watcher toggles, start layout, sidebar
  width, rebindable shortcuts, macros, integration, config folder, reset
- Light/dark themes following Windows, Windows accent or a custom accent
- New file with type presets (blank, text, Markdown, JSON, HTML, CSV, batch), new folder,
  rename, delete to Recycle Bin, permanent delete with confirmation
- Copy/cut/paste with real `CF_HDROP` clipboard interop in both directions
- Transfer engine with progress, speed, ETA, pause, cancel and error reporting
- Conflict handling: replace, skip, or keep both, applied to the whole batch
- Context menu on items and empty space
- Drag and drop between panes, from Explorer into either pane or a folder, and out to
  Explorer, the desktop, browsers or other apps
- Fixed **Open with** (`SHOpenWithDialog`) and **Properties** (`SHObjectProperties`)
- NexFile properties panel with SHA-256, attributes, timestamps and link target
- Rebindable shortcuts, command macros, and browser-style mouse back/forward buttons
- About tab: version, GitHub, credits, system specs, copy diagnostics, and an optional
  GitHub update check with no automatic download
- Archiver actions: detect WinRAR and 7-Zip for extract-here, extract-to-folder, and
  add-to-ZIP
- Browser context menu suppressed; text fields get a small Cut/Copy/Paste menu
- Explorer integration: context menu entries, toggleable folder handler, startup entry,
  single-instance CLI, install-time setup, and uninstall cleanup

## Keyboard

| Keys | Action |
| --- | --- |
| `Ctrl+K` | Command palette |
| `Ctrl+,` | Settings |
| `Ctrl+L` | Edit the path |
| `Ctrl+F` | Filter the current folder |
| `Ctrl+T` / `Ctrl+W` | New / close tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous tab |
| `Ctrl+\` | Split pane |
| `Tab` (in a list) | Switch pane |
| `Alt+Left` / `Alt+Right` / `Alt+Up` | Back / forward / parent |
| Mouse back / forward | Back / forward |
| `Enter` / double-click | Open |
| `Backspace` | Parent folder |
| `F2` | Rename |
| `Delete` / `Shift+Delete` | Recycle / delete permanently |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copy / cut / paste |
| `Ctrl+N` | New file |
| `Ctrl+Shift+N` | New folder |
| `Ctrl+Shift+H` | Toggle hidden items |
| `Ctrl+Alt+T` | Open terminal here |
| `Alt+C` | Copy current path |
| `Ctrl+A` | Select all (loads the full listing) |
| `F5` | Refresh |

All of these can be rebound in Settings → Keyboard, which also supports command macros.

## Windows integration

Settings → Advanced → **Explorer integration** opens a per-user setup dialog:

- **Open in NexFile from Explorer** adds entries for folders, folder backgrounds and drives.
- **Use NexFile when opening folders** is experimental. It registers the default verb and the
  `open` command for `Folder`, `Directory` and `Drive`, so double-clicking a folder on the
  desktop or in Explorer opens it in NexFile. Special shell locations are handed back to
  Explorer.
- **Start NexFile with Windows** adds a startup entry.
- **Restore defaults** removes every registry value NexFile added, using a backup written to
  `%LOCALAPPDATA%\NexFileData\integration-backup.json`.

The installer enables the context menu and folder handling for the **current user**
automatically. NexFile shows a one-time notice after that; the dialog above can change or
disable it. Uninstalling runs the same restore path before files are removed, so Explorer
returns to its normal behavior. Settings and favorites are kept.

Everything is `HKCU` (no admin, no elevation) and reversible. `Win+E`, the taskbar icon and
Open/Save dialogs always remain Explorer. Windows 11's modern context menu needs a packaged
COM shell extension and is not included yet.

## Layout

```
src/App.svelte                  app shell, shortcuts, session + settings wiring
src/lib/actions.ts              selection-aware file actions and menu definitions
src/lib/commands.ts             rebindable command registry
src/lib/updates.ts              GitHub release version check
src/lib/components/             TitleBar, Sidebar, Pane, TabStrip, PathBar, FileList,
                                StatusBar, CommandPalette, ContextMenu, TransferPanel,
                                DialogHost, SettingsView, Segmented, FileGlyph
src/lib/state/                  settings, workspace/tabs/listings, icon cache, clipboard,
                                transfers, drag, dialogs, UI store
src/lib/ipc/api.ts              typed Tauri command wrappers
src/lib/util/                   path math, formatting, fuzzy matching, clipboard
src-tauri/src/listing.rs        directory reads, natural sort, paged listing cache
src-tauri/src/archivers.rs      WinRAR/7-Zip detection and actions
src-tauri/src/ops.rs            file/folder create, rename, delete, transfer engine, clipboard files
src-tauri/src/dragout.rs        Windows shell drag-out (CF_HDROP) to the desktop and other apps
src-tauri/src/icons.rs          shell icon extraction (HICON -> PNG data URI)
src-tauri/src/system.rs         drives, known folders, open/reveal/terminal/appearance
src-tauri/src/watch.rs          debounced non-recursive folder watcher
src-tauri/src/store.rs          settings/session JSON persistence
```

Large folders are read and sorted once in Rust, then fetched in 400-entry chunks as the
list scrolls, so a 100k-file folder stays responsive. Transfers run on a background thread
and stream progress events to the panel.

## Notes

- No accounts, telemetry, remote logging or sync. The only network request is the optional
  GitHub update check in About; it sends no data beyond a normal HTTPS request and can be
  disabled.
- Nothing here runs elevated; access-denied folders surface as an error with a retry.
- Settings and session live in `%LOCALAPPDATA%\NexFileData` (schema version 2), separate from
  the install directory, so they survive uninstall. Older builds stored them under
  `%LOCALAPPDATA%\NexFile`; they are migrated on first launch.
- Cut uses NexFile's own move intent; Explorer sees the clipboard as a normal file copy.
- Third-party notices, including the bundled fonts' SIL OFL texts, live in
  `THIRD_PARTY_LICENSES.md` and are bundled with the installer.
- Fonts: Segoe UI Variable ships with Windows; Inter, Geist, IBM Plex Sans and
  JetBrains Mono are bundled through Fontsource.
- Miller columns, the native "More options" shell menu (WinRAR, 7-Zip and other shell
  extensions) and archive handling are still open.

## License

MIT © 2026 Potatis

