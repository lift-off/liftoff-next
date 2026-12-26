//! File formats, storage and export. Everything here depends on the core, never the other way round.

pub mod airfoil_library;
pub mod dat;
pub mod legacy;
pub mod liftoff_file;

const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";
