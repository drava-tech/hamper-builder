//! Asked before a shortcut changes screen (shortcuts.rs): a screen with unsaved
//! work can hold it (port of `unsaved-warning.ts`).

use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum LeaveTo {
    Back,
    Forward,
    Path(String),
}

type Guard = Rc<dyn Fn(&LeaveTo) -> bool>;

thread_local! {
    static GUARDS: RefCell<Vec<(u64, Guard)>> = const { RefCell::new(Vec::new()) };
    static NEXT: RefCell<u64> = const { RefCell::new(0) };
}

/// True when no screen objects to leaving. Every guard is asked, as every
/// listener of a cancelable event would be.
pub fn may_leave(to: &LeaveTo) -> bool {
    let guards: Vec<Guard> = GUARDS.with(|g| g.borrow().iter().map(|(_, f)| f.clone()).collect());
    let mut ok = true;
    for f in &guards {
        ok &= f(to);
    }
    ok
}

/// While the calling component lives, `allow` decides whether a shortcut may
/// leave its screen: false holds it there.
pub fn guard(allow: impl Fn(&LeaveTo) -> bool + 'static) {
    let id = NEXT.with(|n| {
        *n.borrow_mut() += 1;
        *n.borrow()
    });
    GUARDS.with(|g| g.borrow_mut().push((id, Rc::new(allow))));
    on_cleanup(move || GUARDS.with(|g| g.borrow_mut().retain(|(i, _)| *i != id)));
}

/// While `dirty`: confirm before a shortcut leaves the screen.
pub fn warn_unsaved(dirty: impl Fn() -> bool + 'static) {
    guard(move |_| {
        !dirty() || window().confirm_with_message("Leave without saving? Your changes will be lost.").unwrap_or(false)
    });
}

/// Where a screen with unsaved work was asked to go: `None` is back.
pub type Leaving = Option<String>;

/// An edit screen's way out while it has unsaved work: every in-app link, the
/// Back button and the back/forward shortcuts ask first (see [`hold_unsaved`]).
#[derive(Clone, Copy)]
pub struct Unsaved {
    /// Set while the "Save changes?" question is open.
    pub leaving: RwSignal<Option<Leaving>>,
    dirty: Signal<bool>,
    go: StoredValue<Box<dyn Fn(Leaving)>, LocalStorage>,
}

impl Unsaved {
    /// Back, or the question first when there is unsaved work.
    pub fn back(self) {
        if self.dirty.get_untracked() { self.leaving.set(Some(None)) } else { self.go(None) }
    }

    /// Goes there without asking: back is the previous screen, or `fallback`
    /// when the app opened here.
    pub fn go(self, to: Leaving) {
        self.leaving.set(None);
        self.go.with_value(|g| g(to));
    }
}

/// While the calling component lives and `dirty` is true, leaving asks first:
/// a click on any in-app link (caught before the router's own handler) or a
/// back shortcut opens the question in `leaving`; forward is held until saved.
pub fn hold_unsaved(dirty: Signal<bool>, fallback: String) -> Unsaved {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::prelude::Closure;

    let navigate = leptos_router::hooks::use_navigate();
    let leaving = RwSignal::new(None::<Leaving>);
    let go: Box<dyn Fn(Leaving)> = Box::new(move |to| match to {
        Some(path) => navigate(&path, Default::default()),
        None => {
            let h = window().history().ok();
            match h.filter(|h| h.length().unwrap_or(0) > 1) {
                Some(h) => {
                    let _ = h.back();
                }
                None => navigate(&fallback, Default::default()),
            }
        }
    });

    let listener = Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |e: web_sys::MouseEvent| {
        if !dirty.get_untracked() || e.button() != 0 || e.meta_key() || e.ctrl_key() || e.shift_key() || e.alt_key() {
            return;
        }
        let anchor = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest("a[href]").ok().flatten());
        let Some(a) = anchor.and_then(|a| a.dyn_into::<web_sys::HtmlAnchorElement>().ok()) else { return };
        if !a.target().is_empty() || a.has_attribute("download") {
            return;
        }
        let here = window().location();
        if a.origin() != here.origin().unwrap_or_default() || a.pathname() == here.pathname().unwrap_or_default() {
            return;
        }
        e.prevent_default();
        e.stop_propagation();
        leaving.set(Some(Some(format!("{}{}{}", a.pathname(), a.search(), a.hash()))));
    });
    let _ = document().add_event_listener_with_callback_and_bool("click", listener.as_ref().unchecked_ref(), true);
    let listener = StoredValue::new_local(listener);
    on_cleanup(move || {
        listener.with_value(|l| {
            let _ = document().remove_event_listener_with_callback_and_bool("click", l.as_ref().unchecked_ref(), true);
        });
    });

    guard(move |to| {
        if !dirty.get_untracked() {
            return true;
        }
        match to {
            LeaveTo::Back => leaving.set(Some(None)),
            LeaveTo::Path(p) => leaving.set(Some(Some(p.clone()))),
            LeaveTo::Forward => {}
        }
        false
    });

    Unsaved { leaving, dirty, go: StoredValue::new_local(go) }
}

/// "← Back" at the top of an edit screen.
#[component]
pub fn BackButton(unsaved: Unsaved) -> impl IntoView {
    view! {
        <button
            type="button"
            on:click=move |_| unsaved.back()
            class="inline-flex items-center gap-1 text-sm font-medium text-(--color-muted) hover:text-(--color-brand)"
        >
            <span aria-hidden="true">"←"</span>
            " Back"
        </button>
    }
}

/// "Save changes?" before leaving: Cancel stays, Don't save leaves, Save saves
/// (and the screen leaves once it has). `what` names it: "This product".
#[component]
pub fn LeaveDialog(
    what: &'static str,
    #[prop(into)] busy: Signal<bool>,
    #[prop(into)] error: Signal<Option<String>>,
    on_save: impl Fn() + 'static,
    on_discard: impl Fn() + 'static,
    on_cancel: impl Fn() + Copy + 'static,
) -> impl IntoView {
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    Effect::new(move |_| {
        if let Some(d) = dialog.get() {
            let _ = d.show_modal();
        }
    });
    view! {
        <dialog node_ref=dialog on:close=move |_| on_cancel() aria-labelledby="leave-title"
            class="m-auto w-[min(92vw,26rem)] rounded-xl bg-white p-5 shadow-2xl backdrop:bg-black/50">
            <h2 id="leave-title" class="text-base font-semibold">"Save changes?"</h2>
            <p class="mt-2 text-sm text-(--color-muted)">{format!("{what} has changes that haven't been saved.")}</p>
            {move || error.get().map(|e| view! { <p role="alert" class="mt-3 rounded-lg border border-red-200 bg-red-50 p-2.5 text-sm text-red-700">{e}</p> })}
            <div class="mt-5 flex justify-end gap-2">
                <button type="button" class="btn-secondary" disabled=busy on:click=move |_| if let Some(d) = dialog.get() { d.close() }>"Cancel"</button>
                <button type="button" class="btn-secondary" disabled=busy on:click=move |_| on_discard()>"Don't save"</button>
                <button type="button" class="btn-primary" disabled=busy on:click=move |_| on_save()>{move || if busy.get() { "Saving…" } else { "Save" }}</button>
            </div>
        </dialog>
    }
}
