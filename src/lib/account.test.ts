import { describe, expect, it } from "vitest";
import { accountId } from "./account";

describe("accountId", () => {
  it("reads every supported form", () => {
    expect(accountId(" 123456789 ")).toBe(123456789);
    expect(accountId("https://www.opendota.com/players/123456789")).toBe(123456789);
    expect(accountId("https://steamcommunity.com/profiles/76561198083722517/")).toBe(123456789);
  });

  it("rejects the rest", () => {
    for (const bad of ["", "abc", "12a", "0", "99999999999", "https://steamcommunity.com/id/name"]) {
      expect(accountId(bad)).toBeNull();
    }
  });
});
