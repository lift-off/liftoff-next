use std::path::Path;
use std::sync::LazyLock;

use liftoff_adapters::airfoil_library::AirfoilLibrary;
use liftoff_adapters::liftoff_file::{ModelFile, Variant};
use liftoff_core::airfoil_characteristics::AirfoilCharacteristicsByName;
use liftoff_core::model::CalculationMode;

use crate::model_files::characteristics;

/// The airfoils that the app ships.
pub fn library() -> &'static AirfoilLibrary {
    static LIBRARY: LazyLock<AirfoilLibrary> = LazyLock::new(|| {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/airfoils");
        AirfoilLibrary::open(&[&folder]).unwrap()
    });
    &LIBRARY
}

/// The first variant with its airfoils.
pub fn first_variant(
    mut file: ModelFile,
    mode: CalculationMode,
) -> (Variant, AirfoilCharacteristicsByName) {
    let airfoils = characteristics(&file, &file.variants[0], library(), mode);
    let mut variant = file.variants.swap_remove(0);
    crate::sweep::fill_missing_offsets(&mut variant);
    (variant, airfoils)
}
