//! Turns the main window into a transparent layer over the whole borderless game and back.
//! Ctrl+F9 switches the mode; Ctrl+F10 lets the mouse reach the overlay or pass through it.
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::screen;

struct Saved {
    size: PhysicalSize<u32>,
    position: PhysicalPosition<i32>,
    maximized: bool,
}

#[derive(Default)]
struct Overlay {
    /// Geometry of the normal window; present exactly while the overlay is shown.
    saved: Option<Saved>,
    clickable: bool,
    /// Show for the whole match and hide after it, as reported by GSI.
    auto: bool,
    always_on_top: bool,
    /// The overlay on screen was shown by the match, not by the user.
    by_auto: bool,
}

static STATE: Mutex<Overlay> = Mutex::new(Overlay {
    saved: None,
    clickable: false,
    auto: false,
    always_on_top: false,
    by_auto: false,
});

#[derive(Clone, Copy, Serialize)]
pub struct Mode {
    on: bool,
    clickable: bool,
}

fn state() -> std::sync::MutexGuard<'static, Overlay> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn mode(overlay: &Overlay) -> Mode {
    Mode {
        on: overlay.saved.is_some(),
        clickable: overlay.clickable,
    }
}

pub fn is_on() -> bool {
    state().saved.is_some()
}

fn enter(window: &WebviewWindow) -> tauri::Result<Saved> {
    let maximized = window.is_maximized()?;
    if maximized {
        window.unmaximize()?;
    }
    let saved = Saved {
        size: window.inner_size()?,
        position: window.outer_position()?,
        maximized,
    };
    window.set_min_size(None::<PhysicalSize<u32>>)?;
    window.set_decorations(false)?;
    window.set_shadow(false)?;
    window.set_always_on_top(true)?;
    // Keeps the panel out of screenshots, so recognition never reads our own window.
    window.set_content_protected(true)?;
    window.set_ignore_cursor_events(true)?;
    if let Some(monitor) = window.current_monitor()? {
        let (area, origin) = (monitor.size(), monitor.position());
        window.set_position(PhysicalPosition::new(origin.x, origin.y))?;
        // One pixel short, so Windows does not treat the layer as a fullscreen application.
        window.set_size(PhysicalSize::new(area.width, area.height.saturating_sub(1)))?;
    }
    Ok(saved)
}

fn leave(
    window: &WebviewWindow,
    saved: &Saved,
    always_on_top: bool,
    min: (f64, f64),
) -> tauri::Result<()> {
    window.set_ignore_cursor_events(false)?;
    window.set_content_protected(false)?;
    window.set_decorations(true)?;
    window.set_shadow(true)?;
    window.set_always_on_top(always_on_top)?;
    window.set_size(saved.size)?;
    window.set_position(saved.position)?;
    if saved.maximized {
        window.maximize()?;
    } else {
        let min = screen::logical_min(window, min)?;
        window.set_min_size(Some(min))?;
    }
    Ok(())
}

fn apply(app: &AppHandle, overlay: &mut Overlay, on: bool) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    // A minimized window reports no real geometry and would not appear.
    window.unminimize()?;
    overlay.by_auto = false;
    match (on, overlay.saved.take()) {
        (true, None) => {
            overlay.clickable = false;
            overlay.saved = Some(enter(&window)?);
        }
        (true, saved) => overlay.saved = saved,
        (false, Some(saved)) => {
            let min = crate::commands::window_min(&app.state::<crate::AppState>());
            leave(&window, &saved, overlay.always_on_top, min)?
        }
        (false, None) => {}
    }
    window.show()?;
    app.emit("overlay", mode(overlay))
}

pub fn set(app: &AppHandle, on: bool) -> tauri::Result<()> {
    apply(app, &mut state(), on)
}

fn toggle(app: &AppHandle) -> tauri::Result<()> {
    let on = !is_on();
    set(app, on)?;
    // Coming back by key means the user wants to work with the window.
    if !on {
        if let Some(window) = app.get_webview_window("main") {
            window.set_focus()?;
        }
    }
    Ok(())
}

fn toggle_clicks(app: &AppHandle) -> tauri::Result<()> {
    let mut overlay = state();
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    if overlay.saved.is_none() {
        return Ok(());
    }
    overlay.clickable = !overlay.clickable;
    window.set_ignore_cursor_events(!overlay.clickable)?;
    app.emit("overlay", mode(&overlay))
}

/// Called by GSI when a match begins or ends. The work is done on the main thread:
/// window calls from another thread while holding the lock could deadlock with it.
pub fn match_changed(app: &AppHandle, active: bool) {
    let handle = app.clone();
    let result = app.run_on_main_thread(move || {
        if let Err(e) = follow_match(&handle, active) {
            eprintln!("overlay: {e}");
        }
    });
    if let Err(e) = result {
        eprintln!("overlay: {e}");
    }
}

fn follow_match(app: &AppHandle, active: bool) -> tauri::Result<()> {
    let mut overlay = state();
    if !overlay.auto {
        return Ok(());
    }
    if active {
        // An overlay the user opened stays theirs.
        if overlay.saved.is_none() {
            apply(app, &mut overlay, true)?;
            overlay.by_auto = true;
        }
    } else if overlay.saved.is_some() && overlay.by_auto {
        apply(app, &mut overlay, false)?;
        if let Some(window) = app.get_webview_window("main") {
            window.minimize()?;
        }
    }
    Ok(())
}

/// Ctrl+F8: the panel follows the game, or is held on the draft or the match.
fn next_panel(app: &AppHandle) -> tauri::Result<()> {
    if is_on() {
        app.emit("overlay-panel", ())?;
    }
    Ok(())
}

/// A busy key leaves the button in the window as the way to switch.
pub fn register_keys(app: &AppHandle) {
    type Action = fn(&AppHandle) -> tauri::Result<()>;
    let keys: [(Code, Action); 3] = [
        (Code::F8, next_panel),
        (Code::F9, toggle),
        (Code::F10, toggle_clicks),
    ];
    for (code, action) in keys {
        let shortcut = Shortcut::new(Some(Modifiers::CONTROL), code);
        let result = app
            .global_shortcut()
            .on_shortcut(shortcut, move |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    if let Err(e) = action(app) {
                        eprintln!("overlay: {e}");
                    }
                }
            });
        if let Err(e) = result {
            eprintln!("shortcut: {e}");
        }
    }
}

#[tauri::command]
pub fn set_overlay(app: AppHandle, on: bool) -> Result<(), String> {
    set(&app, on).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_overlay_options(app: AppHandle, auto: bool, always_on_top: bool) {
    let turned_on = {
        let mut overlay = state();
        let turned_on = auto && !overlay.auto;
        overlay.auto = auto;
        overlay.always_on_top = always_on_top;
        turned_on
    };
    // A match that was already running when this was switched on sends no further change.
    if turned_on && crate::gsi::active() {
        match_changed(&app, true);
    }
}
