/** Icicles and frost of the "winter" HUD panel, as SVG paths. */

export function icicles(width: number, radius: number): string {
  const span = width - radius * 2;
  if (span <= 0) return "";
  const n = Math.max(3, Math.floor(span / 13));
  let d = "";
  for (let i = 0; i <= n; i++) {
    const x = radius + (span * i) / n;
    const length = 4 + 11 * Math.abs(Math.sin(i * 2.7 + 1));
    const half = 1.6 + 1.4 * Math.abs(Math.sin(i * 1.3));
    d += `M${(x - half).toFixed(1)},-1L${(x + half).toFixed(1)},-1L${x.toFixed(1)},${length.toFixed(1)}Z`;
  }
  return d;
}

/** Frost growing from a bottom corner; `way` is 1 for the left one and -1 for the right. */
export function frost(way: 1 | -1): string {
  const line = (x1: number, y1: number, x2: number, y2: number) =>
    `M${x1.toFixed(1)},${y1.toFixed(1)}L${x2.toFixed(1)},${y2.toFixed(1)}`;
  let d = "";
  for (let i = 0; i < 5; i++) {
    const a = (-Math.PI / 2) * (0.08 + i * 0.21);
    const length = 14 + 9 * (i % 2);
    const [dx, dy] = [Math.cos(a) * way, Math.sin(a)];
    d += line(0, 0, dx * length, dy * length);
    for (let j = 1; j < 3; j++) {
      const [x, y, s] = [(dx * length * j) / 3, (dy * length * j) / 3, 4 * 0.7];
      d += line(x, y, x + (dx - dy) * s, y + (dy + dx) * s) + line(x, y, x + (dx + dy) * s, y + (dy - dx) * s);
    }
  }
  return d;
}
