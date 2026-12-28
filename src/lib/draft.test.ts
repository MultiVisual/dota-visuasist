import { describe, expect, it } from "vitest";
import { addHero, addScanned, confirmed, emptyTeams, LIMITS, removeHero } from "./draft";

describe("draft lists", () => {
  it("refuses duplicates across lists and overflow", () => {
    let teams = addHero(emptyTeams(), "enemies", 1);
    teams = addHero(teams, "allies", 1);
    expect(teams.allies).toEqual([]);
    for (let id = 2; id < 10; id++) teams = addHero(teams, "allies", id);
    expect(teams.allies).toHaveLength(LIMITS.allies);
    expect(removeHero(teams, "enemies", 1).enemies).toEqual([]);
  });

  it("merges scanned heroes without the skipped ones", () => {
    const start = addHero(emptyTeams(), "enemies", 1);
    const got = addScanned(start, { allies: [2, 3], enemies: [1, 4, 5], bans: [] }, [3, 5]);
    expect(got.enemies).toEqual([1, 4]);
    expect(got.allies).toEqual([2]);
  });

  it("accepts only heroes seen twice", () => {
    const seen = confirmed(
      { allies: [1, 2], enemies: [3], bans: [] },
      { allies: [2], enemies: [3, 4], bans: [] },
    );
    expect(seen).toEqual({ allies: [2], enemies: [3], bans: [] });
  });
});
