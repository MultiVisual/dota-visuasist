pub mod config;
pub mod draft;
pub mod ingame;
pub mod insight;
pub mod screen_scan;

use std::time::Duration;

use serde::Serialize;
use tauri::{State, WebviewWindow};

use crate::core::hero::{hero_rows, Bracket, Hero, HeroRow};
use crate::data::api::{HERO_STATS_URL, PATCH_LIST_URL};
use crate::data::error::DataError;
use crate::data::parse::{self, Patch};
use crate::data::repository::{load, Loaded, Source};
use crate::screen;
use crate::AppState;

const HERO_STATS_TTL: Duration = Duration::from_secs(6 * 3600);
const PATCH_TTL: Duration = Duration::from_secs(3600);

const COMPACT_SIZE: (f64, f64) = (480.0, 800.0);
const COMPACT_MIN: (f64, f64) = (420.0, 480.0);
pub const NORMAL_MIN: (f64, f64) = (900.0, 500.0);
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Response<T> {
    data: T,
    source: Source,
    fetched_at: u64,
    warning: Option<&'static str>,
}

impl<T> Response<T> {
    fn map<U>(loaded: Loaded<T>, f: impl FnOnce(T) -> U) -> Response<U> {
        Response {
            data: f(loaded.data),
            source: loaded.source,
            fetched_at: loaded.fetched_at,
            warning: loaded.warning,
        }
    }
}

/// Hero statistics, shared by every command that needs them.
pub(super) async fn hero_stats(
    state: &AppState,
    force: bool,
) -> Result<Loaded<Vec<Hero>>, DataError> {
    load(
        &state.cache,
        "heroStats",
        HERO_STATS_TTL,
        force,
        || state.api.text(HERO_STATS_URL),
        parse::heroes,
    )
    .await
}

#[tauri::command]
pub async fn get_heroes(
    state: State<'_, AppState>,
    bracket: Bracket,
    force: bool,
) -> Result<Response<Vec<HeroRow>>, DataError> {
    let loaded = hero_stats(&state, force).await?;
    Ok(Response::map(loaded, |heroes| hero_rows(&heroes, bracket)))
}

#[tauri::command]
pub async fn get_patch(
    state: State<'_, AppState>,
    force: bool,
) -> Result<Response<Patch>, DataError> {
    let loaded = load(
        &state.cache,
        "patchList",
        PATCH_TTL,
        force,
        || state.api.text(PATCH_LIST_URL),
        parse::latest_patch,
    )
    .await?;
    Ok(Response::map(loaded, |patch| patch))
}

/// The minimum size of the window in its current layout.
pub fn window_min(state: &AppState) -> (f64, f64) {
    let normal = state.normal_size.lock().unwrap_or_else(|e| e.into_inner());
    if normal.is_some() {
        COMPACT_MIN
    } else {
        NORMAL_MIN
    }
}

fn resize(window: &WebviewWindow, state: &AppState, compact: bool) -> tauri::Result<()> {
    let mut normal = state.normal_size.lock().unwrap_or_else(|e| e.into_inner());
    if compact {
        // `normal` is set only while compact, so a repeated call keeps the user's size.
        if normal.is_none() {
            let maximized = window.is_maximized()?;
            if maximized {
                window.unmaximize()?;
            }
            let size = window.inner_size()?.to_logical(window.scale_factor()?);
            *normal = Some((size, maximized));
            screen::apply(window, COMPACT_SIZE, COMPACT_MIN)?;
        }
    } else if let Some((size, maximized)) = normal.take() {
        screen::apply(window, (size.width, size.height), NORMAL_MIN)?;
        if maximized {
            window.maximize()?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn set_window_mode(
    window: WebviewWindow,
    state: State<'_, AppState>,
    compact: bool,
    always_on_top: bool,
) -> Result<(), String> {
    // The overlay has its own geometry; this applies again when it is left.
    if crate::overlay::is_on() {
        return Ok(());
    }
    window
        .set_always_on_top(always_on_top)
        .and_then(|()| resize(&window, &state, compact))
        .map_err(|e| e.to_string())
}
