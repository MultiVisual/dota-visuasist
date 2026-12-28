import type { Side } from "./types";

/** Slots per list: the user takes the fifth allied slot. */
export const LIMITS: Record<Side, number> = { allies: 4, enemies: 5, bans: 16 };

export type Teams = Record<Side, number[]>;

export const emptyTeams = (): Teams => ({ allies: [], enemies: [], bans: [] });

export const isTaken = (teams: Teams, id: number) =>
  teams.allies.includes(id) || teams.enemies.includes(id) || teams.bans.includes(id);

/** Adds a hero to a list; does nothing when it is taken or the list is full. */
export function addHero(teams: Teams, side: Side, id: number): Teams {
  if (isTaken(teams, id) || teams[side].length >= LIMITS[side]) return teams;
  return { ...teams, [side]: [...teams[side], id] };
}

export const removeHero = (teams: Teams, side: Side, id: number): Teams => ({
  ...teams,
  [side]: teams[side].filter((x) => x !== id),
});

/** Adds recognized heroes; never removes what is already there. */
export function addScanned(
  teams: Teams,
  found: Teams,
  skip: readonly number[],
): Teams {
  let out = teams;
  for (const side of ["bans", "enemies", "allies"] as const) {
    for (const id of found[side]) if (!skip.includes(id)) out = addHero(out, side, id);
  }
  return out;
}

/** Keeps what two scans in a row agree on, so a passing hover is not taken for a pick. */
export function confirmed(now: Teams, before: Teams): Teams {
  const both = (side: Side) => now[side].filter((id) => before[side].includes(id));
  return { allies: both("allies"), enemies: both("enemies"), bans: both("bans") };
}
