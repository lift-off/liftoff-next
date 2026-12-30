//! Liftoff for the apps on phones and tablets. UniFFI turns this crate into Swift code, and later
//! into Kotlin code.
//!
//! An app keeps the inputs of a model as plain values. Every call takes them and returns results,
//! so that undo and saving are simple for the app.

mod airfoil_page;
mod airfoils;
mod model;
mod old_liftoff;
mod remote;

pub use airfoil_page::PageAnswer;
pub use airfoils::{Airfoils, OutlinePoint};
pub use model::{
    Calculation, Corner, FileError, ImportedShape, ModelInputs, OpenModel, Solid, SolidFace,
    SolidPart, exported_shape, inserted_break, sample_models, solid_of, wingspan_mm,
    with_aspect_ratio, with_chord, with_panel_break, with_position, with_sweep_offset,
    with_wingspan, without_panel_break,
};
pub use old_liftoff::OldLiftoffImport;

uniffi::setup_scaffolding!();
