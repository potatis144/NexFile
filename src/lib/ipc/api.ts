import { invoke } from "@tauri-apps/api/core";

export type SortKey = "name" | "size" | "type" | "modified";

export interface Entry {
  name: string;
  path: string;
  isDir: boolean;
  size: number;
  modified: number;
  created: number;
  ext: string;
  hidden: boolean;
}

export interface ListingInfo {
  id: number;
  path: string;
  total: number;
  entries: Entry[];
}

export interface Drive {
  path: string;
  label: string;
  total: number;
  free: number;
  kind: string;
}

export interface KnownFolders {
  home: string;
  desktop: string | null;
  documents: string | null;
  downloads: string | null;
  pictures: string | null;
  music: string | null;
  videos: string | null;
}

export interface Appearance {
  dark: boolean;
  accent: string;
}

export const listDrives = () => invoke<Drive[]>("list_drives");

export const getKnownFolders = () => invoke<KnownFolders>("get_known_folders");

export const openListing = (args: {
  path: string;
  sortKey: SortKey;
  sortDesc: boolean;
  showHidden: boolean;
  filter: string;
}) => invoke<ListingInfo>("open_listing", args);

export const readListing = (id: number, offset: number, count: number) =>
  invoke<Entry[]>("read_listing", { id, offset, count });

export const closeListing = (id: number) => invoke<void>("close_listing", { id });

export const getIcon = (ext: string, isDir: boolean, size = 32) =>
  invoke<string | null>("get_icon", { ext, isDir, size });

export const openPath = (path: string) => invoke<void>("open_path", { path });

export const revealPath = (path: string) => invoke<void>("reveal_path", { path });

export const openTerminal = (path: string) => invoke<void>("open_terminal", { path });

export const openProperties = (path: string) => invoke<void>("open_properties", { path });

export const openWith = (path: string) => invoke<void>("open_with", { path });

export interface DeleteFailure {
  path: string;
  error: string;
}

export interface DeleteReport {
  deleted: string[];
  failed: DeleteFailure[];
}

export type ConflictPolicy = "replace" | "skip" | "keep";

export interface TransferRequest {
  paths: string[];
  dest: string;
  moveItems: boolean;
  policy: ConflictPolicy;
}

export interface TransferProgress {
  id: number;
  phase: string;
  filesDone: number;
  filesTotal: number;
  bytesDone: number;
  bytesTotal: number;
  current: string;
}

export interface TransferDone {
  id: number;
  dest: string;
  canceled: boolean;
  errors: string[];
  filesDone: number;
  bytesDone: number;
}

export const createFolder = (parent: string, name: string) =>
  invoke<string>("create_folder", { parent, name });

export const createFile = (parent: string, name: string) =>
  invoke<string>("create_file", { parent, name });

export const startDragOut = (paths: string[], mode: "move" | "copy") =>
  invoke<void>("start_drag_out", { paths, mode });

export const renamePath = (path: string, newName: string) =>
  invoke<string>("rename_path", { path, newName });

export const deletePaths = (paths: string[], permanent: boolean) =>
  invoke<DeleteReport>("delete_paths", { paths, permanent });

export const checkConflicts = (paths: string[], dest: string) =>
  invoke<string[]>("check_conflicts", { paths, dest });

export const startTransfer = (request: TransferRequest) =>
  invoke<number>("start_transfer", { request });

export const cancelTransfer = (id: number) => invoke<void>("cancel_transfer", { id });

export const pauseTransfer = (id: number, paused: boolean) =>
  invoke<void>("pause_transfer", { id, paused });

export const writeClipboardFiles = (paths: string[]) =>
  invoke<void>("write_clipboard_files", { paths });

export const readClipboardFiles = () => invoke<string[]>("read_clipboard_files");

export const readClipboardText = () => invoke<string>("read_clipboard_text");

export const configDir = () => invoke<string>("config_dir");

export interface IntegrationStatus {
  exePath: string;
  contextMenu: boolean;
  folderHandler: boolean;
  startup: boolean;
  backupPresent: boolean;
}

export interface IntegrationOptions {
  contextMenu: boolean;
  folderHandler: boolean;
  startup: boolean;
}

export interface FileProperties {
  name: string;
  path: string;
  kind: string;
  size: number;
  created: number;
  modified: number;
  accessed: number;
  attributes: string[];
  isDir: boolean;
  hidden: boolean;
  system: boolean;
  readOnly: boolean;
  sha256: string | null;
  target: string | null;
}

export interface SystemInfo {
  os: string;
  build: string;
  arch: string;
  cpu: string;
  cores: number;
  memory: number;
  webview2: string | null;
  appVersion: string;
}

export interface ArchiverInfo {
  id: string;
  name: string;
  path: string;
}

export const integrationStatus = () => invoke<IntegrationStatus>("integration_status");

export const applyIntegration = (options: IntegrationOptions) =>
  invoke<IntegrationStatus>("apply_integration", { options });

export const restoreIntegration = () => invoke<IntegrationStatus>("restore_integration");

export const integrationTest = () => invoke<string>("integration_test");

export const initialPath = () => invoke<string | null>("initial_path");

export const fileProperties = (path: string) =>
  invoke<FileProperties>("file_properties", { path });

export const systemInfo = () => invoke<SystemInfo>("system_info");

export const listArchivers = () => invoke<ArchiverInfo[]>("list_archivers");

export const extractArchive = (archiver: string, archive: string, dest: string) =>
  invoke<void>("extract_archive", { archiver, archive, dest });

export const createArchive = (
  archiver: string,
  paths: string[],
  dest: string,
  format: string,
) => invoke<void>("create_archive", { archiver, paths, dest, format });

export const loadState = <T>(name: string) => invoke<T | null>("load_state", { name });

export const saveState = (name: string, value: unknown) =>
  invoke<void>("save_state", { name, value });

export const systemAppearance = () => invoke<Appearance>("system_appearance");

export const windowEffects = () => invoke<boolean>("window_effects");

export const watchPath = (watchId: number, path: string) =>
  invoke<void>("watch_path", { watchId, path });

export const unwatchPath = (watchId: number) => invoke<void>("unwatch_path", { watchId });
