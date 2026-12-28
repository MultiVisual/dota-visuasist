/** State shared between tabs; it survives switching between them. */
import { getProfile, getRulesInfo, setPool } from "./api";
import { lists, STEPS } from "./cm";
import { addHero, emptyTeams, isTaken, removeHero, type Teams } from "./draft";
import { settings } from "./settings.svelte";
import type { ErrorKind, GsiStatus, HeroRow, Position, Profile, RulesInfo, Side } from "./types";

export const draft = $state({
  teams: emptyTeams() as Teams,
  target: "enemies" as Side | "me",
  mode: "best" as "best" | "pool",
  /** The hero the user plays, for item advice. */
  me: null as number | null,
});

export const cm = $state({
  active: false,
  weFirst: true,
  history: [] as number[],
});

/** Hero whose build is open. */
export const build = $state({ hero: null as number | null });

export const catalog = $state({
  heroes: [] as HeroRow[],
  profile: { pools: {} } as Profile,
  rules: null as RulesInfo | null,
});

export const heroById = (id: number) => catalog.heroes.find((h) => h.id === id);
export const pool = (position: Position = settings.position) => catalog.profile.pools[position] ?? [];

export async function loadUserData(): Promise<void> {
  [catalog.profile, catalog.rules] = await Promise.all([getProfile(), getRulesInfo()]);
}

export async function togglePool(position: Position, id: number): Promise<void> {
  const current = pool(position);
  const next = current.includes(id) ? current.filter((x) => x !== id) : [...current, id];
  catalog.profile = await setPool(position, next);
}

/** Reading picks from the screen. */
export const scan = $state({
  on: false,
  side: "radiant" as "radiant" | "dire",
  /** Heroes the user removed; the next scan must not bring them back. */
  ignored: [] as number[],
  /** Result of the last scan: heroes seen, or why it failed. */
  found: null as number | null,
  error: null as ErrorKind | null,
  gsi: null as GsiStatus | null,
});

/** Records one manual Captain's Mode step. Other entries in the lists stay. */
export function cmPick(id: number): void {
  const step = STEPS[cm.history.length];
  if (!step || isTaken(draft.teams, id)) return;
  const side = step.action === "ban" ? "bans" : step.first === cm.weFirst ? "allies" : "enemies";
  cm.history = [...cm.history, id];
  draft.teams = addHero(draft.teams, side, id);
}

export function cmUndo(): void {
  const id = cm.history.at(-1);
  if (id === undefined) return;
  cm.history = cm.history.slice(0, -1);
  draft.teams = removeHero(removeHero(removeHero(draft.teams, "bans", id), "allies", id), "enemies", id);
}

export function cmSetFirst(weFirst: boolean): void {
  cm.weFirst = weFirst;
  if (cm.history.length) draft.teams = lists(cm.history, weFirst);
}

/** Clears everything that belongs to one match. */
export function resetDraft(): void {
  cm.history = [];
  scan.ignored = [];
  draft.me = null;
  if (draft.target === "me") draft.target = "enemies";
  draft.teams = emptyTeams();
}

/** The user's own hero is never counted as a teammate. */
export function setMe(id: number | null): void {
  draft.me = id;
  if (id !== null) draft.teams = removeHero(draft.teams, "allies", id);
}

export const overlay = $state({
  on: false,
  clickable: false,
  /** Which panel the overlay shows; "auto" follows the game. */
  panel: "auto" as "auto" | "draft" | "game",
});

export function nextPanel(): void {
  const order = ["auto", "draft", "game"] as const;
  overlay.panel = order[(order.indexOf(overlay.panel) + 1) % order.length];
}
