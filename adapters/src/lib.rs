//! File formats, storage and export. Everything here depends on the core, never the other way round.

pub mod airfoil_library;
pub mod dat;
mod ini;
pub mod legacy;
pub mod liftoff_file;
pub mod wing_designer;

const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";
