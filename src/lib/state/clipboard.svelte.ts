class ClipboardStore {
  paths = $state<string[]>([]);
  cut = $state(false);

  set(paths: string[], cut: boolean) {
    this.paths = [...paths];
    this.cut = cut;
  }

  clear() {
    this.paths = [];
    this.cut = false;
  }

  has(path: string): boolean {
    return this.paths.includes(path);
  }
}

export const clipboard = new ClipboardStore();
