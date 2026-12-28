import { describe, expect, it } from "vitest";
import { reach, stats, triangle } from "./stats";
import type { GameView } from "./types";

const game = {
  clock: 600,
  gpm: 500,
  xpm: 400,
  lastHits: 40,
  kills: 2,
  assists: 3,
  deaths: 1,
} as GameView;

const mark = (median: number, goal: number) => ({ median, goal });
const marks = {
  gold_per_min: mark(450, 600),
  xp_per_min: mark(500, 700),
  last_hits_per_min: mark(4, 6),
  kills_per_min: mark(0.1, 0.2),
  assists_per_min: mark(0.3, 0.5),
  deaths_per_min: mark(0.2, 0.3),
};

describe("match statistics", () => {
  it("compares rates with the rank", () => {
    const got = stats(game, marks);
    expect(got.map((s) => [s.key, s.good])).toEqual([
      ["gpm", true],
      ["xpm", false],
      ["lh", true],
      ["fight", true],
      ["deaths", true],
    ]);
    expect(got[2].value).toBe(4);
    expect(got[4].goal).toBeCloseTo(0.1);
  });

  it("waits for a minute and skips missing marks", () => {
    expect(stats({ ...game, clock: 30 }, marks)).toEqual([]);
    expect(stats(game, {})).toEqual([]);
  });

  it("draws a triangle within its bounds", () => {
    expect(reach(900, 600)).toBe(1.25);
    expect(reach(0, 600)).toBe(0.08);
    expect(triangle([1, 1, 1], 50, 50, 40).split(" ")[0]).toBe("50.0,10.0");
  });
});
