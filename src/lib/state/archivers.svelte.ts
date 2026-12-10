import { listArchivers, type ArchiverInfo } from "../ipc/api";

class ArchiverStore {
  items = $state<ArchiverInfo[]>([]);
  loaded = $state(false);

  async load() {
    try {
      this.items = await listArchivers();
    } catch {
      this.items = [];
    }
    this.loaded = true;
  }
}

export const archivers = new ArchiverStore();
