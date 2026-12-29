//! Changes of the whole wing, as in the quick design.

use liftoff_adapters::liftoff_file::{Section, Variant};

use crate::sweep::{fill_missing_offsets, remove_filled_offsets};

/// `variant` comes from a file, so its wing has at least two sections.
pub fn wingspan_mm(variant: &Variant) -> f64 {
    2.0 * variant.wing.sections.last().map_or(0.0, |s| s.position_mm)
}

fn aspect_ratio(variant: &Variant) -> f64 {
    let panels = variant.wing.sections.windows(2);
    let area_mm2: f64 = panels
        .map(|p| (p[1].position_mm - p[0].position_mm) * (p[0].chord_mm + p[1].chord_mm))
        .sum();
    wingspan_mm(variant).powi(2) / area_mm2
}

/// The whole wing grows or shrinks and keeps its shape. All lengths are whole millimeters.
pub fn with_wingspan(mut variant: Variant, value_mm: f64) -> Variant {
    let factor = value_mm / wingspan_mm(&variant);
    for section in &mut variant.wing.sections {
        section.position_mm = (section.position_mm * factor).round();
        scale_chord(section, factor);
    }
    if let Some(tip) = variant.wing.sections.last_mut() {
        tip.position_mm = value_mm / 2.0;
    }
    variant
}

/// Only the chords change, and with them the sweep.
pub fn with_aspect_ratio(mut variant: Variant, value: f64) -> Variant {
    let factor = aspect_ratio(&variant) / value;
    for section in &mut variant.wing.sections {
        scale_chord(section, factor);
    }
    variant
}

/// If the user entered a sweep offset, all leading edges stay where they are. Otherwise the
/// quarter-chord line stays straight.
pub fn with_chord(mut variant: Variant, section: usize, chord_mm: f64) -> Variant {
    if has_entered_sweep(&variant) {
        enter_missing_offsets(&mut variant);
    }
    if let Some(section) = variant.wing.sections.get_mut(section) {
        section.chord_mm = chord_mm;
    }
    variant
}

fn scale_chord(section: &mut Section, factor: f64) {
    section.chord_mm = (section.chord_mm * factor).round();
    let offset = section.sweep_offset_mm;
    section.sweep_offset_mm = offset.map(|mm| (mm * factor).round());
}

fn has_entered_sweep(variant: &Variant) -> bool {
    let outer = variant.wing.sections.iter().skip(1);
    outer.into_iter().any(|s| s.sweep_offset_mm.is_some())
}

fn enter_missing_offsets(variant: &mut Variant) {
    let mut filled = variant.clone();
    remove_filled_offsets(&mut filled);
    fill_missing_offsets(&mut filled);
    let offsets = filled.wing.sections.iter().map(|s| s.sweep_offset_mm);
    for (section, offset) in variant.wing.sections.iter_mut().zip(offsets) {
        section.sweep_offset_mm = offset;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples;

    fn rough() -> Variant {
        samples::new_variant("Test".to_owned(), None)
    }

    fn swept() -> Variant {
        let mut variant = rough();
        variant.wing.sections[2].sweep_offset_mm = Some(60.0);
        variant
    }

    fn chords(variant: &Variant) -> Vec<f64> {
        variant.wing.sections.iter().map(|s| s.chord_mm).collect()
    }

    #[test]
    fn a_new_wingspan_keeps_the_shape() {
        let before = swept();
        let after = with_wingspan(before.clone(), 5000.0);
        assert_eq!(wingspan_mm(&after), 5000.0);
        assert_eq!(after.wing.sections[1].position_mm, 1400.0);
        assert_eq!(chords(&after), [380.0, 344.0, 230.0]);
        assert_eq!(after.wing.sections[1].sweep_offset_mm, None);
        assert_eq!(after.wing.sections[2].sweep_offset_mm, Some(120.0));
        assert!((aspect_ratio(&after) - aspect_ratio(&before)).abs() < 0.01);
    }

    #[test]
    fn a_new_aspect_ratio_keeps_the_wingspan() {
        let before = rough();
        let after = with_aspect_ratio(before.clone(), 20.0);
        assert_eq!(wingspan_mm(&after), wingspan_mm(&before));
        assert!((aspect_ratio(&after) - 20.0).abs() < 0.1);
    }

    #[test]
    fn a_new_chord_moves_no_entered_leading_edge() {
        let mut filled = swept();
        fill_missing_offsets(&mut filled);
        let break_offset = filled.wing.sections[1].sweep_offset_mm;

        let after = with_chord(swept(), 1, 150.0);
        assert_eq!(chords(&after), [190.0, 150.0, 115.0]);
        assert_eq!(after.wing.sections[1].sweep_offset_mm, break_offset);
        assert!(after.wing.sections.iter().all(|s| s.unknown.is_empty()));
    }

    #[test]
    fn a_wing_without_sweep_keeps_a_straight_quarter_chord_line() {
        let after = with_chord(rough(), 1, 150.0);
        let offsets = after.wing.sections.iter().map(|s| s.sweep_offset_mm);
        assert!(offsets.into_iter().all(|offset| offset.is_none()));
    }
}
