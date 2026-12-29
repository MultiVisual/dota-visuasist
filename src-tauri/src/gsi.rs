//! Dota 2 Game State Integration: the game itself posts its state to a local port.
//! This is Valve's official interface; nothing is read from the game process.
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;
use tauri::AppHandle;

use crate::core::reminders::Own;
use crate::data::error::DataError;
use crate::notify;
use crate::overlay;

static BIND_ERROR: std::sync::OnceLock<String> = std::sync::OnceLock::new();
pub const PORT: u16 = 3000;
const TOKEN: &str = "draft-assistant";
const CONFIG_NAME: &str = "gamestate_integration_draftassistant.cfg";
const MAX_BODY: usize = 1 << 20;
/// The config asks for a heartbeat every 10 seconds.
const SILENCE: Duration = Duration::from_secs(35);

#[derive(Debug, Clone, Default, PartialEq)]
struct Report {
    match_id: String,
    drafting: bool,
    /// From the pick to the end of the game: the time the automatic overlay is up.
    active: bool,
    radiant: Option<bool>,
    hero: Option<u32>,
    draft: Draft,
    /// Game clock, only while the match runs.
    clock: Option<i64>,
    paused: bool,
    own: Option<Own>,
}

fn parse_own(json: &Value) -> Option<Own> {
    let hero = &json["hero"];
    let alive = hero["alive"].as_bool()?;
    // No `items` section means a config file from an older version: "you have no ..."
    // hints would all be wrong, so there are none.
    let slots = json["items"].as_object()?;
    let key = |slot: &Value| Some(slot["name"].as_str()?.strip_prefix("item_")?.to_string());
    let mut items: Vec<String> = slots.values().filter_map(key).collect();
    // The shard is consumed on purchase and never shows up in a slot.
    if hero["aghanims_shard"] == true {
        items.push("aghanims_shard".to_string());
    }
    let main = (0..6)
        .filter_map(|n| key(slots.get(&format!("slot{n}"))?))
        .collect();
    let mut charges = HashMap::new();
    for slot in slots.values() {
        if let (Some(item), Some(n)) = (key(slot), slot["charges"].as_i64()) {
            *charges.entry(item).or_insert(0) += n;
        }
    }
    let abilities = json["abilities"]
        .as_object()
        .into_iter()
        .flat_map(|all| all.values())
        .filter_map(|a| Some((a["name"].as_str()?.to_string(), a["level"].as_i64()?)))
        .collect();
    Some(Own {
        level: hero["level"].as_i64().unwrap_or(0),
        main,
        charges,
        abilities,
        health: hero["health_percent"].as_i64().unwrap_or(0),
        stunned: hero["stunned"] == true,
        silenced: hero["silenced"] == true,
        hexed: hero["hexed"] == true,
        xpm: json["player"]["xpm"].as_i64().unwrap_or(0),
        kills: json["player"]["kills"].as_i64().unwrap_or(0),
        deaths: json["player"]["deaths"].as_i64().unwrap_or(0),
        assists: json["player"]["assists"].as_i64().unwrap_or(0),
        alive,
        gold: json["player"]["gold"].as_i64().unwrap_or(0),
        buyback_cost: hero["buyback_cost"].as_i64().unwrap_or(0),
        buyback_cooldown: hero["buyback_cooldown"].as_i64().unwrap_or(0),
        items,
        ward_cooldown: json["map"]["ward_purchase_cooldown"].as_i64().unwrap_or(0),
        respawn: hero["respawn_seconds"].as_i64().unwrap_or(0),
        last_hits: json["player"]["last_hits"].as_i64().unwrap_or(0),
        denies: json["player"]["denies"].as_i64().unwrap_or(0),
        gpm: json["player"]["gpm"].as_i64().unwrap_or(0),
    })
}

/// The `draft` section. The game fills it for spectators; a player may get it empty.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Draft {
    radiant: Vec<u32>,
    dire: Vec<u32>,
    bans: Vec<u32>,
}

