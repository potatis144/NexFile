import {
  checkConflicts,
  createArchive,
  createFile,
  createFolder,
  deletePaths,
  extractArchive,
  openPath,
  openTerminal,
  openWith,
  readClipboardFiles,
  renamePath,
  revealPath,
  writeClipboardFiles,
  type ArchiverInfo,
  type ConflictPolicy,
  type Entry,
} from "./ipc/api";
import { archivers } from "./state/archivers.svelte";
import { clipboard } from "./state/clipboard.svelte";
import { dialog } from "./state/dialog.svelte";
import { properties } from "./state/properties.svelte";
import { transfers } from "./state/transfers.svelte";
import type { MenuItem } from "./state/ui.svelte";
import { ui } from "./state/ui.svelte";
import type { Tab } from "./state/workspace.svelte";
import { copyText } from "./util/clipboard";
import { basename, joinPath, samePath } from "./util/format";
import { settings } from "./state/settings.svelte";

function message(error: unknown, fallback: string): string {
  return typeof error === "string" ? error : fallback;
}

export function selectionOf(tab: Tab): Entry[] {
  const entries: Entry[] = [];
  if (!tab.selection.size) return entries;
  tab.listing.scan((entry) => {
    if (tab.selection.has(entry.path)) entries.push(entry);
  });
  return entries;
}

export function openEntry(tab: Tab, entry: Entry) {
  if (entry.isDir) {
    tab.navigate(joinPath(tab.path, entry.name));
    return;
  }
  void openPath(entry.path).catch((error) => {
    ui.notify(message(error, "Could not open this file"));
  });
}

export function copySelection(tab: Tab, cut: boolean) {
  const entries = selectionOf(tab);
  if (!entries.length) return;
  const paths = entries.map((entry) => entry.path);
  clipboard.set(paths, cut);
  void writeClipboardFiles(paths).catch(() => {
    ui.notify("Could not write the Windows clipboard");
  });
}

function insideOrSelf(source: string, dest: string): boolean {
  const from = source.toLowerCase().replace(/\\+$/, "");
  const to = dest.toLowerCase().replace(/\\+$/, "");
  return to === from || to.startsWith(`${from}\\`);
}

export async function transferPaths(
  dest: string,
  paths: string[],
  move: boolean,
  onStarted?: () => void,
) {
  const filtered = paths.filter((path) => path && !samePath(path, dest));
  if (!filtered.length) return;

  for (const source of filtered) {
    if (insideOrSelf(source, dest)) {
      ui.notify("Cannot copy or move a folder into itself");
      return;
    }
  }

  let conflicts: string[] = [];
  try {
    conflicts = await checkConflicts(filtered, dest);
  } catch (error) {
    ui.notify(message(error, "Could not check the destination"));
    return;
  }

  const begin = (policy: ConflictPolicy) => {
    void transfers
      .start({ paths: filtered, dest, moveItems: move, policy })
      .then(() => onStarted?.())
      .catch((error) => {
        ui.notify(message(error, "Could not start the transfer"));
      });
  };

  if (conflicts.length) {
    const preferred = settings.data.conflictDefault;
    if (preferred === "ask") {
      dialog.conflicts(conflicts, (policy) => {
        if (policy) begin(policy);
      });
    } else {
      begin(preferred);
    }
  } else {
    begin("replace");
  }
}

export async function pasteInto(tab: Tab) {
  let paths = clipboard.paths;
  let move = clipboard.cut;

  if (!paths.length) {
    try {
      paths = await readClipboardFiles();
    } catch {
      paths = [];
    }
    move = false;
  }

  if (!paths.length) {
    ui.notify("The clipboard does not contain files");
    return;
  }

  await transferPaths(tab.path, paths, move, () => {
    if (move) clipboard.clear();
  });
}

