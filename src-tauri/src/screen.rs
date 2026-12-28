//! Keeps the window inside the monitor's work area, also on small or scaled screens.
use tauri::{LogicalSize, PhysicalPosition, WebviewWindow};

/// Room for the title bar and window borders, which the inner size does not include.
const CHROME: (f64, f64) = (16.0, 40.0);

/// Shrinks a wanted inner size so the whole window fits a screen of this size.
fn fit(wanted: (f64, f64), screen: (f64, f64)) -> (f64, f64) {
    (
        wanted.0.min(screen.0 - CHROME.0),
        wanted.1.min(screen.1 - CHROME.1),
    )
}

/// Moves a window edge so that `len` stays within `start..start + span`.
fn clamp_axis(pos: i32, len: i32, start: i32, span: i32) -> i32 {
    pos.min(start + span - len).max(start)
}

/// The wanted minimum size, limited to what the screen can show.
pub fn logical_min(window: &WebviewWindow, min: (f64, f64)) -> tauri::Result<LogicalSize<f64>> {
    let min = match window.current_monitor()? {
        Some(monitor) => {
            let area = monitor.work_area().size;
            let logical = area.to_logical::<f64>(monitor.scale_factor());
            fit(min, (logical.width, logical.height))
        }
        None => min,
    };
    Ok(LogicalSize::new(min.0, min.1))
}

/// Sets the minimum and current inner size, both limited to the screen, then pulls
/// the window back on screen if it now sticks out.
pub fn apply(window: &WebviewWindow, size: (f64, f64), min: (f64, f64)) -> tauri::Result<()> {
    let Some(monitor) = window.current_monitor()? else {
        window.set_min_size(Some(LogicalSize::new(min.0, min.1)))?;
        return window.set_size(LogicalSize::new(size.0, size.1));
    };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let logical = area.size.to_logical::<f64>(scale);
    let screen = (logical.width, logical.height);
    let (min, size) = (fit(min, screen), fit(size, screen));

    window.set_min_size(Some(LogicalSize::new(min.0, min.1)))?;
    window.set_size(LogicalSize::new(size.0, size.1))?;

    let position = window.outer_position()?;
    let width = ((size.0 + CHROME.0) * scale).round() as i32;
    let height = ((size.1 + CHROME.1) * scale).round() as i32;
    window.set_position(PhysicalPosition::new(
        clamp_axis(position.x, width, area.position.x, area.size.width as i32),
        clamp_axis(position.y, height, area.position.y, area.size.height as i32),
    ))
}

/// The configured 1200x800 window does not fit every screen.
pub fn fit_at_startup(window: &WebviewWindow, min: (f64, f64)) -> tauri::Result<()> {
    let Some(monitor) = window.current_monitor()? else {
        return Ok(());
    };
    let area = monitor.work_area().size;
    let logical = area.to_logical::<f64>(monitor.scale_factor());
    let min = fit(min, (logical.width, logical.height));
    window.set_min_size(Some(LogicalSize::new(min.0, min.1)))?;
    let size = window.outer_size()?;
    if size.width > area.width || size.height > area.height {
        window.maximize()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{clamp_axis, fit};

    #[test]
    fn size_fits_small_screens() {
        assert_eq!(fit((480.0, 800.0), (1024.0, 576.0)), (480.0, 536.0));
        assert_eq!(fit((420.0, 480.0), (911.0, 470.0)), (420.0, 430.0));
        assert_eq!(fit((480.0, 800.0), (1920.0, 1040.0)), (480.0, 800.0));
    }

    #[test]
    fn position_stays_on_screen() {
        assert_eq!(clamp_axis(900, 800, 0, 1040), 240);
        assert_eq!(clamp_axis(-50, 800, 0, 1040), 0);
        assert_eq!(clamp_axis(100, 800, 0, 1040), 100);
        // Larger than the screen: keep the title bar reachable.
        assert_eq!(clamp_axis(100, 1200, 0, 1040), 0);
    }
}
