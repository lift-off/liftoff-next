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

/// Moves a section along the span. The sweep follows the same rule as in [`with_chord`].
pub fn with_position(mut variant: Variant, section: usize, position_mm: f64) -> Variant {
    if has_entered_sweep(&variant) {
        enter_missing_offsets(&mut variant);
    }
    if let Some(section) = variant.wing.sections.get_mut(section) {
        section.position_mm = position_mm;
    }
    variant
}

/// All other leading edges stay where they are.
pub fn with_sweep_offset(mut variant: Variant, section: usize, offset_mm: f64) -> Variant {
    enter_missing_offsets(&mut variant);
    if let Some(section) = variant.wing.sections.get_mut(section) {
        section.sweep_offset_mm = Some(offset_mm);
    }
    variant
}

/// Adds a panel break in the middle of the widest panel. The outline stays the same.
pub fn with_panel_break(mut variant: Variant) -> Variant {
    let is_swept = has_entered_sweep(&variant);
    if is_swept {
        enter_missing_offsets(&mut variant);
    }
    let sections = &mut variant.wing.sections;
    let width = |i: &usize| sections[i + 1].position_mm - sections[*i].position_mm;
    let widest = (0..sections.len() - 1).max_by(|a, b| width(a).total_cmp(&width(b)));
    let Some(inner) = widest else {
        return variant;
    };
    let (from, to) = (&sections[inner], &sections[inner + 1]);
    let position_mm = f64::midpoint(from.position_mm, to.position_mm).round();
    let share = (position_mm - from.position_mm) / (to.position_mm - from.position_mm);
    let between = |a: f64, b: f64| (a + (b - a) * share).round();
    let panel_break = Section {
        position_mm,
        chord_mm: between(from.chord_mm, to.chord_mm),
        sweep_offset_mm: match (from.sweep_offset_mm, to.sweep_offset_mm) {
            (Some(a), Some(b)) if is_swept => Some(between(a, b)),
            _ => None,
        },
        ..Section::default()
    };
    sections.insert(inner + 1, panel_break);
    variant
}

/// Root and tip always stay.
pub fn without_panel_break(mut variant: Variant, section: usize) -> Variant {
    if has_entered_sweep(&variant) {
        enter_missing_offsets(&mut variant);
    }
    if section > 0 && section + 1 < variant.wing.sections.len() {
        variant.wing.sections.remove(section);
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

    #[test]
    fn a_moved_section_keeps_entered_leading_edges() {
        let after = with_position(swept(), 1, 600.0);
        assert_eq!(after.wing.sections[1].position_mm, 600.0);
        assert_eq!(after.wing.sections[2].sweep_offset_mm, Some(60.0));
        assert!(after.wing.sections[1].sweep_offset_mm.is_some());
        let rough = with_position(rough(), 1, 600.0);
        assert_eq!(rough.wing.sections[1].sweep_offset_mm, None);
    }

    #[test]
    fn a_new_sweep_offset_moves_only_its_section() {
        let after = with_sweep_offset(rough(), 1, 33.0);
        let offsets: Vec<_> = after
            .wing
            .sections
            .iter()
            .map(|s| s.sweep_offset_mm)
            .collect();
        assert_eq!(
            offsets,
            [Some(0.0), Some(33.0), Some((190.0 - 115.0) / 4.0)]
        );
    }

    #[test]
    fn a_panel_break_comes_and_goes_without_a_new_shape() {
        for before in [rough(), swept()] {
            let count = before.wing.sections.len();
            let more = with_panel_break(before.clone());
            assert_eq!(more.wing.sections.len(), count + 1);
            assert!(more.wing.sections.is_sorted_by_key(|s| s.position_mm));
            let added = (1..count).find(|&i| {
                before
                    .wing
                    .sections
                    .iter()
                    .all(|s| s.position_mm != more.wing.sections[i].position_mm)
            });
            let less = without_panel_break(more, added.unwrap());
            assert_eq!(chords(&less), chords(&before));
        }
        let wing = rough();
        assert_eq!(without_panel_break(wing.clone(), 0), wing);
        assert_eq!(without_panel_break(wing.clone(), 2), wing);
    }
}
