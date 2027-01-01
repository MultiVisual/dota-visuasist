import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type {
  ScanResult,
  GsiStatus,
  Ban,
  Build,
  CounterItem,
  PatchNotes,
  TierRow,
  Bracket,
  DraftInput,
  ErrorKind,
  HeroRow,
  Loaded,
  Patch,
  Position,
  Profile,
  Recommendation,
  RulesInfo, GameView, HeroGuide, Mark, ItemProgress,
} from "./types";

export const getHeroes = (bracket: Bracket, force: boolean) =>
  invoke<Loaded<HeroRow[]>>("get_heroes", { bracket, force });

export const getPatch = (force: boolean) => invoke<Loaded<Patch>>("get_patch", { force });

export const setWindowMode = (compact: boolean, alwaysOnTop: boolean) =>
  invoke<void>("set_window_mode", { compact, alwaysOnTop });

export const heroImage = (slug: string) => convertFileSrc(slug, "heroimg");

export function errorKind(error: unknown): ErrorKind {
  if (typeof error === "object" && error !== null && "kind" in error) {
    return (error as { kind: ErrorKind }).kind;
  }
  return "unknown";
}

export const recommend = (draft: DraftInput) => invoke<Recommendation>("recommend", { draft });

export const getProfile = () => invoke<Profile>("get_profile");

export const setPool = (position: Position, heroes: number[]) =>
  invoke<Profile>("set_pool", { position, heroes });

export const getRulesInfo = () => invoke<RulesInfo>("get_rules_info");

export const suggestBans = (draft: DraftInput) => invoke<Ban[]>("suggest_bans", { draft });

export const counterItems = (enemyIds: number[], position: Position | null, hero: number | null) =>
  invoke<CounterItem[]>("counter_items", { enemyIds, position, hero });

export const heroBuild = (hero: number, position: Position, enemyIds: number[], bans: number[]) =>
  invoke<Build>("hero_build", { hero, position, enemyIds, bans });

export const getTierList = (position: Position, bracket: Bracket) =>
  invoke<TierRow[]>("get_tier_list", { position, bracket });

export const getPatchVersions = () => invoke<string[]>("get_patch_versions");

export const getPatchNotes = (version: string, language: string) =>
  invoke<PatchNotes>("get_patch_notes", { version, language });

export const importPool = (accountId: number) =>
  invoke<{ profile: Profile; added: number }>("import_pool", { accountId });

export const itemImage = (item: string) => convertFileSrc(`item.${item}`, "heroimg");

export const scanScreen = (captains: boolean) => invoke<ScanResult>("scan_screen", { captains });

export const gsiStatus = () => invoke<GsiStatus>("gsi_status");

export const installGsi = () => invoke<string>("install_gsi");

export const saveCapture = () => invoke<{ path: string }>("save_capture");

export const setOverlay = (on: boolean) => invoke<void>("set_overlay", { on });

export const setOverlayOptions = (auto: boolean, alwaysOnTop: boolean) =>
  invoke<void>("set_overlay_options", { auto, alwaysOnTop });

export const setReminders = (
  config: { enabled: boolean; stopAfter: number; role: number; muted: string[]; walk: number; cheer: boolean },
  enemyIds: number[],
) => invoke<void>("set_reminders", { config, enemyIds });

export const reminderKeys = () => invoke<string[]>("reminder_keys");

export const testReminder = () => invoke<void>("test_reminder");

export const gameView = () => invoke<GameView | null>("game_view");

export const itemProgress = (targets: string[], items: string[]) =>
  invoke<ItemProgress>("item_progress", { targets, items });

export const heroGuide = (hero: number) => invoke<HeroGuide>("hero_guide", { hero });

export const heroBenchmarks = (hero: number, bracket: Bracket, support: boolean) =>
  invoke<Partial<Record<string, Mark>>>("hero_benchmarks", { hero, bracket, support });

export const configCurrent = () => invoke<string | null>("config_current");
export const configKeep = (text: string) => invoke<void>("config_keep", { text });
export const configList = () => invoke<string[]>("config_list");
export const configSave = (name: string, text: string) => invoke<void>("config_save", { name, text });
export const configRead = (name: string) => invoke<string>("config_read", { name });
export const configRename = (from: string, to: string) => invoke<void>("config_rename", { from, to });
export const configDelete = (name: string) => invoke<void>("config_delete", { name });
export const configFolder = () => invoke<void>("config_folder");

export const gsiInstalled = () => invoke<boolean>("gsi_installed");
export const openProgram = () => invoke<boolean>("open_program");
export const openLink = (link: "discord" | "github") => invoke<void>("open_link", { link });
export const greet = () => invoke<void>("greet");
