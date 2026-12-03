//! Admin tools: workbook import, price refresh and the product and rate sheets.

// The shared modules, imported at the root so `crate::db` and the like read
// as they did when the whole UI was one crate.
use lattice_ui_kit::{components, data, db, kit, tauri};

pub mod pages;
pub mod views;
