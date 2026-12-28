import type { Attr, HeroRow } from "./types";

export const SORTS = ["name", "winRate", "pickRate"] as const;
export type Sort = (typeof SORTS)[number];

export function filterSort(
  rows: readonly HeroRow[],
  query: string,
  attr: Attr | "any",
  sort: Sort,
): HeroRow[] {
  const needle = query.trim().toLowerCase();
  return rows
    .filter((h) => (attr === "any" || h.primaryAttr === attr) && h.name.toLowerCase().includes(needle))
    .sort((a, b) => {
      // Heroes without data go last.
      const diff = sort === "name" ? 0 : (b[sort] ?? -1) - (a[sort] ?? -1);
      return diff || a.name.localeCompare(b.name, "en");
    });
}
