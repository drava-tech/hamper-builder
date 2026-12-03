//! This crate's screens as `AnyView`s, for the router in app/ui. Building the
//! view here rather than there keeps its rendering code in this crate, so
//! app/ui doesn't recompile it every time and a change to one screen only
//! rebuilds that screen's crate.

use crate::pages::{bin, dashboard, landing, login, reset};
use lattice_core::records::Profile;
use leptos::prelude::*;

pub fn login() -> AnyView {
    view! { <login::Login /> }.into_any()
}

pub fn reset_password() -> AnyView {
    view! { <reset::ResetPassword /> }.into_any()
}

pub fn landing() -> AnyView {
    view! { <landing::Landing /> }.into_any()
}

pub fn dashboard(profile: Profile) -> AnyView {
    view! { <dashboard::Dashboard profile /> }.into_any()
}

pub fn bin() -> AnyView {
    view! { <bin::Bin /> }.into_any()
}
