//! This crate's screens as `AnyView`s, for the router in app/ui. Building the
//! view here rather than there keeps its rendering code in this crate, so
//! app/ui doesn't recompile it every time and a change to one screen only
//! rebuilds that screen's crate.

use crate::{components, shortcuts, updates};
use lattice_core::records::Profile;
use leptos::prelude::*;

pub fn nav(profile: Profile) -> AnyView {
    view! { <components::Nav profile /> }.into_any()
}

pub fn offline_banner() -> AnyView {
    view! { <components::OfflineBanner /> }.into_any()
}

pub fn update_prompt() -> AnyView {
    view! { <updates::UpdatePrompt /> }.into_any()
}

pub fn shortcuts() -> AnyView {
    view! { <shortcuts::Shortcuts /> }.into_any()
}

pub fn not_found() -> AnyView {
    view! { <crate::NotFound /> }.into_any()
}
