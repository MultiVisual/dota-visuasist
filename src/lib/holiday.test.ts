import { describe, expect, it } from "vitest";
import { newYear } from "./holiday";

describe("new year countdown", () => {
  it("counts down in December and greets in early January", () => {
    expect(newYear(new Date(2026, 11, 28))).toEqual({ days: 4 });
    expect(newYear(new Date(2026, 11, 31))).toEqual({ days: 1 });
    expect(newYear(new Date(2027, 0, 3))).toEqual({ days: 0 });
    expect(newYear(new Date(2027, 0, 8))).toBeNull();
    expect(newYear(new Date(2027, 5, 1))).toBeNull();
  });
});
