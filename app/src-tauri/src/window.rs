//! Full screen or windowed (Settings → Tools). A choice for this computer, not
//! the team, so it lives in a file in the app's data folder, not in Supabase.
//! The main window is built at startup in the saved mode, so it never flashes
//! full screen first.
//!
//! Windowed means maximised: the title bar (minimise, restore, close) and the
//! taskbar both show. Restore shrinks it to a size that fits the screen, and
//! however it is then moved or resized, its title bar buttons are brought back
//! onto a screen (any of them, with more than one), so they can always be clicked.

use lattice_core::api::ApiError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;
use tauri::{
    AppHandle, Manager, Monitor, PhysicalPosition, PhysicalSize, Runtime, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};

/// The restored window's size at most, in logical pixels (the screen permitting).
const RESTORED: (f64, f64) = (1440.0, 900.0);
/// The smallest the window may be, in logical pixels, unless the screen is smaller.
const MIN: (f64, f64) = (1024.0, 640.0);
/// The right end of the title bar that must stay on a screen: the three
/// buttons, and the bar's height, in logical pixels.
const BUTTONS: (f64, f64) = (150.0, 32.0);
/// How long the window must be still before it is put back on a screen, so a
/// drag in progress is never fought.
const SETTLE: Duration = Duration::from_millis(500);

#[derive(Serialize, Deserialize)]
struct Prefs {
    fullscreen: bool,
}

fn file(dir: &Path) -> PathBuf {
    dir.join("window.json")
}

/// The saved mode; full screen until someone picks windowed.
fn load(dir: &Path) -> bool {
    std::fs::read(file(dir)).ok().and_then(|b| serde_json::from_slice::<Prefs>(&b).ok()).is_none_or(|p| p.fullscreen)
}

/// Builds the main window (`"create": false` in tauri.conf.json) in the saved mode.
pub fn open_main(app: &AppHandle, data_dir: &Path) -> tauri::Result<()> {
    let mut config = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == "main")
        .cloned()
        .ok_or_else(|| tauri::Error::WindowNotFound)?;
    let fullscreen = load(data_dir);
    config.fullscreen = fullscreen;
    // Windowed: sized for this screen before it shows, then maximised.
    let visible = config.visible;
    if !fullscreen {
        config.visible = false;
        config.maximized = false;
    }
    let w = WebviewWindowBuilder::from_config(app, &config)?.build()?;
    if !fullscreen {
        windowed(&w);
        if visible {
            w.show()?;
        }
        // In case a hidden window ignored it.
        if !w.is_maximized().unwrap_or(true) {
            let _ = w.maximize();
        }
    }
    keep_on_screen(&w);
    Ok(())
}

/// The screen most of the window is on, or the first one.
fn monitor_of<R: Runtime>(w: &WebviewWindow<R>) -> Option<Monitor> {
    w.current_monitor().ok().flatten().or_else(|| w.primary_monitor().ok().flatten())
}

/// Leaves full screen for a maximised window whose restored size fits the
/// screen, centred, so Restore never puts the title bar off it.
fn windowed<R: Runtime>(w: &WebviewWindow<R>) {
    if let Some(m) = monitor_of(w) {
        let (k, area) = (m.scale_factor(), m.work_area());
        let (aw, ah) = (f64::from(area.size.width), f64::from(area.size.height));
        let min = (MIN.0 * k).min(aw).min(f64::from(m.size().width)) / k;
        let min_h = (MIN.1 * k).min(ah) / k;
        let _ = w.set_min_size(Some(tauri::LogicalSize::new(min, min_h)));
        let (ww, wh) = ((RESTORED.0 * k).min(aw * 0.92), (RESTORED.1 * k).min(ah * 0.92));
        let _ = w.set_size(PhysicalSize::new(ww.round() as u32, wh.round() as u32));
        let _ = w.set_position(PhysicalPosition::new(
            area.position.x + ((aw - ww) / 2.0).round() as i32,
            area.position.y + ((ah - wh) / 2.0).round() as i32,
        ));
    }
    let _ = w.maximize();
}

