//! This crate's screens as `AnyView`s, for the router in app/ui. Building the
//! view here rather than there keeps its rendering code in this crate, so
//! app/ui doesn't recompile it every time and a change to one screen only
//! rebuilds that screen's crate.

use crate::pages::{calculator, history, product, products};
use leptos::prelude::*;

pub fn products() -> AnyView {
    view! { <products::Products /> }.into_any()
}

pub fn new_product() -> AnyView {
    view! { <calculator::NewProduct /> }.into_any()
}

pub fn product_history() -> AnyView {
    view! { <history::ProductHistoryPage /> }.into_any()
}

pub fn product_view() -> AnyView {
    view! { <product::ProductView /> }.into_any()
}

pub fn costing_history() -> AnyView {
    view! { <history::CostingHistory /> }.into_any()
}

pub fn product_costing() -> AnyView {
    view! { <calculator::ProductCostingPage /> }.into_any()
}
