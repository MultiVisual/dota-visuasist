<div align="center">

<img src="src-tauri/icons/128x128@2x.png" alt="Dota VisuAsist Logo" width="128" />

# Dota VisuAsist

**A zero-injection Dota 2 companion with smart draft suggestions, screen pick recognition, a movable click-through overlay, map timers, and a winter aesthetic.**

[![English](https://img.shields.io/badge/lang-English-FF387C?style=flat-square)](README.md)
[![Українська](https://img.shields.io/badge/lang-%D0%A3%D0%BA%D1%80%D0%B0%D1%97%D0%BD%D1%81%D1%8C%D0%BA%D0%B0-1E1F26?style=flat-square)](README.uk.md)
[![Русский](https://img.shields.io/badge/lang-%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-1E1F26?style=flat-square)](README.ru.md)

<p>
  <a href="https://github.com/MultiVisual/dota-visuasist/releases/latest"><img src="https://img.shields.io/github/v/release/MultiVisual/dota-visuasist?style=for-the-badge&color=FF387C&label=RELEASE" alt="Latest Release" /></a>
  <img src="https://img.shields.io/badge/Status-Alpha_(Known_Bugs)-F59E0B?style=for-the-badge" alt="Alpha Status" />
  <a href="https://github.com/MultiVisual/dota-visuasist/releases"><img src="https://img.shields.io/github/downloads/MultiVisual/dota-visuasist/total?style=for-the-badge&color=FFB03A&label=DOWNLOADS" alt="Downloads" /></a>
  <img src="https://img.shields.io/badge/License-All_Rights_Reserved-1E1F26?style=for-the-badge" alt="License" />
  <img src="https://img.shields.io/badge/Platform-Windows_%7C_Linux_(source)-0078D6?style=for-the-badge&logo=windows&logoColor=white" alt="Platform" />
  <img src="https://img.shields.io/badge/Stack-Rust_%7C_Tauri_2_%7C_Svelte_5-DEA584?style=for-the-badge&logo=rust&logoColor=111216" alt="Tech Stack" />
  <a href="https://discord.gg/PhByFpv6pc"><img src="https://img.shields.io/badge/Discord-Join_Community-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord" /></a>
</p>

**[Download](#download)** • **[Showcase](#showcase)** • **[Features](#features)** • **[Quick Start](#quick-start)** • **[Build](#build)** • **[Architecture](#architecture)** • **[Community](#community)**

</div>

---

<a id="download"></a>
## ⬇️ Download

<div align="center">

<a href="https://github.com/MultiVisual/dota-visuasist/releases/latest">
  <img src="https://img.shields.io/badge/Download_Latest_Release-DotaVisuAsist.exe_(v1.0.1)-FF387C?style=for-the-badge&logo=github&logoColor=white" alt="Download Latest Release" />
</a>

</div>

<br />

| Artifact | Platform | Size | Requirements |
| :--- | :--- | :--- | :--- |
| **`DotaVisuAsist.exe`** + `SHA256SUMS.txt` | Windows 10 / 11 (x64) | ~19.1 MB | WebView2 runtime (built into Windows 11 & updated Windows 10) |
| Build from source | Linux | — | See Linux dependencies in [Build from Source](#build) |

> [!WARNING]
> **Early Alpha — known bugs.** Dota VisuAsist is currently in active **Alpha** testing and some features may behave unexpectedly or break in live matches. Please report bugs in [GitHub Issues](https://github.com/MultiVisual/dota-visuasist/issues/new) or on [Discord](https://discord.gg/PhByFpv6pc).

> [!NOTE]
> **Zero memory reading, zero injection, zero input automation.** Dota VisuAsist strictly uses Valve's official **Game State Integration** (`127.0.0.1:3000`) and screen capture for draft picks. The only file written into the game folder is the GSI config — and only when you click **Connect Dota 2**.

> [!IMPORTANT]
> The executable is not code-signed, so SmartScreen may warn on first launch. Verify checksums using `SHA256SUMS.txt` from the release page, or build from source.

---

<a id="showcase"></a>
## 🖼️ Showcase

<div align="center">
  <img src="docs/overlay.png" alt="In-match click-through overlay" width="820" />
  <p><em>Movable, click-through in-match overlay widgets with map timers, items, and live rank benchmarks</em></p>
  <img src="docs/main.png" alt="Main desktop window" width="820" />
  <p><em>Main companion window: tier lists, hero builds, patch notes, and settings</em></p>
  <img src="docs/draft.png" alt="Draft suggestion widget" width="520" />
  <p><em>Compact draft overlay with counters, synergies, and screen-scanned picks</em></p>
</div>

---

<a id="features"></a>
## ✨ Key Features

- **🧠 Smart Draft Assistant (All Pick & Captain's Mode)** — Hero recommendations tailored to your role, rank, and hero pool. Tracks counters, synergies, unbanned threats, team gaps, and auto-reads picks directly from your screen.
- **🧩 Click-Through In-Match Overlay** — Next item with gold ETA, counter/save items against enemy heroes, skill & talent order, support kit tracker (wards, sentries, dust, smoke, buyback, TP), live rank benchmarks (GPM/XPM/LH/fights/deaths), and fast post-death disable review.
- **⏱️ Map Timers & Non-Intrusive Reminders** — Stack, pull, rune, shrine, lotus, Tormentor, siege wave, and neutral tier timings (`src-tauri/data/timings.json`, patch 7.42a). Pop-up toast reminders never steal game focus and can be individually muted.
- **📊 Builds, Tier Lists & Patch Notes** — Powered by OpenDota API with bundled SQLite cache and Valve's live patch feed, plus hero build viewer for any hero.
- **🎨 5 Widget Styles & Winter Theme** — Switch between **Winter**, **Sunset**, **Glass**, **Cyber**, and **Gold**. Optional winter effects add snowfall, garlands, Santa hats on portraits, and fireworks on kills.
- **🌍 Multilingual UI & Shareable Configs** — Full interface in **English**, **Ukrainian**, and **Russian**. Save named setups, pass config files to friends, and extend logic via custom `rules.json`.

---

<a id="quick-start"></a>
## 🚀 Quick Start & Overlay Controls

1. Download **`DotaVisuAsist.exe`** from [Releases](https://github.com/MultiVisual/dota-visuasist/releases/latest) and run it.
2. The app starts with a small window in Russian, with Discord and GitHub buttons. Press **Подключить Dota 2** (Connect Dota 2) to install the local Game State Integration config, then **Открыть программу** (Open the program).
3. To switch to English or Ukrainian, open the last tab (**Настройки**) and change **Язык интерфейса**. The first connection opens our GitHub profile and Discord server once.
4. In Steam, add **`-gamestateintegration`** to Dota 2's launch options and restart the game.
5. Set Dota 2 video mode to **Borderless Window** (exclusive fullscreen blocks overlays).

| Hotkey | Action |
| :--- | :--- |
| **`Ctrl + F9`** | Show or hide the overlay (`F9` stays free for Dota pause) |
| **`Ctrl + F10`** | Arrange mode: drag, resize, hide widgets, and switch widget style |
| **`Ctrl + F8`** | Cycle between Auto, Draft, and Match panels |

<details>
<summary><b>📁 Config Files, Custom <code>rules.json</code> & Troubleshooting</b></summary>

All user files live in `%AppData%\MultiVisuals\DotaVisuAsist`:

| File | Purpose |
| :--- | :--- |
| `settings.json` | Current settings and saved widget coordinates |
| `configs\*.json` | Named config snapshots to save, load, rename, or share |
| `rules.json` | Custom hero tags, counters, synergies, and pair rules |
| `profile.json` | Your personal hero pools |

**Custom `rules.json` example:**
```json
{
  "heroes": { "axe": { "add_tags": ["save"], "remove_tags": [], "positions": { "3": 0.9, "4": 0.1 } } },
  "counters": [{ "enemy": "illusions", "pick": "aoe", "weight": 3 }],
  "synergies": [{ "ally": "late", "pick": "save", "weight": 2 }],
  "pairs": [{ "hero": "axe", "vs": "phantom_lancer", "weight": 2, "note": "Counter Helix on illusions" }],
  "items": []
}
```

**Troubleshooting:**
- **Game not connected:** Confirm `-gamestateintegration` in Steam launch options and click **Connect Dota 2** again after updating.
- **Overlay hidden behind game:** Switch Dota 2 to **Borderless Window**.
- **Picks not recognized:** Test a screenshot directly — output is written next to the image as `.txt`:
  ```powershell
  .\DotaVisuAsist.exe --test-image .\screenshot.png
  ```

</details>

<details>
<summary><b>⚠️ Known Limitations (What It Cannot Do)</b></summary>

- Dota 2 GSI does not report which enemy dealt lethal damage, so post-death review covers speed and disables only.
- Enemy draft picks are not exposed in player GSI; they are read via screen capture (16:9 main monitor recommended) or entered manually.
- Benchmark numbers compare against whole-match hero averages from OpenDota (skewed toward parsed/pro matches).
- Timings and item rules target patch **7.42a** and need refreshing after major map patches.
- Version 1.0 was validated against simulated game state — please report real-match findings in Issues.

</details>

---

<a id="build"></a>
## 🛠️ Build from Source

Requires **Rust (stable)**, **Node.js 22.12+**, and on Windows the **Visual Studio C++ Build Tools**.

```powershell
# Install frontend dependencies
npm install

# Run in development mode
npm run tauri dev

# Build standalone release executable
npm run tauri build -- --no-bundle

# Run frontend tests, type-check, and Rust unit tests
npm test
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
```

<details>
<summary><b>🐧 Linux Build Dependencies & Matchup Refresh</b></summary>

Linux is supported structurally but not yet pre-packaged in releases. Required libraries:
```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev libpipewire-0.3-dev \
  libxcb1-dev libxrandr-dev libdbus-1-dev libclang-dev
```

Refresh embedded OpenDota matchup data (`src-tauri/data/public.json`) and rebuild:
```powershell
python -I tools/update_matchups.py
```

</details>

---

<a id="architecture"></a>
## 🧠 Architecture

Built with **Tauri 2** (Rust backend) + **Svelte 5** / **TypeScript 5.9** / **Vite 8** frontend. See the full breakdown in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

<details>
<summary><b>📂 High-Level Module Map</b></summary>

| Path | Responsibility |
| :--- | :--- |
| `src-tauri/src/core/` | Pure tested logic: draft scoring, item rules, builds, reminders, death log, vision |
| `src-tauri/src/data/` | OpenDota client, SQLite cache, matchup table, patch parser, configs & rules |
| `src-tauri/src/gsi.rs` | Local HTTP server on `127.0.0.1:3000` receiving Valve Game State Integration |
| `src-tauri/src/overlay.rs`, `notify.rs` | Transparent click-through overlay window, global hotkeys, focus-free toasts |
| `src-tauri/src/screen.rs` | Screen capture via `xcap` for draft pick recognition |
| `src-tauri/data/` | Static tables: `heroes.json`, `relations.json`, `items.json`, `timings.json`, `public.json` |
| `src/ui/`, `src/lib/` | Svelte 5 widgets, layout persistence, Captain's Mode order, Santa hat coordinates |

</details>

---

<a id="community"></a>
## 🌐 Links & Community

<div align="center">

[![Discord](https://img.shields.io/badge/Discord-Multi_Visual-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/PhByFpv6pc)
[![MultiVisual Profile](https://img.shields.io/badge/MultiVisual-GitHub_Profile-181717?style=for-the-badge&logo=github)](https://github.com/MultiVisual)
[![Architecture](https://img.shields.io/badge/Docs-Architecture-3B82F6?style=for-the-badge&logo=readthedocs&logoColor=white)](docs/ARCHITECTURE.md)
[![Changelog](https://img.shields.io/badge/Changelog-Read_Notes-FFB03A?style=for-the-badge&logo=readthedocs&logoColor=111216)](CHANGELOG.md)
[![Report Bug](https://img.shields.io/badge/Issues-Report_Bug-E60039?style=for-the-badge&logo=github)](https://github.com/MultiVisual/dota-visuasist/issues/new)
[![Third-Party](https://img.shields.io/badge/Credits-Third--Party-1E1F26?style=for-the-badge)](THIRD-PARTY.md)

</div>

---

<div align="center">
  <sub>Not affiliated with or endorsed by Valve Corporation. Dota 2 and its hero/item art belong to Valve. Statistics powered by <a href="https://www.opendota.com/">OpenDota</a>. See <a href="THIRD-PARTY.md">THIRD-PARTY.md</a> for bundled fonts and licenses.</sub>
</div>