/// A screen's work area (the part the taskbar leaves), in physical pixels,
/// and its scale.
#[derive(Clone, Copy, Debug)]
struct Screen {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    k: f64,
}

impl Screen {
    fn of(m: &Monitor) -> Self {
        let a = m.work_area();
        Self { x: a.position.x, y: a.position.y, w: a.size.width as i32, h: a.size.height as i32, k: m.scale_factor() }
    }

    fn contains(&self, (x, y): (i32, i32)) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    fn distance(&self, (x, y): (i32, i32)) -> i64 {
        let dx = i64::from((self.x - x).max(x - (self.x + self.w)).max(0));
        let dy = i64::from((self.y - y).max(y - (self.y + self.h)).max(0));
        dx * dx + dy * dy
    }
}

/// Where the window's outer frame (`x`, `y`, `w`, `h`) should go so its title
/// bar buttons are on a screen, and its new size if it must shrink to fit;
/// `None` if they already are. Off the side of one screen onto another is fine.
fn on_screen_spot((x, y, w, h): (i32, i32, i32, i32), screens: &[Screen]) -> Option<(i32, i32, i32, i32)> {
    let right = x + w;
    let k = screens.first().map_or(1.0, |s| s.k);
    let (bw, bh) = ((BUTTONS.0 * k) as i32, (BUTTONS.1 * k) as i32);
    // Both ends of the button group, halfway down the title bar.
    let (first, last) = ((right - bw, y + bh / 2), (right - bw / 4, y + bh / 2));
    // Each end on a screen (two side by side will do), the top of the bar not
    // above the screen the buttons are on, and no taller than that screen, so
    // its bottom isn't lost behind the taskbar for good.
    if screens.iter().any(|s| s.contains(first)) && screens.iter().any(|s| s.contains(last) && y >= s.y && h <= s.h) {
        return None;
    }
    // The nearest screen to the buttons takes them.
    let s = screens.iter().min_by_key(|s| s.distance(last))?;
    let (bw, bh) = ((BUTTONS.0 * s.k) as i32, (BUTTONS.1 * s.k) as i32);
    // Larger than the screen: shrink it to fit, filling the screen that way.
    // Otherwise its right end goes between the screen's left edge (plus the
    // buttons) and right edge, and its top between the screen's top and its
    // bottom less the title bar.
    let nx = if w > s.w { s.x } else { (x + w).clamp(s.x + bw, s.x + s.w) - w };
    let ny = if h > s.h { s.y } else { y.clamp(s.y, (s.y + s.h - bh).max(s.y)) };
    Some((nx, ny, w.min(s.w), h.min(s.h)))
}

/// Puts the window's title bar buttons back on a screen once it has been
/// moved or resized (and is neither full screen, maximised nor minimised).
fn settle<R: Runtime>(w: &WebviewWindow<R>) {
    let normal = !w.is_fullscreen().unwrap_or(true)
        && !w.is_maximized().unwrap_or(true)
        && !w.is_minimized().unwrap_or(true)
        && w.is_visible().unwrap_or(false);
    if !normal {
        return;
    }
    let (Ok(pos), Ok(size), Ok(inner), Ok(screens)) =
        (w.outer_position(), w.outer_size(), w.inner_size(), w.available_monitors())
    else {
        return;
    };
    let screens: Vec<Screen> = screens.iter().map(Screen::of).collect();
    let now = (pos.x, pos.y, size.width as i32, size.height as i32);
    if let Some((x, y, width, height)) = on_screen_spot(now, &screens) {
        if (width, height) != (now.2, now.3) {
            // The spot is for the outer frame, but set_size takes the size
            // inside it (less the title bar and borders): take the frame off,
            // or the window comes out taller than the screen by the title bar.
            let (fw, fh) = (size.width.saturating_sub(inner.width), size.height.saturating_sub(inner.height));
            let _ = w.set_size(PhysicalSize::new((width as u32).saturating_sub(fw), (height as u32).saturating_sub(fh)));
        }
        let _ = w.set_position(PhysicalPosition::new(x, y));
    }
}

