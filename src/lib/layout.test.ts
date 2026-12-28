import { describe, expect, it } from "vitest";
import { defaultLayout, readLayout } from "./layout";

describe("overlay layout", () => {
  it("keeps saved places and repairs broken ones", () => {
    const got = readLayout({ next: { x: 0.2, y: 7, s: 9, on: false }, junk: { x: 1 }, kit: { x: "a" } });
    expect(got.next).toEqual({ x: 0.2, y: 0.95, s: 1.8, on: false });
    expect(got.kit).toEqual(defaultLayout().kit);
    expect(readLayout(null)).toEqual(defaultLayout());
    expect(Object.keys(got)).not.toContain("junk");
  });
});
