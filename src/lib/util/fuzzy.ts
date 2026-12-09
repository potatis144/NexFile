export function fuzzyScore(query: string, text: string): number {
  const q = query.trim().toLowerCase();
  if (!q) return 0;
  const target = text.toLowerCase();
  let cursor = 0;
  let score = 0;
  let streak = 0;

  for (const char of q) {
    if (char === " ") continue;
    let found = -1;
    for (let i = cursor; i < target.length; i++) {
      if (target[i] === char) {
        found = i;
        break;
      }
    }
    if (found < 0) return -1;
    streak = found === cursor ? streak + 1 : 0;
    score += 10 + streak * 6;
    const before = found === 0 ? "" : target[found - 1];
    if (found === 0 || before === " " || before === "\\" || before === "-" || before === "/") {
      score += 14;
    }
    cursor = found + 1;
  }

  score -= Math.max(0, target.length - q.length) * 0.35;
  return score;
}

export function fuzzyFilter<T>(items: T[], query: string, text: (item: T) => string): T[] {
  if (!query.trim()) return items;
  return items
    .map((item) => ({ item, score: fuzzyScore(query, text(item)) }))
    .filter((entry) => entry.score >= 0)
    .sort((a, b) => b.score - a.score)
    .map((entry) => entry.item);
}
