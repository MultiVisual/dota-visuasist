const STEAM64_BASE = 76561197960265728n;

/** Accepts a Dota account id, a SteamID64 or an OpenDota/Dotabuff player URL. */
export function accountId(input: string): number | null {
  const text = input.trim();
  const digits = text.match(/\/(?:players|profiles)\/(\d+)/)?.[1] ?? (/^\d+$/.test(text) ? text : null);
  if (!digits) return null;
  let id = BigInt(digits);
  if (id >= STEAM64_BASE) id -= STEAM64_BASE;
  return id > 0n && id <= 0xffffffffn ? Number(id) : null;
}