export function deleteSelection(tab: Tab, invert = false, forcePermanent?: boolean) {
  const permanent =
    forcePermanent ?? (settings.data.deleteMode === "permanent" ? !invert : invert);
  const paths = selectionOf(tab).map((entry) => entry.path);
  if (!paths.length) return;

  const run = () => {
    void deletePaths(paths, permanent)
      .then((report) => {
        if (report.failed.length) {
          ui.notify(
            `Could not delete ${report.failed.length} item${report.failed.length === 1 ? "" : "s"}`,
          );
        }
      })
      .catch((error) => ui.notify(message(error, "Delete failed")))
      .finally(() => {
        tab.clearSelection();
        tab.refresh();
      });
  };

  if (permanent) {
    dialog.confirm({
      title: `Delete ${paths.length} item${paths.length === 1 ? "" : "s"} permanently?`,
      message: "This bypasses the Recycle Bin and cannot be undone.",
      confirmLabel: "Delete forever",
      danger: true,
      onConfirm: run,
    });
    return;
  }

  run();
}

export function renameEntry(tab: Tab, entry: Entry) {
  dialog.prompt({
    title: "Rename",
    label: "New name",
    value: entry.name,
    submitLabel: "Rename",
    selectStem: !entry.isDir,
    onSubmit: (value) => {
      void renamePath(entry.path, value)
        .then(() => tab.refresh())
        .catch((error) => ui.notify(message(error, "Rename failed")));
    },
  });
}

export function newFolder(tab: Tab) {
  dialog.prompt({
    title: "New folder",
    label: "Folder name",
    value: "New folder",
    submitLabel: "Create",
    selectStem: false,
    onSubmit: (value) => {
      void createFolder(tab.path, value)
        .then(() => tab.refresh())
        .catch((error) => ui.notify(message(error, "Could not create the folder")));
    },
  });
}

const FILE_TYPES = [
  { id: "blank", label: "Blank file" },
  { id: "txt", label: "Text document", extension: ".txt" },
  { id: "md", label: "Markdown", extension: ".md" },
  { id: "json", label: "JSON", extension: ".json" },
  { id: "html", label: "HTML", extension: ".html" },
  { id: "csv", label: "CSV", extension: ".csv" },
  { id: "bat", label: "Batch script", extension: ".bat" },
];

export function newFile(tab: Tab) {
  dialog.prompt({
    title: "New file",
    label: "File name",
    value: "",
    placeholder: "notes.txt",
    submitLabel: "Create",
    selectStem: false,
    choices: FILE_TYPES,
    onSubmit: (value) => {
      void createFile(tab.path, value)
        .then(() => tab.refresh())
        .catch((error) => ui.notify(message(error, "Could not create the file")));
    },
  });
}

function copyPaths(entries: Entry[]) {
  const text = entries.map((entry) => entry.path).join("\r\n");
  void copyText(text).then((ok) => {
    if (!ok) ui.notify("Could not copy the path");
  });
}

export function copyCurrentPath(tab: Tab) {
  const entries = selectionOf(tab);
  if (entries.length) {
    copyPaths(entries);
    return;
  }
  void copyText(tab.path).then((ok) => {
    if (!ok) ui.notify("Could not copy the path");
  });
}

const ARCHIVE_EXTENSIONS = new Set([
  "zip", "rar", "7z", "tar", "gz", "bz2", "xz", "zst", "cab", "iso",
]);

function isArchive(entry: Entry): boolean {
  return !entry.isDir && ARCHIVE_EXTENSIONS.has(entry.ext.toLowerCase());
}

function promptArchive(tab: Tab, entries: Entry[], tool: ArchiverInfo) {
  const base =
    entries.length === 1
      ? entries[0].name.replace(/\.[^.]+$/, "")
      : basename(tab.path) || "Archive";
  dialog.prompt({
    title: `Create archive with ${tool.name}`,
    label: "Archive name",
    value: `${base}.zip`,
    submitLabel: "Create",
    selectStem: true,
    onSubmit: (value) => {
      const name = value.trim();
      if (!name) return;
      const extension = (name.split(".").pop() ?? "zip").toLowerCase();
      const format = ["zip", "7z", "rar"].includes(extension) ? extension : "zip";
      if (tool.id === "7zip" && format === "rar") {
        ui.notify("7-Zip cannot create RAR archives");
        return;
      }
      if (tool.id === "winrar" && format === "7z") {
        ui.notify("WinRAR cannot create 7z archives");
        return;
      }
      const dest = joinPath(tab.path, name.includes(".") ? name : `${name}.zip`);
      void createArchive(tool.id, entries.map((entry) => entry.path), dest, format).catch(
        (error) => ui.notify(message(error, "Could not start the archiver")),
      );
    },
  });
}

