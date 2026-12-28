import { describe, expect, it } from "vitest";
import { causes, remedies } from "./death";
import type { CounterItem, Death } from "./types";

const death = (over: Partial<Death>): Death => ({
  clock: 600,
  fellIn: 2,
  burst: false,
  stunned: false,
  silenced: false,
  hexed: false,
  ...over,
});

const counter = (item: string, tag: string): CounterItem => ({
  item,
  name: item,
  cost: 1000,
  stage: "mid",
  role: "any",
  why: {},
  score: 1,
  against: [{ hero: "x", tags: [tag] }],
});

describe("death analysis", () => {
  it("names what happened", () => {
    expect(causes(death({ burst: true, stunned: true }))).toEqual(["burst", "stunned"]);
    expect(causes(death({ fellIn: 7 }))).toEqual(["slow"]);
    expect(causes(death({ fellIn: null }))).toEqual([]);
  });

  it("offers only items that answer it and are not owned", () => {
    const list = [counter("bkb", "stun"), counter("lotus", "silence"), counter("ghost", "attack_carry")];
    const names = (d: Death, owned: string[] = []) => remedies(d, list, new Set(owned)).map((c) => c.item);
    expect(names(death({ stunned: true }))).toEqual(["bkb"]);
    expect(names(death({ silenced: true }), ["lotus"])).toEqual([]);
    expect(names(death({ fellIn: 8 }))).toEqual(["ghost"]);
  });
});
