export const REPO = "potatis144/NexFile";
export const RELEASES_URL = `https://github.com/${REPO}/releases/latest`;
export const REPO_URL = `https://github.com/${REPO}`;
export const API_URL = `https://api.github.com/repos/${REPO}/releases/latest`;

export async function fetchLatestVersion(): Promise<string | null> {
  const response = await fetch(API_URL, {
    headers: { Accept: "application/vnd.github+json" },
  });
  if (!response.ok) return null;
  const data = (await response.json()) as { tag_name?: string };
  const tag = data.tag_name?.replace(/^v/i, "").trim();
  return tag && /^\d+(\.\d+)*/.test(tag) ? tag : null;
}

export function isNewer(latest: string, current: string): boolean {
  const parse = (value: string) =>
    value
      .replace(/^v/i, "")
      .split("-")[0]
      .split(".")
      .map((part) => Number.parseInt(part, 10) || 0);
  const left = parse(latest);
  const right = parse(current);
  const length = Math.max(left.length, right.length);
  for (let index = 0; index < length; index++) {
    const a = left[index] ?? 0;
    const b = right[index] ?? 0;
    if (a > b) return true;
    if (a < b) return false;
  }
  return false;
}
