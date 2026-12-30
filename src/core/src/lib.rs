//! Domain model and calculation of Liftoff.
//!
//! No UI, no file access, no network and no clock. `clippy.toml` in this
//! folder and the dependency check in CI enforce this.

pub mod airfoil;
pub mod airfoil_characteristics;
mod classic;
pub mod design;
pub mod error;
pub mod model;
pub mod neutral_point;
pub mod performance;
mod planform;
pub mod spar;
pub mod spar_build;
pub mod suggestion;
pub mod test_flight;
pub mod units;
pub mod v_tail;
