//! Reading the pick bar from the screen. Only the screen image is used; the game
//! process is never touched.
use std::path::PathBuf;

use image::{DynamicImage, RgbImage};
use serde::Serialize;
use tauri::{Manager, State};
use xcap::Monitor;

use super::hero_stats;
use crate::core::vision::{self, Layout, Scan, Template};
use crate::data::error::DataError;
use crate::data::repository::now;
use crate::images;
use crate::AppState;

fn capture_error(e: impl std::fmt::Display) -> DataError {
    DataError::Storage(format!("screen capture: {e}"))
}

/// The primary monitor, where the game normally runs.
fn capture() -> Result<RgbImage, DataError> {
    let monitors = Monitor::all().map_err(capture_error)?;
    let monitor = monitors
        .iter()
        .find(|m| m.is_primary().unwrap_or(false))
        .or_else(|| monitors.first())
        .ok_or_else(|| capture_error("no monitor"))?;
    let frame = monitor.capture_image().map_err(capture_error)?;
    Ok(DynamicImage::ImageRgba8(frame).into_rgb8())
}

/// Portraits are prepared once per run; missing pictures are downloaded.
async fn templates(state: &AppState) -> Result<&[Template], DataError> {
    state
        .templates
        .get_or_try_init(|| async {
            let heroes = hero_stats(state, false).await?;
            let mut out = Vec::new();
            for hero in &heroes.data {
                let Some(bytes) =
                    images::image(&state.api, &state.cache, "heroes", &hero.slug).await
                else {
                    continue;
                };
                if let Ok(picture) = image::load_from_memory(&bytes) {
                    out.extend(Template::new(hero.id, &picture.into_rgb8()));
                }
            }
            // A partial set would mistake a missing hero for another one.
            if out.len() < heroes.data.len() {
                return Err(DataError::Network("hero portraits are incomplete".into()));
            }
            Ok(out)
        })
        .await
        .map(Vec::as_slice)
}

/// `vision.json` in the data folder overrides the built-in slot positions.
fn layout(dir: &std::path::Path) -> Layout {
    std::fs::read_to_string(dir.join("vision.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn data_dir(app: &tauri::AppHandle) -> Result<PathBuf, DataError> {
    Ok(app.state::<AppState>().folder.clone())
}

#[tauri::command]
pub async fn scan_screen(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    captains: bool,
) -> Result<Scan, DataError> {
    let templates = templates(&state).await?;
    let layout = layout(&data_dir(&app)?);
    Ok(recognize(&capture()?, &layout, templates, captains))
}

fn recognize(frame: &RgbImage, layout: &Layout, templates: &[Template], captains: bool) -> Scan {
    if captains {
        vision::scan_captains(frame, layout, templates)
    } else {
        vision::scan(frame, layout, templates)
    }
}

/// `--test-image <file>`: recognizes a saved screenshot, for calibrating `vision.json`.
pub async fn test_image(app: tauri::AppHandle, path: PathBuf) -> Result<String, DataError> {
    let state = app.state::<AppState>();
    let templates = templates(&state).await?;
    let layout = layout(&data_dir(&app)?);
    let frame = image::open(&path).map_err(capture_error)?.into_rgb8();
    let names = hero_stats(&state, false).await?.data;
    let mut report = format!("{}x{}\n", frame.width(), frame.height());
    for (mode, captains) in [("All Pick", false), ("Captain's Mode", true)] {
        let scan = recognize(&frame, &layout, templates, captains);
        for (label, list) in [
            ("Radiant", scan.radiant),
            ("Dire", scan.dire),
            ("Bans", scan.bans),
        ] {
            let heroes: Vec<String> = list
                .iter()
                .map(|f| {
                    let name = names.iter().find(|h| h.id == f.id).map(|h| h.name.as_str());
                    format!("{} {:.2}", name.unwrap_or("?"), f.score)
                })
                .collect();
            report.push_str(&format!("{mode} {label}: {}\n", heroes.join(", ")));
        }
    }
    let out = path.with_extension("txt");
    std::fs::write(&out, &report).map_err(capture_error)?;
    Ok(report)
}

#[derive(Serialize)]
pub struct Saved {
    path: String,
}

/// Stores a screenshot, used to calibrate the slot positions.
#[tauri::command]
pub async fn save_capture(app: tauri::AppHandle) -> Result<Saved, DataError> {
    let dir = data_dir(&app)?.join("captures");
    std::fs::create_dir_all(&dir).map_err(capture_error)?;
    let path = dir.join(format!("capture-{}.png", now()));
    capture()?.save(&path).map_err(capture_error)?;
    Ok(Saved {
        path: path.display().to_string(),
    })
}
