//! Lattice Lane UI, compiled to WASM and shown in the app's webview.

// The screens live in their own crates (app/ui/crates), one per area, so a
// release only recompiles the ones that changed. Each hands over its screens
// as ready-built views (its `views` module), which keeps their rendering code
// out of this crate.
use lattice_core::api::{ApiError, SessionInfo};
use lattice_ui_admin::views as admin;
use lattice_ui_costing::views as costing;
use lattice_ui_hampers::views as hampers;
use lattice_ui_home::views as home;
use lattice_ui_kit::views as kit;
use lattice_ui_kit::{realtime, shortcuts, state, tauri, updates, window_mode};
use lattice_ui_presentations::views as presentations;
use lattice_ui_quotes::views as quotes;
use lattice_ui_rates::views as rates;
use lattice_ui_settings::views as settings;
use leptos::prelude::*;
use leptos_router::components::{Redirect, Route, Router, Routes};
use leptos_router::path;
use state::{Freshness, Phase};

#[component]
fn App() -> impl IntoView {
    let auth = state::provide_app_state();
    auth.reload();
    updates::Updates::provide();
    window_mode::WindowMode::provide();

    // A reset link opened the app and signed in (or failed): re-read the session.
    tauri::listen::<Result<(), ApiError>>("session-changed", move |result| {
        if let Err(e) = result {
            auth.notice.set(Some(e.to_string()));
        }
        auth.reload();
    });

    // Coming back to the window refreshes whatever is on screen.
    let tick = expect_context::<Freshness>().0;
    let _focus = window_event_listener(leptos::ev::focus, move |_| tick.update(|n| *n += 1));

    view! {
        {kit::update_prompt()}
        <Router>
            {move || match auth.phase.get() {
                Phase::Loading => view! { <div class="min-h-screen bg-black"></div> }.into_any(),
                Phase::SignedOut => home::login(),
                Phase::Recovering => home::reset_password(),
                Phase::SignedIn(info) => view! { <Shell info /> }.into_any(),
            }}
        </Router>
    }
}

#[component]
fn Shell(info: SessionInfo) -> impl IntoView {
    let profile = info.profile.unwrap_or_default();
    let dash = profile.clone();
    shortcuts::KeyBindings::provide();
    realtime::start(profile.id.clone());
    view! {
        {kit::shortcuts()}
        {kit::nav(profile)}
        {kit::offline_banner()}
        <main id="top" class="mx-auto w-full max-w-350 flex-1 px-4 py-6">
            <Routes fallback=kit::not_found>
                <Route path=path!("/") view=home::landing />
                <Route path=path!("/dashboard") view=move || home::dashboard(dash.clone()) />
                <Route path=path!("/hampers") view=hampers::hampers />
                <Route path=path!("/hampers/new") view=hampers::new_hamper />
                <Route path=path!("/hampers/:code/edit") view=hampers::edit_hamper />
                <Route path=path!("/hampers/:code/image") view=hampers::hamper_image />
                <Route path=path!("/hampers/:code") view=hampers::hamper_view />
                <Route path=path!("/quotes") view=quotes::quotes />
                <Route path=path!("/quotes/new") view=quotes::new_quote />
                <Route path=path!("/quotes/:doc/print") view=quotes::print_quote />
                <Route path=path!("/quotes/:doc") view=quotes::quote_page />
                <Route path=path!("/clients") view=quotes::clients />
                <Route path=path!("/products") view=costing::products />
                <Route path=path!("/products/new") view=costing::new_product />
                <Route path=path!("/products/history") view=costing::product_history />
                <Route path=path!("/products/*code") view=costing::product_view />
                <Route path=path!("/cost-calculator") view=|| view! { <Redirect path="/products/new" /> } />
                <Route path=path!("/cost-calculator/master") view=rates::rates_master />
                <Route path=path!("/cost-calculator/master/excel/:mode") view=admin::rate_sheet />
                <Route path=path!("/cost-calculator/history/*code") view=costing::costing_history />
                <Route path=path!("/cost-calculator/*code") view=costing::product_costing />
                <Route path=path!("/presentations") view=presentations::presentations />
                <Route path=path!("/presentations/new") view=presentations::new_presentation />
                <Route path=path!("/presentations/:id/print") view=presentations::print_deck />
                <Route path=path!("/presentations/:id/slides/:slide") view=presentations::slide_editor />
                <Route path=path!("/presentations/:id") view=presentations::deck_overview />
                <Route path=path!("/settings") view=settings::settings />
                <Route path=path!("/admin/import") view=admin::import_workbook />
                <Route path=path!("/admin/refresh-prices") view=admin::refresh_prices />
                <Route path=path!("/admin/products/export") view=admin::products_export />
                <Route path=path!("/admin/products/:mode") view=admin::product_sheet />
                <Route path=path!("/bin") view=home::bin />
            </Routes>
        </main>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
