/** Captain's Mode order as of patch 7.40: F = team with first pick, S = the other. */
const PHASES: [action: "ban" | "pick", order: string][] = [
  ["ban", "FFSSFSS"],
  ["pick", "FS"],
  ["ban", "FFS"],
  ["pick", "SFFSSF"],
  ["ban", "FSFS"],
  ["pick", "FS"],
];

export interface Step {
  action: "ban" | "pick";
  first: boolean;
}

export const STEPS: Step[] = PHASES.flatMap(([action, order]) =>
  [...order].map((team) => ({ action, first: team === "F" })),
);

export interface CmLists {
  allies: number[];
  enemies: number[];
  bans: number[];
}

/** Splits the chosen heroes, in draft order, into the three lists. */
export function lists(history: readonly number[], weFirst: boolean): CmLists {
  const out: CmLists = { allies: [], enemies: [], bans: [] };
  history.slice(0, STEPS.length).forEach((id, i) => {
    const step = STEPS[i]!;
    if (step.action === "ban") out.bans.push(id);
    else (step.first === weFirst ? out.allies : out.enemies).push(id);
  });
  return out;
}
