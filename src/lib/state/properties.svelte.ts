import { fileProperties, type FileProperties } from "../ipc/api";

class PropertiesStore {
  path = $state<string | null>(null);
  data = $state<FileProperties | null>(null);
  loading = $state(false);
  error = $state("");

  open(path: string) {
    this.path = path;
    this.data = null;
    this.error = "";
    this.loading = true;
    void fileProperties(path)
      .then((data) => {
        if (this.path !== path) return;
        this.data = data;
      })
      .catch((error) => {
        if (this.path !== path) return;
        this.error = typeof error === "string" ? error : "Could not read properties";
      })
      .finally(() => {
        if (this.path === path) this.loading = false;
      });
  }

  close() {
    this.path = null;
    this.data = null;
    this.error = "";
  }
}

export const properties = new PropertiesStore();
