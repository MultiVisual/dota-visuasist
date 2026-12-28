import { describe, expect, it } from "vitest";
import { arc, bottomDrift, bump, topCap } from "./snow";

describe("snow", () => {
  it("follows the rounded corners", () => {
    expect(arc(0, 100, 20)).toBe(20);
    expect(arc(50, 100, 20)).toBe(0);
    for (let t = 0; t < 40; t += 0.7) {
      expect(bump(t)).toBeGreaterThanOrEqual(0);
      expect(bump(t)).toBeLessThanOrEqual(1);
    }
  });

  it("draws closed shapes and nothing for a tiny panel", () => {
    for (const d of [topCap(300, 24), bottomDrift(300, 24)]) {
      expect(d.startsWith("M")).toBe(true);
      expect(d.endsWith("Z")).toBe(true);
      expect(d).not.toContain("NaN");
    }
    expect(topCap(5, 24)).toBe("");
    expect(bottomDrift(5, 24)).toBe("");
  });
});
