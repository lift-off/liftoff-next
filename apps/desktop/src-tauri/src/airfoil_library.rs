use std::collections::BTreeMap;
use std::sync::LazyLock;

use liftoff_adapters::liftoff_file::{self, Airfoil, LiftoffFile};

const FILES: &[&str] = &include!(concat!(env!("OUT_DIR"), "/airfoil_library.rs"));

/// The airfoils that ship with the app, by name.
pub static AIRFOIL_LIBRARY: LazyLock<BTreeMap<String, Airfoil>> = LazyLock::new(|| {
    FILES
        .iter()
        .map(|content| match liftoff_file::read(content.as_bytes()) {
            Ok(LiftoffFile::Airfoil(file)) => (file.name, file.airfoil),
            other => panic!("embedded airfoil is broken: {other:?}"),
        })
        .collect()
});

#[cfg(test)]
mod tests {
    use super::*;
    use liftoff_core::airfoil_characteristics::AirfoilCharacteristics;
    use liftoff_core::model::CalculationMode;

    #[test]
    fn every_airfoil_is_usable() {
        assert!(!AIRFOIL_LIBRARY.is_empty());
        for (name, airfoil) in &*AIRFOIL_LIBRARY {
            let result = AirfoilCharacteristics::new(&airfoil.to_domain(), CalculationMode::Modern);
            assert!(result.is_ok(), "{name}");
        }
    }
}
