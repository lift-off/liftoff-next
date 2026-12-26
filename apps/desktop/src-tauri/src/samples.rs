use liftoff_adapters::liftoff_file::{self, AirfoilFile, LiftoffFile, ModelFile, Section, Variant};
use serde::Serialize;

#[derive(Serialize)]
pub struct SampleModel {
    pub name: String,
    pub variant: Variant,
}

/// The first variant of each embedded sample model.
///
/// They use JX airfoils, because there is no permission yet to ship the original ones.
pub fn models() -> Vec<SampleModel> {
    [
        include_str!("../samples/quasar-e.liftoff"),
        include_str!("../samples/asw-15b.liftoff"),
        include_str!("../samples/nimbus-4.liftoff"),
    ]
    .into_iter()
    .map(|content| {
        let ModelFile {
            name, mut variants, ..
        } = read_model(content);
        let mut variant = variants.swap_remove(0);
        fill_sweep_offsets(&mut variant.wing.sections);
        if let Some(tail) = &mut variant.horizontal_tail {
            fill_sweep_offsets(&mut tail.sections);
        }
        SampleModel { name, variant }
    })
    .collect()
}

/// The airfoils of the sample models.
pub fn airfoils() -> Vec<AirfoilFile> {
    [
        include_str!("../../../../data/airfoils/jx/JX-GT3/JX-GT3-100.liftoff"),
        include_str!("../../../../data/airfoils/jx/JX-ST/JX-ST-150.liftoff"),
    ]
    .into_iter()
    .map(|content| match liftoff_file::read(content.as_bytes()) {
        Ok(LiftoffFile::Airfoil(file)) => file,
        other => panic!("embedded airfoil is broken: {other:?}"),
    })
    .collect()
}

fn read_model(content: &str) -> ModelFile {
    match liftoff_file::read(content.as_bytes()) {
        Ok(LiftoffFile::Model(file)) => *file,
        other => panic!("embedded sample model is broken: {other:?}"),
    }
}

/// The editor shows a number for every section. A missing offset means a straight quarter-chord
/// line.
fn fill_sweep_offsets(sections: &mut [Section]) {
    let root_chord_mm = sections[0].chord_mm;
    for section in sections {
        section
            .sweep_offset_mm
            .get_or_insert((root_chord_mm - section.chord_mm) / 4.0);
    }
}
