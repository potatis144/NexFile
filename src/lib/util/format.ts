export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB", "PB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit++;
  }
  const digits = unit === 0 ? 0 : value < 10 ? 2 : value < 100 ? 1 : 0;
  return `${value.toFixed(digits)} ${units[unit]}`;
}

export function formatDate(ms: number): string {
  if (!ms) return "";
  const date = new Date(ms);
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

export function splitPath(path: string): Array<{ label: string; path: string }> {
  if (!path) return [];
  if (path.startsWith("\\\\")) {
    const parts = path.slice(2).split("\\").filter(Boolean);
    if (!parts.length) return [];
    const root = `\\\\${parts.slice(0, 2).join("\\")}`;
    const crumbs = [{ label: root, path: `${root}\\` }];
    let acc = root;
    for (const part of parts.slice(2)) {
      acc += `\\${part}`;
      crumbs.push({ label: part, path: acc });
    }
    return crumbs;
  }
  const parts = path.replace(/\//g, "\\").split("\\").filter(Boolean);
  if (!parts.length) return [];
  const crumbs = [{ label: parts[0], path: `${parts[0]}\\` }];
  let acc = parts[0];
  for (const part of parts.slice(1)) {
    acc += `\\${part}`;
    crumbs.push({ label: part, path: acc });
  }
  return crumbs;
}

export function joinPath(base: string, name: string): string {
  if (!base) return name;
  return base.endsWith("\\") ? `${base}${name}` : `${base}\\${name}`;
}

export function parentPath(path: string): string {
  const trimmed = path.replace(/[\\/]+$/, "");
  if (!trimmed) return path;
  if (/^[A-Za-z]:$/.test(trimmed)) return `${trimmed}\\`;
  if (trimmed.startsWith("\\\\")) {
    const parts = trimmed.slice(2).split("\\").filter(Boolean);
    if (parts.length <= 2) return `${trimmed}\\`;
  }
  const cut = trimmed.lastIndexOf("\\");
  if (cut < 0) return `${trimmed}\\`;
  const parent = trimmed.slice(0, cut);
  if (/^[A-Za-z]:$/.test(parent)) return `${parent}\\`;
  return parent;
}

export function basename(path: string): string {
  const trimmed = path.replace(/[\\/]+$/, "");
  if (!trimmed) return path;
  const cut = Math.max(trimmed.lastIndexOf("\\"), trimmed.lastIndexOf("/"));
  return cut >= 0 ? trimmed.slice(cut + 1) : trimmed;
}

export function samePath(a: string, b: string): boolean {
  const normalize = (value: string) => value.toLowerCase().replace(/\\+$/, "");
  return normalize(a) === normalize(b);
}

export function isAbsolutePath(value: string): boolean {
  return /^[A-Za-z]:[\\/]/.test(value) || value.startsWith("\\\\");
}

export function driveRoot(path: string): string {
  const match = /^[A-Za-z]:\\/.exec(path);
  return match ? match[0] : "";
}
