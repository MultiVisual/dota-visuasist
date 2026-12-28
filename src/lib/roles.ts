import type { Position } from "./types";

type Item = [key: string, name: string];

/** Utility every position should think of, apart from what the enemy calls for. */
export const ROLE_ITEMS: Record<Position, { lane: Item[]; fight: Item[] }> = {
  1: {
    lane: [["tango", "Tango"], ["quelling_blade", "Quelling Blade"], ["magic_wand", "Magic Wand"], ["power_treads", "Power Treads"]],
    fight: [["tpscroll", "Town Portal Scroll"], ["black_king_bar", "Black King Bar"], ["manta", "Manta Style"], ["sphere", "Linken's Sphere"]],
  },
  2: {
    lane: [["bottle", "Bottle"], ["magic_wand", "Magic Wand"], ["tpscroll", "Town Portal Scroll"]],
    fight: [["blink", "Blink Dagger"], ["black_king_bar", "Black King Bar"], ["cyclone", "Eul's Scepter"]],
  },
  3: {
    lane: [["magic_wand", "Magic Wand"], ["tpscroll", "Town Portal Scroll"]],
    fight: [["blink", "Blink Dagger"], ["pipe", "Pipe of Insight"], ["crimson_guard", "Crimson Guard"], ["blade_mail", "Blade Mail"], ["lotus_orb", "Lotus Orb"]],
  },
  4: {
    lane: [["tango", "Tango"], ["blood_grenade", "Blood Grenade"], ["ward_sentry", "Sentry Ward"], ["smoke_of_deceit", "Smoke of Deceit"], ["tpscroll", "Town Portal Scroll"]],
    fight: [["blink", "Blink Dagger"], ["force_staff", "Force Staff"], ["dust", "Dust of Appearance"], ["spirit_vessel", "Spirit Vessel"], ["solar_crest", "Solar Crest"]],
  },
  5: {
    lane: [["tango", "Tango"], ["ward_observer", "Observer Ward"], ["ward_sentry", "Sentry Ward"], ["smoke_of_deceit", "Smoke of Deceit"], ["tpscroll", "Town Portal Scroll"]],
    fight: [["glimmer_cape", "Glimmer Cape"], ["force_staff", "Force Staff"], ["dust", "Dust of Appearance"], ["ghost", "Ghost Scepter"], ["lotus_orb", "Lotus Orb"]],
  },
};
