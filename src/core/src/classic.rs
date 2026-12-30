//! What the old Liftoff does with the wing before it calculates.

use crate::model::{Section, Variant};
use crate::units::Millimeters;

/// The old Liftoff shifts equal chords by this amount to avoid a division by zero.
const CHORD_SHIFT: Millimeters = Millimeters(0.1);

/// Root, one panel break and tip. The design calculation knows no more sections.
pub(crate) fn simplified_sections(variant: &Variant) -> [Section; 3] {
    let sections = &variant.wing.sections;
    let mut root = sections[0].clone();
    let mut tip = sections[sections.len() - 1].clone();
    let entered = variant
        .legacy_panel_break
        .map(|b| (b.position_mm, b.chord_mm))
        .or_else(|| {
            let first_break = sections[1..sections.len() - 1].first()?;
            Some((first_break.position_mm, first_break.chord_mm))
        });
    let break_chord = |root: &Section, tip: &Section| match entered {
        Some((_, chord)) => chord,
        None => (root.chord_mm + tip.chord_mm) / 2.0,
    };

    if break_chord(&root, &tip) == root.chord_mm {
        root.chord_mm = root.chord_mm + CHORD_SHIFT;
    }
    if break_chord(&root, &tip) == tip.chord_mm {
        tip.chord_mm = tip.chord_mm - CHORD_SHIFT;
    }
    let panel_break = Section {
        position_mm: entered.map_or(tip.position_mm / 2.0, |(position, _)| position),
        chord_mm: break_chord(&root, &tip),
        ..Section::default()
    };
    [root, panel_break, tip]
}

/// All sections with the shifted chords. A panel break without sweep offset was not part of the
/// old wing geometry.
pub(crate) fn geometry_sections(variant: &Variant) -> Vec<Section> {
    let [root, _, tip] = simplified_sections(variant);
    let sections = &variant.wing.sections;
    let breaks = sections[1..sections.len() - 1]
        .iter()
        .filter(|s| s.sweep_offset_mm.is_some())
        .cloned();
    std::iter::once(root).chain(breaks).chain([tip]).collect()
}
