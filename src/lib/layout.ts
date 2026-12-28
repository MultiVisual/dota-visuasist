/** Where the overlay widgets sit: fractions of the screen, a scale, and whether they show. */
export const WIDGETS = ["draft", "next", "skill", "kit", "timers", "stats", "death"] as const;
export type WidgetId = (typeof WIDGETS)[number];
export interface Place {
  x: number;
  y: number;
  s: number;
  on: boolean;
}
export type Layout = Record<WidgetId, Place>;

export const MIN_SCALE = 0.6;
export const MAX_SCALE = 1.8;

const at = (x: number, y: number): Place => ({ x, y, s: 1, on: true });
// The right column hugs the edge: a widget is never drawn past it.
export const defaultLayout = (): Layout => ({
  draft: at(0.95, 0.08),
  next: at(0.95, 0.06),
  skill: at(0.95, 0.4),
  kit: at(0.95, 0.5),
  timers: at(0.95, 0.64),
  stats: at(0.005, 0.12),
  death: at(0.39, 0.14),
});

const clamp = (v: unknown, low: number, high: number, or: number) =>
  typeof v === "number" && Number.isFinite(v) ? Math.min(high, Math.max(low, v)) : or;

/** A saved layout with anything missing or out of range replaced; no widget can be lost off screen. */
export function readLayout(saved: unknown): Layout {
  const out = defaultLayout();
  const from = (saved && typeof saved === "object" ? saved : {}) as Partial<Record<string, Partial<Place>>>;
  for (const id of WIDGETS) {
    const p = from[id];
    if (!p) continue;
    out[id] = {
      x: clamp(p.x, 0, 0.95, out[id].x),
      y: clamp(p.y, 0, 0.95, out[id].y),
      s: clamp(p.s, MIN_SCALE, MAX_SCALE, 1),
      on: p.on !== false,
    };
  }
  return out;
}
