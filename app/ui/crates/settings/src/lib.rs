//! Settings, including key bindings.

// The shared modules, imported at the root so `crate::db` and the like read
// as they did when the whole UI was one crate.
use lattice_ui_kit::{components, data, db, kit, release, shortcuts, updates, window_mode};

pub mod pages;
pub mod views;
