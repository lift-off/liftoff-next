use liftoff_adapters::liftoff_file::Section;

/// Adds a section on the straight line between its neighbors, so the shape stays the same.
/// `None` if the position is not between two sections.
pub fn insert(mut sections: Vec<Section>, position_mm: f64) -> Option<Vec<Section>> {
    let outer_index = sections
        .windows(2)
        .position(|p| p[0].position_mm < position_mm && position_mm < p[1].position_mm)?
        + 1;
    let (inner, outer) = (&sections[outer_index - 1], &sections[outer_index]);
    let at = (position_mm - inner.position_mm) / (outer.position_mm - inner.position_mm);
    let blend = |from: f64, to: f64| from + (to - from) * at;
    let blend_entered = |from: Option<f64>, to: Option<f64>| Some(blend(from?, to?));
    let section = Section {
        position_mm,
        chord_mm: blend(inner.chord_mm, outer.chord_mm),
        sweep_offset_mm: blend_entered(inner.sweep_offset_mm, outer.sweep_offset_mm),
        thickness_percent: blend_entered(inner.thickness_percent, outer.thickness_percent),
        spar_width_mm: blend_entered(inner.spar_width_mm, outer.spar_width_mm),
        ..Section::default()
    };
    sections.insert(outer_index, section);
    Some(sections)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(position_mm: f64, chord_mm: f64, sweep_offset_mm: f64) -> Section {
        Section {
            position_mm,
            chord_mm,
            sweep_offset_mm: Some(sweep_offset_mm),
            ..Section::default()
        }
    }

    #[test]
    fn the_new_section_lies_on_the_straight_line() {
        let sections = vec![section(0.0, 200.0, 0.0), section(500.0, 100.0, 40.0)];
        let result = insert(sections, 125.0).unwrap();
        assert_eq!(result.len(), 3);
        assert_eq!(result[1], section(125.0, 175.0, 10.0));
    }

    #[test]
    fn a_break_must_lie_between_two_sections() {
        let sections = vec![section(0.0, 200.0, 0.0), section(500.0, 100.0, 0.0)];
        for position_mm in [-1.0, 0.0, 500.0, 501.0, f64::NAN] {
            assert_eq!(insert(sections.clone(), position_mm), None);
        }
    }
}
