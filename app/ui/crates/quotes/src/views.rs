//! This crate's screens as `AnyView`s, for the router in app/ui. Building the
//! view here rather than there keeps its rendering code in this crate, so
//! app/ui doesn't recompile it every time and a change to one screen only
//! rebuilds that screen's crate.

use crate::pages::{clients, quotes};
use leptos::prelude::*;

pub fn quotes() -> AnyView {
    view! { <quotes::Quotes /> }.into_any()
}

pub fn new_quote() -> AnyView {
    view! { <quotes::NewQuote /> }.into_any()
}

pub fn print_quote() -> AnyView {
    view! { <quotes::PrintQuote /> }.into_any()
}

pub fn quote_page() -> AnyView {
    view! { <quotes::QuotePage /> }.into_any()
}

pub fn clients() -> AnyView {
    view! { <clients::Clients /> }.into_any()
}
