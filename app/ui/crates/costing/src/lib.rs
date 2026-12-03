//! Products and their costing: the cost calculator, product pages, product list and history.

// The shared modules, imported at the root so `crate::db` and the like read
// as they did when the whole UI was one crate.
use lattice_ui_kit::{components, data, db, kit, leave, list_position, photos, state};

pub mod pages;
pub mod views;
