//! Import of the files of the old Liftoff: `.mdl` and `.airfoil`, and the older `.koo`, `.plr` and
//! `.pef`.

mod airfoil;
mod airfoil_name;
mod id;
mod model;
mod text_files;
mod xml;

pub(crate) use airfoil::outline;
pub use airfoil::{CoordinateOrder, ImportedAirfoil, import_airfoil};
pub(crate) use airfoil_name::letters_and_digits;
pub use airfoil_name::{AirfoilNameMatch, find_airfoil_name};
pub use model::{ImportNote, ImportedModel, import_model};
pub use text_files::{KooAirfoil, export_koo, import_koo, import_pef, import_plr};
pub use xml::ImportError;
pub(crate) use xml::{decode, number};
