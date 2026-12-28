# How it is put together

Tauri 2 with a Rust backend and a Svelte 5 frontend.

## Backend (`src-tauri/src`)

| Path | What is there |
|---|---|
| `core/` | Pure logic with unit tests: scoring, item rules, builds, reminders, death log, screen recognition |
| `data/` | OpenDota client, SQLite cache, embedded matchup table, patch notes parser, user rules, the settings and config files |
| `commands/` | What the frontend can call |
| `gsi.rs` | Local server on `127.0.0.1:3000` that receives the game's state, and writes its config file |
| `overlay.rs` | Turns the main window into a transparent layer over the game and back, global shortcuts |
| `notify.rs` | The small click-through window for reminders |
| `screen.rs` | Screen capture |

Static data is in `src-tauri/data/`: `heroes.json` (tags and positions), `relations.json` (hand written pairs),
`items.json` (counter items), `timings.json` (map events), `public.json` (win rates with and against, generated).

## Frontend (`src`)

`ui/` holds the components, `lib/` the logic that can be tested without a window. One bundle serves both windows;
the reminder window shows only `Toast.svelte`. Overlay widgets are wrapped in `Widget.svelte`, their saved places
are handled in `lib/layout.ts`, the Captain's Mode pick and ban order is in `lib/cm.ts`, and `lib/hats.json` says where each hero's head is on the portrait.

## Data flow during a match

1. Dota posts JSON to the local server a couple of times a second.
2. `gsi.rs` keeps the last report and feeds the reminder tracker and the death log.
3. The overlay asks for `game_view` once a second and derives the widgets from it.

## Refreshing the matchup table

```powershell
python -I tools/update_matchups.py
```

It queries OpenDota's explorer and rewrites `public.json`. Rebuild afterwards.

## Rules the project follows

- Nothing that reads or writes game memory, injects into the game or sends input.
- Anything shown as advice has to come from data or a written rule, and a missing value stays empty instead of
  being guessed.
