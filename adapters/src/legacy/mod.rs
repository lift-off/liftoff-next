//! Import of the XML files of the old Liftoff: `.mdl` and `.airfoil`.

mod airfoil;
mod airfoil_name;
mod id;
mod model;
mod xml;

pub(crate) use airfoil::outline;
pub use airfoil::{CoordinateOrder, ImportedAirfoil, import_airfoil};
pub(crate) use airfoil_name::letters_and_digits;
pub use airfoil_name::{AirfoilNameMatch, find_airfoil_name};
pub use model::{ImportNote, ImportedModel, import_model};
pub use xml::ImportError;
pub(crate) use xml::decode;
