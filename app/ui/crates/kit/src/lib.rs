//! The parts of the UI every screen shares: the bridge to the native side, app
//! state, the local cache, the component kit, shortcuts and updates.

pub mod components;
pub mod data;
pub mod db;
pub mod exit;
pub mod kit;
pub mod leave;
pub mod list_position;
pub mod photos;
pub mod realtime;
pub mod release;
pub mod shortcuts;
pub mod state;
pub mod tauri;
pub mod undo;
pub mod updates;
pub mod window_mode;

use leptos::prelude::*;

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <div class="card p-10 text-center">
            <p class="font-medium">"Page not found"</p>
            <leptos_router::components::A href="/dashboard" attr:class="btn-secondary mt-3">"Back to the dashboard"</leptos_router::components::A>
        </div>
    }
}
pub mod views;
