import type { GameView, Mark } from "./types";

export interface Stat {
  key: "gpm" | "xpm" | "lh" | "fight" | "deaths";
  value: number;
  median: number;
  goal: number;
  /** At least the typical player of the rank. */
  good: boolean;
}

/** Rates are meaningless in the first minute. */
export const FROM_CLOCK = 60;

export function stats(game: GameView, marks: Partial<Record<string, Mark>>): Stat[] {
  if (game.clock < FROM_CLOCK) return [];
  const minutes = game.clock / 60;
  const out: Stat[] = [];
  const add = (key: Stat["key"], value: number, median?: number, goal?: number) => {
    if (median === undefined || goal === undefined) return;
    // Dying is the one number where less is better.
    const good = key === "deaths" ? value <= median : value >= median;
    out.push({ key, value, median, goal, good });
  };
  add("gpm", game.gpm, marks.gold_per_min?.median, marks.gold_per_min?.goal);
  add("xpm", game.xpm, marks.xp_per_min?.median, marks.xp_per_min?.goal);
  add("lh", game.lastHits / minutes, marks.last_hits_per_min?.median, marks.last_hits_per_min?.goal);
  const kills = marks.kills_per_min;
  const assists = marks.assists_per_min;
  if (kills && assists) {
    add("fight", (game.kills + game.assists) / minutes, kills.median + assists.median, kills.goal + assists.goal);
  }
  // Eight of ten die more than this "goal" allows, so the low end of the scale is its mirror.
  const deaths = marks.deaths_per_min;
  if (deaths) add("deaths", game.deaths / minutes, deaths.median, Math.max(0, 2 * deaths.median - deaths.goal));
  return out;
}

/** Radius of a radar corner: 1 is the goal. */
export function reach(value: number, goal: number): number {
  return goal > 0 ? Math.min(1.25, Math.max(0.08, value / goal)) : 0.08;
}

/** SVG points of a triangle with its first corner up. */
export function triangle(radii: [number, number, number], cx: number, cy: number, size: number): string {
  return radii
    .map((r, i) => {
      const angle = -Math.PI / 2 + (i * 2 * Math.PI) / 3;
      return `${(cx + Math.cos(angle) * r * size).toFixed(1)},${(cy + Math.sin(angle) * r * size).toFixed(1)}`;
    })
    .join(" ");
}
