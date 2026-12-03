//! The rates master: material, hardware, finishing and machine rates.

// The shared modules, imported at the root so `crate::db` and the like read
// as they did when the whole UI was one crate.
use lattice_ui_kit::{components, data, db, kit};

pub mod pages;
pub mod views;
