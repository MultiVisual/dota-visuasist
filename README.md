# Dota VisuAsist
![Logo](src-tauri/icons/icon.ico)

A companion for Dota 2. It helps with the pick, then stays on top of the game with the next item, map timers and a
few numbers about how you are doing. It only reads what the game offers to outside tools (Game State Integration)
and takes screenshots of the draft. It does not read game memory, inject anything or press buttons for you. The one
thing it adds to the game folder is the small Game State Integration config, and only when you press
**Connect Dota 2**.

I built it because by the time I had typed all ten picks into a counter site, the picking phase was over.

![Overlay during a match](docs/overlay.png)

## What it does

**During the draft**

- Hero suggestions for your position and rank in All Pick and Captain's Mode, from your pool or from the whole roster
- Counters, synergies, who can still counter you if they are not banned, and what your team is missing
- Picks read from the screen, so you do not have to enter them by hand

**During the match** (overlay widgets)

- What to buy next, how much gold is missing and roughly when you will have it
- Counter items against the enemy line-up, saves for supports
- Which skill to level and the popular talent
- Wards, sentries, dust and smoke for supports, buyback and TP reminders
- Timers for stacks, pulls, runes, shrines, lotus, Tormentor, siege waves and neutral tiers
- Your gold, XP, last hits, fights and deaths next to the typical and good values for your rank
- A short review after you die: how fast it happened, what disabled you, what would have helped

**Also**

- Tier lists, patch notes, a build window for any hero
- Named configs: save a setup, switch with one click, pass the file to a friend
- A winter look: snow, a garland, Santa hats on the portraits, fireworks when you get a kill. The winter switch turns
  these off; widgets keep their snow while their style is Winter, so pick another style to lose that too
- Interface in Russian, Ukrainian and English

![Main window](docs/main.png)

## Getting started

1. Download `DotaVisuAsist.exe` from [Releases](../../releases) and run it. It is a single file; Windows 11 and an
   up-to-date Windows 10 already have the WebView2 runtime it needs.
2. The app starts in Russian. For English open the last tab (**Настройки**) and change the language under
   **Язык интерфейса**. Then press **Connect Dota 2**.
3. In Steam, add `-gamestateintegration` to the Dota 2 launch options and restart the game.
4. Set Dota to **borderless window**. In exclusive fullscreen nothing can be drawn over it.

The exe is not code signed, so SmartScreen may warn on first start. If you would rather not run my binary, build it
yourself, see below.

## The overlay

| Keys | Action |
|---|---|
| `Ctrl+F9` | show or hide the overlay |
| `Ctrl+F10` | arrange mode: drag the widgets, resize or hide them, choose a style |
| `Ctrl+F8` | switch between automatic, draft and match panels |

Plain `F9` is left alone because Dota uses it for pause.

With **Auto in match** on, the overlay appears when a match starts and goes away when it ends. Outside arrange mode
it lets every click through to the game. There are five widget styles: Winter, Sunset, Glass, Cyber and Gold.

![Draft widget](docs/draft.png)

## Reminders

Off by default, turn them on in **Settings**. They pop up at the top of the screen for a few seconds, never take
focus, and each one can be muted. You can also set a minute after which the app stays quiet. Stack and pull
warnings come early enough for a support to walk over from the lane, and you can change that margin.

Timings live in [`src-tauri/data/timings.json`](src-tauri/data/timings.json).

## What it cannot do

Worth knowing before you rely on it:

- The game does not tell a player whose damage killed them, so the death review is about speed and disables only.
- The enemy draft is not in the data the game gives a player. It comes from screen reading (main monitor, 16:9
  works best) or from you.
- The numbers in the stats widget are compared with whole-match results on that hero, not with the same minute.
- Matchup data is a snapshot built into the exe. Item builds and benchmarks come from
  [OpenDota](https://www.opendota.com/) and lean towards parsed and professional games.
- Timings and item rules were written for patch 7.42a and need updating when the map changes.
- Version 1.0 has been tested against simulated game data, not yet over a real stretch of matches. Please open an
  issue when something is off.

## Building from source

You need Rust (stable), Node.js 22.12 or newer, and on Windows the Visual Studio C++ Build Tools.

```powershell
npm install
npm run tauri dev
```

A release exe:

```powershell
npm run tauri build -- --no-bundle
```

Tests and checks:

```powershell
npm test
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
```

Linux is meant to work but has not been built yet. It needs `libwebkit2gtk-4.1-dev build-essential libssl-dev
libayatana-appindicator3-dev librsvg2-dev libpipewire-0.3-dev libxcb1-dev libxrandr-dev libdbus-1-dev libclang-dev`.

How the code is laid out is described in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Where your files are

Everything lives in `%AppData%\MultiVisuals\DotaVisuAsist`:

| File | What it is |
|---|---|
| `settings.json` | current settings, including where the widgets sit |
| `configs\*.json` | named copies you save, load, rename and delete under **Settings** |
| `rules.json` | your own tags, counters and pairs |
| `profile.json` | hero pools |

## Your own rules

`rules.json` adds to the built-in tags, counters and pairs:

```json
{
  "heroes": { "axe": { "add_tags": ["save"], "remove_tags": [], "positions": { "3": 0.9, "4": 0.1 } } },
  "counters": [{ "enemy": "illusions", "pick": "aoe", "weight": 3 }],
  "synergies": [{ "ally": "late", "pick": "save", "weight": 2 }],
  "pairs": [{ "hero": "axe", "vs": "phantom_lancer", "weight": 2, "note": "Counter Helix on illusions" }],
  "items": []
}
```

## Troubleshooting

**Game not connected.** Check the launch option and restart Dota. After updating from an older build press
**Connect Dota 2** again, the config file gained new fields.

**The overlay does not show over the game.** Switch Dota to borderless window.

**Picks are not recognised.** Run the file with a screenshot to see what it reads; the result is written next to the
picture as a `.txt`.

```powershell
.\DotaVisuAsist.exe --test-image .\screenshot.png
```

---

Not affiliated with or endorsed by Valve. Dota 2 and its hero and item art belong to Valve Corporation.
