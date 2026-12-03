//! The slide studio: the editor, panels and renderer behind presentations and hamper images.

// The shared modules, imported at the root so `crate::db` and the like read
// as they did when the whole UI was one crate.
use lattice_ui_kit::{db, kit, leave, photos, tauri};

pub mod studio;