fn parse_draft(json: &Value) -> Draft {
    let mut draft = Draft::default();
    for (team, radiant) in [("team2", true), ("team3", false)] {
        let Some(fields) = json["draft"][team].as_object() else {
            continue;
        };
        for (key, value) in fields {
            let id = value.as_u64().and_then(|id| u32::try_from(id).ok());
            let Some(id) = id.filter(|&id| id > 0 && key.ends_with("_id")) else {
                continue;
            };
            if key.starts_with("ban") {
                draft.bans.push(id);
            } else if key.starts_with("pick") && radiant {
                draft.radiant.push(id);
            } else if key.starts_with("pick") {
                draft.dire.push(id);
            }
        }
    }
    draft
}

static LAST: Mutex<Option<(Instant, Report)>> = Mutex::new(None);

/// Whether the game says a match is on right now.
pub fn active() -> bool {
    LAST.lock().is_ok_and(|last| {
        last.as_ref()
            .is_some_and(|(at, r)| r.active && at.elapsed() < SILENCE)
    })
}

fn parse(body: &[u8]) -> Option<Report> {
    let json: Value = serde_json::from_slice(body).ok()?;
    if json["auth"]["token"] != TOKEN {
        return None;
    }
    let state = json["map"]["game_state"].as_str().unwrap_or("");
    Some(Report {
        match_id: json["map"]["matchid"].as_str().unwrap_or("").to_string(),
        drafting: matches!(
            state,
            "DOTA_GAMERULES_STATE_HERO_SELECTION" | "DOTA_GAMERULES_STATE_STRATEGY_TIME"
        ),
        radiant: match json["player"]["team_name"].as_str() {
            Some("radiant") => Some(true),
            Some("dire") => Some(false),
            _ => None,
        },
        hero: json["hero"]["id"]
            .as_u64()
            .and_then(|id| u32::try_from(id).ok())
            .filter(|&id| id > 0),
        draft: parse_draft(&json),
        clock: matches!(
            state,
            "DOTA_GAMERULES_STATE_PRE_GAME" | "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS"
        )
        .then(|| json["map"]["clock_time"].as_i64())
        .flatten(),
        paused: json["map"]["paused"] == true,
        // The states between the pick and the first horn keep the overlay up.
        active: matches!(
            state,
            "DOTA_GAMERULES_STATE_HERO_SELECTION"
                | "DOTA_GAMERULES_STATE_STRATEGY_TIME"
                | "DOTA_GAMERULES_STATE_TEAM_SHOWCASE"
                | "DOTA_GAMERULES_STATE_WAIT_FOR_MAP_TO_LOAD"
                | "DOTA_GAMERULES_STATE_PRE_GAME"
                | "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS"
        ),
        own: parse_own(&json),
    })
}

fn handle(stream: TcpStream, app: &AppHandle) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream);
    let mut length = 0;
    // Headers are bounded so that a stray client cannot grow memory.
    let mut head = (&mut reader).take(16 * 1024);
    let mut line = String::new();
    loop {
        line.clear();
        if head.read_line(&mut line)? == 0 || line == "\r\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(0);
            }
        }
    }
    if length <= MAX_BODY {
        let mut body = vec![0; length];
        reader.read_exact(&mut body)?;
        let mut changed = None;
        let mut tick = None;
        if let (Some(report), Ok(mut last)) = (parse(&body), LAST.lock()) {
            if last.as_ref().is_some_and(|(_, r)| r.active) != report.active {
                changed = Some(report.active);
            }
            tick = report
                .clock
                .filter(|_| !report.paused)
                .map(|clock| (clock, report.own.clone()));
            *last = Some((Instant::now(), report));
        }
        if let Some(active) = changed {
            overlay::match_changed(app, active);
        }
        if let Some((clock, own)) = tick {
            notify::game_tick(app, clock, own);
        }
    }
    reader
        .get_mut()
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
}

/// Listens on the loopback interface only. A busy port just leaves GSI unused.
pub fn start(app: AppHandle) {
    watch_silence(app.clone());
    std::thread::spawn(move || {
        let listener = match TcpListener::bind(("127.0.0.1", PORT)) {
            Ok(listener) => listener,
            Err(e) => {
                let _ = BIND_ERROR.set(format!("GSI 127.0.0.1:{PORT}: {e}"));
                return;
            }
        };
        for stream in listener.incoming().flatten() {
            // One broken request must not stop the listener.
            let _ = handle(stream, &app);
        }
    });
}

