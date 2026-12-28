import { describe, expect, it } from "vitest";
import { nextItems, nextSkill, sellHint, stageAt, talentAt } from "./next";
import type { Build, BuildItem } from "./types";

const item = (name: string, cost: number, share = 100, parts: string[] = []): BuildItem => ({
  item: name,
  name,
  cost,
  share,
  parts,
  counters: false,
});

const build: Build = {
  stages: [
    { stage: "start", items: [item("tango", 90)] },
    { stage: "early", items: [item("boots", 500), item("treads", 1400, 80, ["boots"]), item("rare", 900, 5)] },
    { stage: "mid", items: [item("blink", 2250), item("bkb", 4050, 60)] },
    { stage: "late", items: [item("heart", 5000)] },
  ],
  counters: [],
  threats: [],
  swaps: [
    {
      stage: "mid",
      take: { item: "lotus", name: "lotus", cost: 3850, why: {} },
      instead: { item: "bkb", name: "bkb" },
      against: [1],
    },
  ],
  saves: [],
};

const names = (owned: string[], clock: number, gold = 0) =>
  nextItems(build, new Set(owned), clock, gold).map((n) => n.item);

describe("next item", () => {
  it("follows the clock", () => {
    expect([-30, 0, 900, 2100].map(stageAt)).toEqual([0, 1, 2, 3]);
  });

  it("skips owned, cheap, rare and component items and applies the counter swap", () => {
    expect(names([], 300)).toEqual(["treads", "lotus", "blink"]);
    expect(names(["treads", "boots"], 300)).toEqual(["lotus", "blink", "heart"]);
  });

  it("tells how much gold is missing", () => {
    expect(nextItems(build, new Set(), 300, 1000)[0].missing).toBe(400);
    expect(nextItems(build, new Set(), 300, 9000)[0].missing).toBe(0);
  });
});

describe("skills, talents and selling", () => {
  const orders = [
    ["q", "w", "q", "e", "q", "special_bonus_a", "r"],
    ["q", "w", "q", "w", "q", "r"],
    ["w", "q", "q", "e", "q", "r"],
  ];

  it("suggests the skill the player is behind on", () => {
    expect(nextSkill(orders, {})).toBe("q");
    expect(nextSkill(orders, { q: 1 })).toBe("w");
    expect(nextSkill(orders, { q: 1, w: 1 })).toBe("q");
    expect(nextSkill([], {})).toBeNull();
  });

  it("shows the talent of the reached level", () => {
    const talents = [10, 15, 20].map((level) => ({ level, name: String(level), share: 60 }));
    expect(talentAt(talents, 3)?.level).toBe(10);
    expect(talentAt(talents, 17)?.level).toBe(15);
    expect(talentAt([], 25)).toBeNull();
  });

  it("offers to sell a starting item only when the slots are full", () => {
    const full = ["tango", "boots", "wand", "blink", "branches", "ward"];
    expect(sellHint(full, new Set(full), "bkb")).toBe("tango");
    expect(sellHint(full.slice(1), new Set(), "bkb")).toBeNull();
    expect(sellHint(full, new Set(["bkb"]), "bkb")).toBeNull();
  });

  it("counts owned parts in the missing gold", () => {
    expect(nextItems(build, new Set(), 300, 100, 3, { treads: 900 })[0].missing).toBe(800);
  });
});
