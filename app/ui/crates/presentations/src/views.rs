//! This crate's screens as `AnyView`s, for the router in app/ui. Building the
//! view here rather than there keeps its rendering code in this crate, so
//! app/ui doesn't recompile it every time and a change to one screen only
//! rebuilds that screen's crate.

use crate::pages::presentations;
use leptos::prelude::*;

pub fn presentations() -> AnyView {
    view! { <presentations::Presentations /> }.into_any()
}

pub fn new_presentation() -> AnyView {
    view! { <presentations::NewPresentation /> }.into_any()
}

pub fn print_deck() -> AnyView {
    view! { <presentations::PrintDeck /> }.into_any()
}

pub fn slide_editor() -> AnyView {
    view! { <presentations::SlideEditor /> }.into_any()
}

pub fn deck_overview() -> AnyView {
    view! { <presentations::DeckOverview /> }.into_any()
}
