//! Sign-in, password reset, the landing page, the dashboard and the Recycle Bin.

// The shared modules, imported at the root so `crate::db` and the like read
// as they did when the whole UI was one crate.
use lattice_ui_kit::{components, db, exit, kit, state, tauri};

pub mod pages;
pub mod views;
