import { configCurrent, configKeep } from "./api";
import { defaultLayout, readLayout, type Layout } from "./layout";
import { BRACKETS, POSITIONS, type Bracket, type Position } from "./types";

export const LANGS = ["ru", "uk", "en"] as const;
export type Lang = (typeof LANGS)[number];

interface Settings {
  lang: Lang;
  bracket: Bracket;
  position: Position;
  compact: boolean;
  alwaysOnTop: boolean;
  autoMatch: boolean;
  reminders: boolean;
  /** Minute after which nothing is shown; 0 for never. */
  stopAfter: number;
  muted: string[];
  /** Extra seconds of warning to walk to a stack or a pull. */
  walk: number;
  /** Snow and garland. */
  winter: boolean;
  layout: Layout;
  /** Look of the overlay widgets. */
  skin: Skin;
}

/** Choices for the minute reminders stop at; 0 is the whole game. */
export const STOP_AFTER = [0, 10, 15, 20, 30, 45];
export const WALK = [0, 10, 15, 20, 30];
/** Panel styles of the MultiVisual HUD, plus the sunset glass of the menu. */
export const SKINS = ["winter", "sunset", "glass", "cyber", "gold"] as const;
export type Skin = (typeof SKINS)[number];
const KEY = "settings";
const defaults: Settings = { lang: "ru", bracket: "all", position: 5, compact: false, alwaysOnTop: false, autoMatch: true, reminders: false, stopAfter: 0, muted: [], walk: 20, winter: true, layout: defaultLayout(), skin: "winter" };

/** Settings from their saved text, with anything missing or unknown replaced by the default. */
function parse(text: string): Settings {
  try {
    const saved: Partial<Settings> = JSON.parse(text) ?? {};
    return {
      lang: LANGS.includes(saved.lang as Lang) ? (saved.lang as Lang) : defaults.lang,
      bracket: BRACKETS.includes(saved.bracket as Bracket) ? (saved.bracket as Bracket) : defaults.bracket,
      position: POSITIONS.includes(saved.position as Position) ? (saved.position as Position) : defaults.position,
      compact: saved.compact === true,
      alwaysOnTop: saved.alwaysOnTop === true,
      autoMatch: saved.autoMatch !== false,
      reminders: saved.reminders === true,
      stopAfter: STOP_AFTER.includes(saved.stopAfter as number) ? (saved.stopAfter as number) : 0,
      walk: WALK.includes(saved.walk as number) ? (saved.walk as number) : 20,
      winter: saved.winter !== false,
      layout: readLayout(saved.layout),
      skin: SKINS.includes(saved.skin as Skin) ? (saved.skin as Skin) : "winter",
      muted: Array.isArray(saved.muted) ? saved.muted.filter((k) => typeof k === "string") : [],
    };
  } catch {
    return { ...defaults };
  }
}

function read(): Settings {
  try {
    return parse(localStorage.getItem(KEY) ?? "{}");
  } catch {
    return { ...defaults };
  }
}

export const settings = $state<Settings>(read());

export function applySettings(text: string): void {
  Object.assign(settings, parse(text));
}

/** The file in the program's folder wins over the window's own storage; the first run writes it. */
export async function loadSettingsFile(): Promise<void> {
  const text = await configCurrent();
  if (text !== null) applySettings(text);
  saveSettings();
}

export function saveSettings(): void {
  const text = JSON.stringify(settings);
  configKeep(text).catch((e) => console.error(e));
  try {
    localStorage.setItem(KEY, text);
  } catch {
    // Storage can be unavailable; settings then last for this session only.
  }
}
