import type { CounterItem, Death } from "./types";

export type Cause = "burst" | "stunned" | "silenced" | "hexed" | "slow";

/** Hero tags of the enemy draft that stand behind each cause. */
const TAGS: Record<Cause, string[]> = {
  burst: ["burst"],
  stunned: ["stun", "initiation"],
  silenced: ["silence"],
  hexed: ["stun"],
  slow: ["attack_carry", "percent_damage"],
};

export function causes(death: Death): Cause[] {
  const out: Cause[] = [];
  if (death.burst) out.push("burst");
  if (death.stunned) out.push("stunned");
  if (death.silenced) out.push("silenced");
  if (death.hexed) out.push("hexed");
  // Nothing sudden: a long fight or a chase.
  if (!out.length && death.fellIn !== null) out.push("slow");
  return out;
}

/** Counter items of the enemy draft that answer what happened, without the ones owned. */
export function remedies(
  death: Death,
  counters: CounterItem[],
  owned: ReadonlySet<string>,
  count = 2,
): CounterItem[] {
  const tags = new Set(causes(death).flatMap((c) => TAGS[c]));
  return counters
    .filter((c) => !owned.has(c.item) && c.against.some((a) => a.tags.some((t) => tags.has(t))))
    .slice(0, count);
}
