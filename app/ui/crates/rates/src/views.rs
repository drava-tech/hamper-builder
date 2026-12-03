//! This crate's screens as `AnyView`s, for the router in app/ui. Building the
//! view here rather than there keeps its rendering code in this crate, so
//! app/ui doesn't recompile it every time and a change to one screen only
//! rebuilds that screen's crate.

use crate::pages::rates;
use leptos::prelude::*;

pub fn rates_master() -> AnyView {
    view! { <rates::RatesMaster /> }.into_any()
}
