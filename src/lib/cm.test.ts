import { describe, expect, it } from "vitest";
import { lists, STEPS } from "./cm";

describe("captain's mode", () => {
  it("has 14 bans and 5 picks per team", () => {
    const count = (action: string, first: boolean) =>
      STEPS.filter((s) => s.action === action && s.first === first).length;
    expect([count("ban", true), count("ban", false)]).toEqual([7, 7]);
    expect([count("pick", true), count("pick", false)]).toEqual([5, 5]);
  });

  it("assigns picks by side", () => {
    const history = STEPS.map((_, i) => i + 1);
    const first = lists(history, true);
    const second = lists(history, false);
    expect(first.allies).toEqual(second.enemies);
    expect(first.bans).toHaveLength(14);
    expect(first.allies[0]).toBe(8);
  });
});
