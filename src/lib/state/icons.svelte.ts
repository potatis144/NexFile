import { getIcon, type Entry } from "../ipc/api";

export function iconKey(entry: Entry): string {
  return entry.isDir ? "dir" : `file:${entry.ext.toLowerCase()}`;
}

class IconStore {
  value = $state.raw<Record<string, string | null>>({});
  private pending = new Set<string>();

  get(entry: Entry): string | null {
    return this.value[iconKey(entry)] ?? null;
  }

  ensure(entries: Entry[]) {
    const missing: string[] = [];
    const seen = new Set<string>();
    for (const entry of entries) {
      const key = iconKey(entry);
      if (key in this.value || this.pending.has(key) || seen.has(key)) continue;
      seen.add(key);
      missing.push(key);
    }
    if (!missing.length) return;

    for (const key of missing) this.pending.add(key);

    void Promise.all(
      missing.map(async (key) => {
        const isDir = key === "dir";
        const ext = isDir ? "" : key.slice(5);
        try {
          return [key, await getIcon(ext, isDir, 32)] as const;
        } catch {
          return [key, null] as const;
        } finally {
          this.pending.delete(key);
        }
      }),
    ).then((pairs) => {
      const next = { ...this.value };
      for (const [key, value] of pairs) next[key] = value;
      this.value = next;
    });
  }
}

export const icons = new IconStore();
