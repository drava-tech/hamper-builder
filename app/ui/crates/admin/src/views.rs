//! This crate's screens as `AnyView`s, for the router in app/ui. Building the
//! view here rather than there keeps its rendering code in this crate, so
//! app/ui doesn't recompile it every time and a change to one screen only
//! rebuilds that screen's crate.

use crate::pages::admin;
use leptos::prelude::*;

pub fn rate_sheet() -> AnyView {
    view! { <admin::RateSheetPage /> }.into_any()
}

pub fn import_workbook() -> AnyView {
    view! { <admin::ImportWorkbook /> }.into_any()
}

pub fn refresh_prices() -> AnyView {
    view! { <admin::RefreshPrices /> }.into_any()
}

pub fn products_export() -> AnyView {
    view! { <admin::ProductsExport /> }.into_any()
}

pub fn product_sheet() -> AnyView {
    view! { <admin::ProductSheetPage /> }.into_any()
}
