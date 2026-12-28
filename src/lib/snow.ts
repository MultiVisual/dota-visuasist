/** The MultiVisual snow caps as SVG paths. */

/** Uneven height along an edge, 0 to 1. */
export const bump = (t: number) => 0.5 + 0.27 * Math.sin(t * 1.7 + 1) + 0.23 * Math.sin(t * 4.1);

/** How far the rounded corner of a panel is below its straight edge at `x`. */
export function arc(x: number, width: number, radius: number): number {
  const d = Math.min(x, width - x);
  return d >= radius ? 0 : radius - Math.sqrt(Math.max(0, radius * radius - (radius - d) * (radius - d)));
}

const clamp = (v: number) => Math.min(1, Math.max(0, v));
const STEP = 2;

function path(from: number, to: number, edges: (x: number) => [number, number]): string {
  const top: string[] = [];
  const low: string[] = [];
  for (let x = from; ; x = Math.min(to, x + STEP)) {
    const [t, b] = edges(x);
    top.push(`${x.toFixed(1)},${t.toFixed(2)}`);
    low.push(`${x.toFixed(1)},${b.toFixed(2)}`);
    if (x >= to) break;
  }
  return `M${top.join("L")}L${low.reverse().join("L")}Z`;
}

/** The fluffy cap on the top edge, y = 0 being that edge. `size` is 1 for a whole window. */
export function topCap(width: number, radius: number, size = 1): string {
  const from = radius * 0.35;
  const span = width - from * 2;
  if (span <= 0) return "";
  return path(from, width - from, (x) => {
    const q = clamp((x - from) / span);
    const end = Math.sqrt(Math.min(1, Math.min(q, 1 - q) * 7));
    const edge = arc(x, width, radius);
    const h = 13 * size * end * (0.45 + 0.75 * bump(x / 26));
    return [edge - h, edge + h * (0.25 + 0.55 * bump(x / 11 + 3))];
  });
}

/** Snow lying along the bottom edge, y = 0 being that edge. */
export function bottomDrift(width: number, radius: number, size = 1): string {
  const from = radius * 0.3;
  const span = width - radius * 0.6;
  if (span <= 0) return "";
  return path(from, width - from, (x) => {
    const q = ((x - from) / span) * 70;
    const low = -arc(x, width, radius) - 1;
    const h = (5 + 11 * bump(x / 70)) * size * Math.sqrt(clamp(Math.min(q, 70 - q) / 8));
    return [low - h, low];
  });
}
