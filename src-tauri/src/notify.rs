//! Notifications over the game: a second window that never takes clicks or focus and
//! disappears by itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State};

use crate::commands::hero_stats;

use crate::core::death::{Death, Log, Sample};
use crate::core::reminders::{upcoming, Cheer, Config, Event, Note, Own, Timer, Tracker};
use crate::data::error::DataError;
use crate::gsi;
use crate::AppState;

const SHOWN_FOR: Duration = Duration::from_secs(6);
/// Below the game's top bar, as a share of the monitor height.
const TOP: f64 = 0.13;

static CONFIG: Mutex<Option<Config>> = Mutex::new(None);
static TRACKER: Mutex<Option<Tracker>> = Mutex::new(None);
static DEATHS: Mutex<Option<Log>> = Mutex::new(None);
static CHEER: Mutex<Option<Cheer>> = Mutex::new(None);
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn events() -> &'static [Event] {
    static EVENTS: std::sync::OnceLock<Vec<Event>> = std::sync::OnceLock::new();
    // Built-in data; a test makes sure it parses.
    EVENTS.get_or_init(|| {
        serde_json::from_str(include_str!("../data/timings.json")).unwrap_or_default()
    })
}

/// Called for every game report while a match is running.
pub fn game_tick(app: &AppHandle, clock: i64, own: Option<Own>) {
    if let (Some(own), Ok(mut log)) = (&own, DEATHS.lock()) {
        log.get_or_insert_with(Default::default).push(Sample {
            clock,
            alive: own.alive,
            health: own.health,
            stunned: own.stunned,
            silenced: own.silenced,
            hexed: own.hexed,
        });
    }
    let config = CONFIG.lock().ok().and_then(|c| c.clone());
    let Some(config) = config else {
        return;
    };
    if let (true, Some(own), Ok(mut cheer)) = (config.cheer, &own, CHEER.lock()) {
        if let Some(note) = cheer
            .get_or_insert_with(Default::default)
            .update(own.kills, clock)
        {
            show(app, vec![note]);
        }
    }
    let notes = match TRACKER.lock() {
        Ok(mut tracker) => tracker.get_or_insert_with(Default::default).update(
            events(),
            &config,
            clock,
            own.as_ref(),
        ),
        Err(_) => return,
    };
    if !notes.is_empty() {
        show(app, notes);
    }
}

fn show(app: &AppHandle, notes: Vec<Note>) {
    let handle = app.clone();
    // Window calls belong on the main thread.
    let result = app.run_on_main_thread(move || {
        if let Err(e) = present(&handle, &notes) {
            eprintln!("notification: {e}");
        }
    });
    if let Err(e) = result {
        eprintln!("notification: {e}");
    }
}

fn present(app: &AppHandle, notes: &[Note]) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("toast") else {
        return Ok(());
    };
    window.set_ignore_cursor_events(true)?;
    window.set_content_protected(true)?;
    if let Some(monitor) = window.primary_monitor()? {
        let (area, origin, width) = (monitor.size(), monitor.position(), window.outer_size()?);
        window.set_position(PhysicalPosition::new(
            origin.x + (area.width.saturating_sub(width.width) / 2) as i32,
            origin.y + (f64::from(area.height) * TOP) as i32,
        ))?;
    }
    app.emit_to("toast", "notes", notes)?;
    window.show()?;
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        std::thread::sleep(SHOWN_FOR);
        // A newer notification keeps the window up.
        if GENERATION.load(Ordering::SeqCst) == generation {
            if let Err(e) = window.hide() {
                eprintln!("notification: {e}");
            }
        }
    });
    Ok(())
}

const HINTS: [&str; 6] = ["tp", "buyback", "spend_gold", "wards", "detection", "smoke"];

#[tauri::command]
pub async fn set_reminders(
    state: State<'_, AppState>,
    mut config: Config,
    enemy_ids: Vec<u32>,
) -> Result<(), DataError> {
    // Without hero data the invisibility hint just stays off.
    if let (Ok(heroes), Ok((rules, _))) = (hero_stats(&state, false).await, state.store.rules()) {
        config.enemy_invis = heroes
            .data
            .iter()
            .filter(|h| enemy_ids.contains(&h.id))
            .filter_map(|h| rules.heroes.get(&h.slug))
            .any(|info| info.has("invis"));
    }
    if let Ok(mut current) = CONFIG.lock() {
        *current = Some(config);
    }
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameView {
    clock: i64,
    paused: bool,
    hero: Option<u32>,
    alive: bool,
    respawn: i64,
    gold: i64,
    items: Vec<String>,
    last_hits: i64,
    denies: i64,
    gpm: i64,
    level: i64,
    main: Vec<String>,
    charges: HashMap<String, i64>,
    abilities: HashMap<String, i64>,
    buyback_cost: i64,
    buyback_cooldown: i64,
    ward_cooldown: i64,
    enemy_invis: bool,
    xpm: i64,
    kills: i64,
    deaths: i64,
    assists: i64,
    timers: Vec<Timer>,
    /// The player's deaths of this game, oldest first.
    death_log: Vec<Death>,
}

/// The running match for the overlay; `None` outside one.
#[tauri::command]
pub fn game_view() -> Option<GameView> {
    let game = gsi::running()?;
    let config = CONFIG
        .lock()
        .ok()
        .and_then(|c| c.clone())
        .unwrap_or_default();
    let own = game.own.unwrap_or_default();
    Some(GameView {
        clock: game.clock,
        paused: game.paused,
        hero: game.hero,
        alive: own.alive,
        respawn: own.respawn,
        gold: own.gold,
        items: own.items,
        last_hits: own.last_hits,
        denies: own.denies,
        gpm: own.gpm,
        level: own.level,
        main: own.main,
        charges: own.charges,
        abilities: own.abilities,
        buyback_cost: own.buyback_cost,
        buyback_cooldown: own.buyback_cooldown,
        ward_cooldown: own.ward_cooldown,
        enemy_invis: config.enemy_invis,
        xpm: own.xpm,
        kills: own.kills,
        deaths: own.deaths,
        assists: own.assists,
        timers: upcoming(events(), &config, game.clock),
        death_log: DEATHS
            .lock()
            .ok()
            .and_then(|log| log.as_ref().map(|l| l.deaths().to_vec()))
            .unwrap_or_default(),
    })
}

/// Everything that can be switched off, timed events first.
#[tauri::command]
pub fn reminder_keys() -> Vec<String> {
    let mut keys: Vec<String> = events().iter().map(|e| e.key.clone()).collect();
    keys.dedup();
    keys.extend(HINTS.map(String::from));
    keys
}

/// Shows a sample, so the player sees where notifications appear.
#[tauri::command]
pub fn test_reminder(app: AppHandle) {
    show(
        &app,
        vec![Note {
            key: "test".into(),
            lead: 0,
        }],
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn built_in_timings_parse() {
        assert!(!super::events().is_empty());
    }
}
