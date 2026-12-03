//! Full screen or windowed (Settings → Tools). A choice for this computer, not
//! the team, so it lives in a file in the app's data folder, not in Supabase.
//! The main window is built at startup in the saved mode, so it never flashes
//! full screen first.

use lattice_core::api::ApiError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, WebviewWindowBuilder};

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
    config.fullscreen = load(data_dir);
    WebviewWindowBuilder::from_config(app, &config)?.build()?;
    Ok(())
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
            let _ = w.center();
        }
    }
    Ok(())
}
