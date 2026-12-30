//! What Liftoff does with a model, in the same way for every app and the command line. No dialogs
//! and no user interface.

pub mod airfoil_page;
pub mod calculation;
pub mod model_files;
pub mod old_liftoff;
pub mod panel_break;
pub mod plan;
pub mod samples;
pub mod solid;
pub mod spar_build;
pub mod suggestions;
pub mod sweep;
pub mod test_flight;
#[cfg(test)]
mod test_support;
pub mod wind_tunnel;
pub mod wing_designer;
pub mod wing_shape;