/// A closed or crashed game sends no "draft is over", so silence ends the draft.
fn watch_silence(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(5));
        let mut ended = false;
        if let Ok(mut last) = LAST.lock() {
            if let Some((at, report)) = last.as_mut() {
                if report.active && at.elapsed() >= SILENCE {
                    report.active = false;
                    report.drafting = false;
                    ended = true;
                }
            }
        }
        if ended {
            overlay::match_changed(&app, false);
        }
    });
}

pub struct Running {
    pub clock: i64,
    pub paused: bool,
    pub hero: Option<u32>,
    pub own: Option<Own>,
}

/// The match in progress, as last reported.
pub fn running() -> Option<Running> {
    let last = LAST.lock().ok()?;
    let (_, report) = last.as_ref().filter(|(at, _)| at.elapsed() < SILENCE)?;
    Some(Running {
        clock: report.clock?,
        paused: report.paused,
        hero: report.hero,
        own: report.own.clone(),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    listener_error: Option<&'static str>,
    connected: bool,
    match_id: String,
    drafting: bool,
    radiant: Option<bool>,
    hero: Option<u32>,
    draft: Draft,
}

#[tauri::command]
pub fn gsi_status() -> Status {
    let report = LAST
        .lock()
        .ok()
        .and_then(|last| last.clone())
        .filter(|(at, _)| at.elapsed() < SILENCE)
        .map(|(_, report)| report);
    let connected = report.is_some();
    let report = report.unwrap_or_default();
    Status {
        listener_error: BIND_ERROR.get().map(String::as_str),
        connected,
        match_id: report.match_id,
        drafting: report.drafting,
        radiant: report.radiant,
        hero: report.hero,
        draft: report.draft,
    }
}

fn config() -> String {
    format!(
        r#""Dota VisuAsist"
{{
    "uri"       "http://127.0.0.1:{PORT}/"
    "timeout"   "5.0"
    "buffer"    "0.1"
    "throttle"  "0.5"
    "heartbeat" "10.0"
    "data"
    {{
        "map"    "1"
        "player" "1"
        "hero"   "1"
        "draft"  "1"
        "items"  "1"
        "abilities"  "1"
    }}
    "auth"
    {{
        "token"  "{TOKEN}"
    }}
}}
"#
    )
}

/// Steam library folders listed in `libraryfolders.vdf`.
fn libraries(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|line| line.trim().strip_prefix("\"path\""))
        .map(|rest| PathBuf::from(rest.trim().trim_matches('"').replace("\\\\", "\\")))
        .collect()
}

fn dota_cfg_dir() -> Option<PathBuf> {
    let mut roots = vec![
        PathBuf::from("C:/Program Files (x86)/Steam"),
        PathBuf::from("C:/Program Files/Steam"),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(&home).join(".steam/steam"));
        roots.push(PathBuf::from(&home).join(".local/share/Steam"));
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        for (key, value) in [
            (r"HKCU\Software\Valve\Steam", "SteamPath"),
            (r"HKLM\SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
        ] {
            if let Ok(out) = std::process::Command::new("reg.exe")
                .args(["query", key, "/v", value])
                .creation_flags(0x08000000)
                .output()
            {
                if let Some((_, path)) = String::from_utf8_lossy(&out.stdout).split_once("REG_SZ") {
                    roots.push(PathBuf::from(path.trim()));
                }
            }
        }
    }
    for drive in 'A'..='Z' {
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            extern "system" {
                fn GetDriveTypeW(root: *const u16) -> u32;
            }
            let root = [drive as u16, 58, 92, 0];
            // SAFETY: null-terminated UTF-16 drive root, alive throughout this call.
            if unsafe { GetDriveTypeW(root.as_ptr()) } != 3 {
                continue;
            }
        }
        roots.push(PathBuf::from(format!("{drive}:/Games/Steam")));
        roots.push(PathBuf::from(format!("{drive}:/Games/SteamLibrary")));
        roots.push(PathBuf::from(format!("{drive}:/Program Files (x86)/Steam")));
        roots.push(PathBuf::from(format!("{drive}:/Steam")));
        roots.push(PathBuf::from(format!("{drive}:/SteamLibrary")));
    }
    let listed: Vec<PathBuf> = roots
        .iter()
        .filter_map(|r| std::fs::read_to_string(r.join("steamapps/libraryfolders.vdf")).ok())
        .flat_map(|text| libraries(&text))
        .collect();
    roots
        .into_iter()
        .chain(listed)
        .map(|r| r.join("steamapps/common/dota 2 beta/game/dota/cfg"))
        .find(|dir| valid_cfg(dir))
}

