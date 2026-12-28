import type { Build, BuildItem, HeroGuide, Swap } from "./types";

export interface NextItem {
  item: string;
  name: string;
  cost: number;
  /** Gold still missing. */
  missing: number;
  /** Answers the enemy draft. */
  counter: boolean;
}

const STAGES = ["start", "early", "mid", "late"] as const;
/** Cheaper purchases are not goals worth announcing. */
const MIN_COST = 400;
/** Items bought much less often than the top one of a stage are situational. */
const MIN_SHARE = 25;

/** The stage of a build the game clock is in. */
export function stageAt(clock: number): number {
  if (clock < 0) return 0;
  if (clock < 900) return 1;
  return clock < 2100 ? 2 : 3;
}

/**
 * What to buy next: popular items of the previous and later stages that are not owned,
 * with the counter swaps of the draft in front of the items they replace.
 * `owned` holds the player's items together with their components.
 */
export function nextItems(
  build: Build,
  owned: ReadonlySet<string>,
  clock: number,
  gold: number,
  count = 3,
  remaining: Partial<Record<string, number>> = {},
): NextItem[] {
  const from = Math.max(0, stageAt(clock) - 1);
  const stages = build.stages.filter((s) => STAGES.indexOf(s.stage) >= from);
  // A part of another suggestion is bought on the way to it, not as a goal.
  // Only upgrades that can be suggested by this stage count, so a later or rare one hides nothing.
  const parts = new Set<string>();
  const out: NextItem[] = [];
  const add = (item: string, name: string, cost: number, counter: boolean) => {
    if (cost < MIN_COST || owned.has(item) || item.startsWith("recipe") || out.some((o) => o.item === item)) return;
    out.push({ item, name, cost, missing: Math.max(0, (remaining[item] ?? cost) - gold), counter });
  };
  for (const stage of stages) {
    const swaps: Swap[] = build.swaps.filter((s) => s.stage === stage.stage);
    for (const swap of swaps) add(swap.take.item, swap.take.name, swap.take.cost, true);
    const replaced = new Set(swaps.map((s) => s.instead?.item));
    for (const i of stage.items) {
      if ((i.share >= MIN_SHARE || i.counters) && !replaced.has(i.item)) i.parts.forEach((p) => parts.add(p));
    }
    const wanted = (i: BuildItem) => (i.share >= MIN_SHARE || i.counters) && !parts.has(i.item) && !replaced.has(i.item);
    for (const i of stage.items.filter(wanted)) add(i.item, i.name, i.cost, i.counters);
  }
  return out.slice(0, count);
}

/**
 * The ability to put the next point into: the one the matches had furthest ahead of the
 * player's after one more point than the player has spent.
 */
export function nextSkill(orders: string[][], levels: Partial<Record<string, number>>): string | null {
  const skills = new Set(orders.flat().filter((a) => !a.startsWith("special_bonus")));
  const spent = [...skills].reduce((sum, a) => sum + (levels[a] ?? 0), 0);
  const expected = new Map<string, number>();
  for (const order of orders) {
    for (const a of order.filter((x) => skills.has(x)).slice(0, spent + 1)) {
      expected.set(a, (expected.get(a) ?? 0) + 1 / orders.length);
    }
  }
  let best: string | null = null;
  let lead = 0;
  for (const [ability, level] of expected) {
    const behind = level - (levels[ability] ?? 0);
    if (behind > lead) [best, lead] = [ability, behind];
  }
  return best;
}

/** The talent choice the hero is at: the last one reached, or the first one. */
export function talentAt(talents: HeroGuide["talents"], level: number): HeroGuide["talents"][number] | null {
  return talents.filter((t) => t.level <= level).at(-1) ?? talents[0] ?? null;
}

/** Cheap starting items that are fine to sell once the six slots are full. */
const SELLABLE = ["tango", "clarity", "faerie_fire", "enchanted_mango", "branches", "slippers", "mantle", "gauntlets", "circlet", "quelling_blade"];

export function sellHint(main: string[], owned: ReadonlySet<string>, wanted: string | undefined): string | null {
  if (main.length < 6 || !wanted || owned.has(wanted)) return null;
  return SELLABLE.find((item) => main.includes(item)) ?? null;
}