function archiveMenuItems(tab: Tab, entries: Entry[]): MenuItem[] {
  if (!archivers.items.length || !entries.length) return [];
  const items: MenuItem[] = [];
  const singleArchive =
    entries.length === 1 && isArchive(entries[0]) ? entries[0] : null;

  if (singleArchive) {
    const folderName = singleArchive.name.replace(/\.[^.]+$/, "");
    for (const tool of archivers.items) {
      items.push({
        label: `Extract here with ${tool.name}`,
        run: () =>
          void extractArchive(tool.id, singleArchive.path, tab.path).catch((error) =>
            ui.notify(message(error, "Could not start the archiver")),
          ),
      });
      items.push({
        label: `Extract to "${folderName}" with ${tool.name}`,
        run: () =>
          void extractArchive(
            tool.id,
            singleArchive.path,
            joinPath(tab.path, folderName),
          ).catch((error) => ui.notify(message(error, "Could not start the archiver"))),
      });
    }
    items.push({ separator: true });
  }

  for (const tool of archivers.items) {
    items.push({
      label: `Add to ZIP with ${tool.name}…`,
      run: () => promptArchive(tab, entries, tool),
    });
  }

  items.push({ separator: true });
  return items;
}

export function selectionMenu(tab: Tab): MenuItem[] {
  const entries = selectionOf(tab);
  const single = entries.length === 1 ? entries[0] : null;
  const items: MenuItem[] = [];

  if (single) {
    items.push({ label: "Open", shortcut: "Enter", run: () => openEntry(tab, single) });
    if (!single.isDir) {
      items.push({
        label: "Open with…",
        run: () =>
          void openWith(single.path).catch((error) =>
            ui.notify(message(error, "Could not open the dialog")),
          ),
      });
    }
    items.push({ separator: true });
  }

  items.push(
    { label: "Copy", shortcut: "Ctrl+C", run: () => copySelection(tab, false) },
    { label: "Cut", shortcut: "Ctrl+X", run: () => copySelection(tab, true) },
    { label: "Paste", shortcut: "Ctrl+V", run: () => void pasteInto(tab) },
    { separator: true },
  );

  if (single) {
    items.push({
      label: "Rename",
      shortcut: "F2",
      run: () => renameEntry(tab, single),
    });
  }

  items.push({
    label: "Delete",
    shortcut: "Del",
    danger: true,
    run: () => deleteSelection(tab, false),
  });

  items.push({ separator: true });
  items.push({ label: "Copy path", run: () => copyPaths(entries) });
  items.push({
    label: "Reveal in Explorer",
    run: () => {
      if (entries[0]) {
        void revealPath(entries[0].path).catch(() => {});
      }
    },
  });
  if (single) {
    items.push({
      label: "Properties",
      run: () => properties.open(single.path),
    });
  }
  items.push(
    ...archiveMenuItems(tab, entries),
  );
  items.push({
    label: "Open terminal here",
    run: () => void openTerminal(tab.path).catch(() => {}),
  });

  return items;
}

export function backgroundMenu(tab: Tab): MenuItem[] {
  return [
    { label: "New file", shortcut: "Ctrl+N", run: () => newFile(tab) },
    { label: "New folder", shortcut: "Ctrl+Shift+N", run: () => newFolder(tab) },
    { label: "Paste", shortcut: "Ctrl+V", run: () => void pasteInto(tab) },
    { separator: true },
    {
      label: "Open terminal here",
      run: () => void openTerminal(tab.path).catch(() => {}),
    },
    { label: "Refresh", shortcut: "F5", run: () => tab.refresh() },
    {
      label: "Add current folder to favorites",
      run: () => settings.addFavorite(tab.path),
    },
    { separator: true },
    {
      label: settings.data.showHidden ? "Hide hidden items" : "Show hidden items",
      run: () => settings.toggleHidden(),
    },
  ];
}
