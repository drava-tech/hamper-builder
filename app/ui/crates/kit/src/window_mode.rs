//! Full screen or windowed, for this computer only. Changed from Settings →
//! Tools or with the key bound in Settings → Key bindings (F11 by default);
//! both read this one signal, so they always agree. The native side saves the
//! choice (app/src-tauri/src/window.rs).

use crate::tauri;
use lattice_core::api::ApiError;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::json;

#[derive(Clone, Copy)]
pub struct WindowMode {
    /// Some(true) is full screen; None until the app says which mode it's in.
    pub fullscreen: RwSignal<Option<bool>>,
}

impl WindowMode {
    pub fn provide() {
        let fullscreen = RwSignal::new(None);
        spawn_local(async move {
            if let Ok(v) = tauri::call::<bool>("window_mode_get").await {
                fullscreen.set(Some(v));
            }
        });
        provide_context(Self { fullscreen });
    }

    /// Switches the window and saves the choice.
    pub async fn set(self, fullscreen: bool) -> Result<(), ApiError> {
        let res = tauri::invoke::<_, ()>("window_mode_set", &json!({ "fullscreen": fullscreen })).await;
        match res {
            Ok(()) => self.fullscreen.set(Some(fullscreen)),
            // Lets a list showing the mode go back to the one still in use.
            Err(_) => self.fullscreen.notify(),
        }
        res
    }

    /// Full screen ↔ windowed (the key binding).
    pub fn toggle(self) {
        let next = !self.fullscreen.get_untracked().unwrap_or(true);
        spawn_local(async move {
            let _ = self.set(next).await;
        });
    }
}
