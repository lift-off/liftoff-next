//! Domain model and calculation of Liftoff.
//!
//! No UI, no file access, no network and no clock. `clippy.toml` in this
//! folder and the dependency check in CI enforce this.

pub mod airfoil;
pub mod model;
pub mod units;
