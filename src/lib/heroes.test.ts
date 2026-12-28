import { describe, expect, it } from "vitest";
import { filterSort } from "./heroes";
import type { HeroRow } from "./types";

const hero = (name: string, primaryAttr: HeroRow["primaryAttr"], winRate: number | null): HeroRow => ({
  id: 0,
  slug: name.toLowerCase(),
  name,
  primaryAttr,
  roles: [],
  picks: 0,
  winRate,
  pickRate: null,
});

const rows = [hero("Lina", "int", 48), hero("Axe", "str", 52), hero("Lion", "int", null)];
const names = (list: HeroRow[]) => list.map((h) => h.name);

describe("filterSort", () => {
  it("filters by name and attribute", () => {
    expect(names(filterSort(rows, " LI ", "int", "name"))).toEqual(["Lina", "Lion"]);
    expect(names(filterSort(rows, "", "str", "name"))).toEqual(["Axe"]);
  });

  it("sorts by win rate with missing data last", () => {
    expect(names(filterSort(rows, "", "any", "winRate"))).toEqual(["Axe", "Lina", "Lion"]);
  });
});
