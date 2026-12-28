import { describe, expect, it } from "vitest";
import { frost, icicles } from "./ice";

describe("winter panel", () => {
  it("draws icicles only where there is room", () => {
    expect(icicles(232, 14).match(/Z/g)!.length).toBeGreaterThan(3);
    expect(icicles(20, 14)).toBe("");
    expect(frost(1) + frost(-1)).not.toContain("NaN");
  });
});
