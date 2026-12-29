//! The editor draws every section, so it needs a sweep offset for each. In a file the offset may
//! be missing. Filled offsets carry a mark, so that an unchanged model is saved as it was.

use liftoff_adapters::liftoff_file::{Section, Variant};

/// The UI removes the mark when the shape changes.
const DERIVED_MARK: &str = "isSweepOffsetDerived";

pub fn fill_missing_offsets(variant: &mut Variant) {
    for_each_surface(variant, fill);
}

pub fn remove_filled_offsets(variant: &mut Variant) {
    for_each_surface(variant, |sections| {
        for section in sections {
            if section.unknown.shift_remove(DERIVED_MARK).is_some() {
                section.sweep_offset_mm = None;
            }
        }
    });
}

/// Like [`fill_missing_offsets`], but the offsets stay as if the user had entered them.
pub fn enter_missing_offsets(variant: &mut Variant) {
    fill_missing_offsets(variant);
    for_each_surface(variant, |sections| {
        for section in sections {
            section.unknown.shift_remove(DERIVED_MARK);
        }
    });
}

fn for_each_surface(variant: &mut Variant, change: impl Fn(&mut [Section])) {
    change(&mut variant.wing.sections);
    if let Some(tail) = &mut variant.horizontal_tail {
        change(&mut tail.sections);
    }
}

/// Same rule as in the core: the quarter-chord line is straight between the known sections and
/// keeps its last value beyond them.
fn fill(sections: &mut [Section]) {
    let quarter_chord = |s: &Section| Some((s.position_mm, s.sweep_offset_mm? + s.chord_mm / 4.0));
    let mut known = vec![(0.0, sections[0].chord_mm / 4.0)];
    known.extend(sections[1..].iter().filter_map(quarter_chord));

    for (index, section) in sections.iter_mut().enumerate() {
        if section.sweep_offset_mm.is_some() {
            continue;
        }
        let offset = if index == 0 {
            0.0
        } else {
            interpolate(&known, section.position_mm) - section.chord_mm / 4.0
        };
        section.sweep_offset_mm = Some(offset);
        section.unknown.insert(DERIVED_MARK.to_owned(), true.into());
    }
}

fn interpolate(points: &[(f64, f64)], at: f64) -> f64 {
    match points.iter().position(|p| p.0 > at) {
        None => points[points.len() - 1].1,
        Some(0) => points[0].1,
        Some(next) => {
            let (from, to) = (points[next - 1], points[next]);
            from.1 + (to.1 - from.1) * (at - from.0) / (to.0 - from.0)
        }
    }
}
