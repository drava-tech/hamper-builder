//! Presentations: decks, slides and printing.

// The shared modules, imported at the root so `crate::db` and the like read
// as they did when the whole UI was one crate.
use lattice_ui_kit::{components, data, db, kit, leave, tauri};
use lattice_ui_studio::studio;

pub mod pages;
pub mod views;
