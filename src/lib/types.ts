export type Attr = "str" | "agi" | "int" | "all";

export const BRACKETS = [
  "all",
  "herald",
  "guardian",
  "crusader",
  "archon",
  "legend",
  "ancient",
  "divine",
  "immortal",
  "high",
] as const;
export type Bracket = (typeof BRACKETS)[number];

export interface HeroRow {
  id: number;
  slug: string;
  name: string;
  primaryAttr: Attr;
  roles: string[];
  picks: number;
  winRate: number | null;
  pickRate: number | null;
}

export interface Patch {
  version: string;
  released_at: number;
}

export type ErrorKind = "network" | "rate_limit" | "bad_data" | "storage" | "unknown";

export interface Loaded<T> {
  data: T;
  source: "network" | "cache" | "stale";
  fetchedAt: number;
  warning: ErrorKind | null;
}

export type Position = 1 | 2 | 3 | 4 | 5;
export const POSITIONS: Position[] = [1, 2, 3, 4, 5];
export type Mode = "pool" | "best";
export type Side = "allies" | "enemies" | "bans";

export type Reason =
  | { kind: "counter" | "countered" | "synergy"; hero: string; tag: string; answer: string }
  | { kind: "need"; tag: string }
  | { kind: "stat"; hero: string; value: number; games: number }
  | { kind: "pair"; hero: string; note: string }
  | { kind: "open"; hero: string }
  | { kind: "together"; hero: string; value: number; games: number };

export interface Breakdown {
  matchup: number;
  synergy: number;
  meta: number;
  comfort: number;
  role: number;
  need: number;
  threat: number;
}

export interface Pick {
  id: number;
  score: number;
  parts: Breakdown;
  inPool: boolean;
  inMeta: boolean;
  winRate: number | null;
  reasons: Reason[];
  threats: { id: number; danger: number }[];
}

export interface TeamReport {
  has: [string, number][];
  missing: string[];
  physical: number;
  magical: number;
  late: number;
  tempo: number;
}

export interface Recommendation {
  advice: {
    phase: "blind" | "reactive";
    picks: Pick[];
    supports: { poolMeta: Pick[]; meta: Pick[]; situational: Pick[] } | null;
    allies: TeamReport;
    enemies: TeamReport;
  };
  withoutStats: number[];
  warning: ErrorKind | null;
  rulesError: string | null;
}

export interface Profile {
  pools: Partial<Record<Position, number[]>>;
}

export interface RulesInfo {
  path: string;
  error: string | null;
  positions: Record<string, Position[]>;
}

export interface DraftInput {
  position: Position;
  bracket: Bracket;
  mode: Mode;
  allies: number[];
  enemies: number[];
  bans: number[];
}

export interface CounterItem {
  item: string;
  name: string;
  cost: number;
  stage: "early" | "mid" | "late";
  role: string;
  why: Partial<Record<string, string>>;
  score: number;
  against: { hero: string; tags: string[] }[];
}

export interface BuildItem {
  item: string;
  name: string;
  cost: number;
  share: number;
  /** What it is assembled from. */
  parts: string[];
  counters: boolean;
}

export interface Build {
  stages: { stage: "start" | "early" | "mid" | "late"; items: BuildItem[] }[];
  counters: CounterItem[];
  threats: { id: number; danger: number; picked: boolean }[];
  swaps: Swap[];
  saves: { enemy: number; picked: boolean; items: Advised[] }[];
}

export interface Advised {
  item: string;
  name: string;
  cost: number;
  why: Partial<Record<string, string>>;
}

export interface Swap {
  stage: "start" | "early" | "mid" | "late";
  take: Advised;
  instead: { item: string; name: string } | null;
  against: number[];
}

export interface TierRow {
  id: number;
  tier: "S" | "A" | "B" | "C" | "D";
  winRate: number;
  pickRate: number;
  winTrend: number | null;
  pickTrend: number | null;
  sincePatch: number | null;
}

export interface PatchEntry {
  title: string;
  notes: { text: string; indent: number }[];
}

export interface PatchNotes {
  general: PatchEntry[];
  items: PatchEntry[];
  heroes: PatchEntry[];
}

export interface Ban {
  id: number;
  score: number;
  position: Position;
}

export interface ScanResult {
  radiant: { id: number; score: number }[];
  dire: { id: number; score: number }[];
  bans: { id: number; score: number }[];
}

export interface GsiStatus {
  listenerError?: string | null;
  connected: boolean;
  matchId: string;
  drafting: boolean;
  radiant: boolean | null;
  hero: number | null;
  draft: { radiant: number[]; dire: number[]; bans: number[] };
}

export interface GameView {
  clock: number;
  paused: boolean;
  hero: number | null;
  alive: boolean;
  respawn: number;
  gold: number;
  items: string[];
  lastHits: number;
  denies: number;
  gpm: number;
  level: number;
  main: string[];
  charges: Partial<Record<string, number>>;
  abilities: Partial<Record<string, number>>;
  buybackCost: number;
  buybackCooldown: number;
  wardCooldown: number;
  enemyInvis: boolean;
  xpm: number;
  kills: number;
  deaths: number;
  assists: number;
  deathLog: Death[];
  timers: { key: string; seconds: number }[];
}

export interface HeroGuide {
  orders: string[][];
  names: Partial<Record<string, string>>;
  talents: { level: number; name: string; share: number }[];
  lastHits: number[];
  timings: Partial<Record<string, number>>;
}

export interface ItemProgress {
  owned: string[];
  remaining: Partial<Record<string, number>>;
  worth: number;
}

export interface Death {
  clock: number;
  /** Seconds from last being healthy to dying. */
  fellIn: number | null;
  burst: boolean;
  stunned: boolean;
  silenced: boolean;
  hexed: boolean;
}

export interface Mark {
  median: number;
  goal: number;
}
