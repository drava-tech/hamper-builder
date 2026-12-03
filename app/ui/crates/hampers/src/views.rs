//! This crate's screens as `AnyView`s, for the router in app/ui. Building the
//! view here rather than there keeps its rendering code in this crate, so
//! app/ui doesn't recompile it every time and a change to one screen only
//! rebuilds that screen's crate.

use crate::pages::hampers;
use leptos::prelude::*;

pub fn hampers() -> AnyView {
    view! { <hampers::Hampers /> }.into_any()
}

pub fn new_hamper() -> AnyView {
    view! { <hampers::NewHamper /> }.into_any()
}

pub fn edit_hamper() -> AnyView {
    view! { <hampers::EditHamper /> }.into_any()
}

pub fn hamper_image() -> AnyView {
    view! { <hampers::HamperImage /> }.into_any()
}

pub fn hamper_view() -> AnyView {
    view! { <hampers::HamperView /> }.into_any()
}