/// Checks the window each time it has been still for a moment after moving
/// or resizing (Restore included). One thread waits for the moves to stop.
fn keep_on_screen<R: Runtime>(w: &WebviewWindow<R>) {
    let (tx, rx) = mpsc::channel::<()>();
    let window = w.clone();
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            // More moves within SETTLE: still being dragged, so wait on.
            loop {
                match rx.recv_timeout(SETTLE) {
                    Ok(()) => {}
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
            settle(&window);
        }
    });
    w.on_window_event(move |e| {
        if matches!(e, WindowEvent::Moved(_) | WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
            let _ = tx.send(());
        }
    });
}

fn data_dir(app: &AppHandle) -> Result<PathBuf, ApiError> {
    app.path().app_data_dir().map_err(|e| ApiError::Server(format!("Could not find the app's data folder: {e}")))
}

#[tauri::command]
pub fn window_mode_get(app: AppHandle) -> Result<bool, ApiError> {
    Ok(load(&data_dir(&app)?))
}

/// Saves the choice and switches the window now.
#[tauri::command]
pub fn window_mode_set(app: AppHandle, fullscreen: bool) -> Result<(), ApiError> {
    let bytes = serde_json::to_vec(&Prefs { fullscreen }).map_err(|e| ApiError::Server(e.to_string()))?;
    std::fs::write(file(&data_dir(&app)?), bytes)
        .map_err(|e| ApiError::Server(format!("Could not save the window setting: {e}")))?;
    if let Some(w) = app.get_webview_window("main") {
        w.set_fullscreen(fullscreen).map_err(|e| ApiError::Server(format!("Could not change the window: {e}")))?;
        if !fullscreen {
            windowed(&w);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP: Screen = Screen { x: 0, y: 0, w: 1366, h: 728, k: 1.0 };
    const RIGHT: Screen = Screen { x: 1366, y: 0, w: 1920, h: 1040, k: 1.0 };

    #[test]
    fn a_window_whose_buttons_show_stays_put() {
        assert_eq!(on_screen_spot((100, 50, 1000, 600), &[LAPTOP]), None);
    }

    #[test]
    fn a_title_bar_above_the_screen_comes_down() {
        // 1440×900 centred on a 1366×728 screen: the top was off the screen.
        assert_eq!(on_screen_spot((-37, -86, 1440, 900), &[LAPTOP]), Some((0, 0, 1366, 728)));
    }

    #[test]
    fn buttons_dragged_past_the_right_edge_come_back() {
        assert_eq!(on_screen_spot((800, 100, 1000, 600), &[LAPTOP]), Some((366, 100, 1000, 600)));
    }

    #[test]
    fn a_window_dragged_below_the_taskbar_keeps_its_title_bar() {
        assert_eq!(on_screen_spot((100, 720, 1000, 600), &[LAPTOP]), Some((100, 696, 1000, 600)));
    }

    #[test]
    fn a_window_taller_than_the_screen_shrinks_even_with_its_buttons_showing() {
        // Title bar at the top, but the bottom 32 px behind the taskbar.
        assert_eq!(on_screen_spot((100, 0, 1000, 760), &[LAPTOP]), Some((100, 0, 1000, 728)));
    }

    #[test]
    fn a_second_screen_to_the_side_is_fair_game() {
        assert_eq!(on_screen_spot((800, 100, 1000, 600), &[LAPTOP, RIGHT]), None);
        assert_eq!(on_screen_spot((2200, 100, 1000, 600), &[LAPTOP, RIGHT]), None);
    }

    #[test]
    fn past_the_last_screen_it_comes_back_to_that_one() {
        assert_eq!(on_screen_spot((2500, 100, 1000, 600), &[LAPTOP, RIGHT]), Some((2286, 100, 1000, 600)));
    }
}