fn valid_cfg(dir: &std::path::Path) -> bool {
    dir.is_dir() && dir.parent().is_some_and(|d| d.join("gameinfo.gi").is_file())
}

fn manual_cfg(input: &str) -> Option<PathBuf> {
    let root = PathBuf::from(input.trim().trim_matches('"'));
    if !root.is_absolute() {
        return None;
    }
    ["game/dota/cfg", "dota/cfg", "cfg", "steamapps/common/dota 2 beta/game/dota/cfg", ""]
        .iter()
        .map(|part| root.join(part))
        .find(|dir| dir.ends_with("dota/cfg") && valid_cfg(dir))
}

/// Writes the GSI config into the game folder, at the user's request.
#[tauri::command]
pub async fn install_gsi(folder: Option<String>) -> Result<String, DataError> {
    let fail = |e: std::io::Error| DataError::Storage(format!("GSI config: {e}"));
    let cfg = tauri::async_runtime::spawn_blocking(move || match folder {
        Some(path) if !path.trim().is_empty() => manual_cfg(&path),
        _ => dota_cfg_dir(),
    }).await.map_err(|e| DataError::Storage(e.to_string()))?
        .ok_or_else(|| DataError::Storage("Dota 2: game/dota/cfg or game/dota/gameinfo.gi not found".into()))?;
    let dir = cfg.join("gamestate_integration");
    std::fs::create_dir_all(&dir).map_err(fail)?;
    let path = dir.join(CONFIG_NAME);
    std::fs::write(&path, config()).map_err(fail)?;
    Ok(path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_folder_requires_a_game_and_cfg() {
        let root = std::env::temp_dir().join(format!("gsi-test-{}", std::process::id()));
        let cfg = root.join("game/dota/cfg");
        std::fs::create_dir_all(&cfg).unwrap();
        assert!(manual_cfg(&root.to_string_lossy()).is_none());
        let info = root.join("game/dota/gameinfo.gi");
        std::fs::write(&info, "").unwrap();
        for path in [&root, &cfg] {
            assert_eq!(manual_cfg(&path.to_string_lossy()).unwrap(), cfg);
        }
        std::fs::remove_file(info).unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reads_draft_state_and_checks_the_token() {
        let body = br#"{"auth":{"token":"draft-assistant"},
            "map":{"matchid":"7","game_state":"DOTA_GAMERULES_STATE_HERO_SELECTION"},
            "player":{"team_name":"dire"},"hero":{"id":-1}}"#;
        let report = parse(body).expect("report");
        assert!(report.drafting);
        assert_eq!(report.radiant, Some(false));
        assert_eq!(report.hero, None);
        assert_eq!(parse(br#"{"auth":{"token":"x"}}"#), None);
    }

    #[test]
    fn reads_the_draft_section() {
        let body = br#"{"auth":{"token":"draft-assistant"},"draft":{
            "team2":{"pick0_id":1,"pick0_class":"antimage","ban0_id":5,"pick1_id":0},
            "team3":{"pick0_id":2}}}"#;
        let draft = parse(body).expect("report").draft;
        assert_eq!(
            (draft.radiant, draft.dire, draft.bans),
            (vec![1], vec![2], vec![5])
        );
    }

    #[test]
    fn finds_libraries_in_vdf() {
        let vdf = "\t\t\"path\"\t\t\"D:\\\\Games\\\\Steam\"\n";
        assert_eq!(libraries(vdf), [PathBuf::from("D:\\Games\\Steam")]);
    }
}
