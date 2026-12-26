//! PLACEHOLDER until `liftoff-core` calculates the design.
//!
//! Area, aspect ratio, mean aerodynamic chord and mass are exact for straight
//! panels. Neutral point and center of gravity are a rough textbook estimate
//! without fuselage and airfoil data. Do not build from them.

use crate::design::{DesignError, DesignResult, Section, Variant};

struct Planform {
    area_mm2: f64,
    aspect_ratio: f64,
    mean_aerodynamic_chord_mm: f64,
    aerodynamic_center_mm: f64,
}

impl Planform {
    fn new(sections: &[Section]) -> Result<Self, DesignError> {
        let valid = |s: &Section| {
            s.position_mm.is_finite()
                && s.sweep_offset_mm.is_finite()
                && s.chord_mm.is_finite()
                && s.chord_mm > 0.0
        };
        if sections.len() < 2
            || !sections.iter().all(valid)
            || sections[0].position_mm != 0.0
            || sections
                .windows(2)
                .any(|p| p[1].position_mm <= p[0].position_mm)
        {
            return Err(DesignError::InvalidSections);
        }

        let mut half_area = 0.0;
        let mut chord_moment = 0.0;
        let mut quarter_chord_moment = 0.0;
        for panel in sections.windows(2) {
            let (inner, outer) = (&panel[0], &panel[1]);
            let width = outer.position_mm - inner.position_mm;
            // Simpson's rule is exact here, the integrands are at most quadratic.
            for (at, weight) in [(0.0, 1.0), (0.5, 4.0), (1.0, 1.0)] {
                let chord = lerp(inner.chord_mm, outer.chord_mm, at);
                let sweep = lerp(inner.sweep_offset_mm, outer.sweep_offset_mm, at);
                let strip = chord * weight * width / 6.0;
                half_area += strip;
                chord_moment += chord * strip;
                quarter_chord_moment += (sweep + chord / 4.0) * strip;
            }
        }
        let wingspan = 2.0 * sections[sections.len() - 1].position_mm;
        Ok(Self {
            area_mm2: 2.0 * half_area,
            aspect_ratio: wingspan * wingspan / (2.0 * half_area),
            mean_aerodynamic_chord_mm: chord_moment / half_area,
            aerodynamic_center_mm: quarter_chord_moment / half_area,
        })
    }

    /// Lift curve slope per radian from lifting-line theory for an elliptical
    /// wing. Source: Anderson, Fundamentals of Aerodynamics, finite wings.
    fn lift_curve_slope(&self) -> f64 {
        std::f64::consts::TAU * self.aspect_ratio / (self.aspect_ratio + 2.0)
    }
}

pub fn design_model(variant: &Variant) -> Result<DesignResult, DesignError> {
    let wing = Planform::new(&variant.wing.sections)?;
    let tail = Planform::new(&variant.horizontal_tail.sections)?;

    // Stick-fixed neutral point of wing and tail. The downwash gradient is
    // 2a / (pi * aspect ratio). Source: Etkin and Reid, Dynamics of Flight.
    let downwash_gradient = 4.0 / (wing.aspect_ratio + 2.0);
    let wing_lift = wing.lift_curve_slope() * wing.area_mm2;
    let tail_lift = tail.lift_curve_slope() * tail.area_mm2 * (1.0 - downwash_gradient);
    let tail_center_mm = variant.horizontal_tail.distance_from_wing_mm + tail.aerodynamic_center_mm;
    let neutral_point_mm = (wing_lift * wing.aerodynamic_center_mm + tail_lift * tail_center_mm)
        / (wing_lift + tail_lift);

    let area_dm2 = wing.area_mm2 / 10_000.0;
    Ok(DesignResult {
        center_of_gravity_mm: neutral_point_mm
            - variant.design.static_margin_percent / 100.0 * wing.mean_aerodynamic_chord_mm,
        neutral_point_mm,
        mass_g: variant.design.wing_loading_g_per_dm2 * area_dm2,
        area_dm2,
        aspect_ratio: wing.aspect_ratio,
        mean_aerodynamic_chord_mm: wing.mean_aerodynamic_chord_mm,
    })
}

/// Adds a section on the straight line between its neighbors, so the shape
/// stays the same.
pub fn insert_panel_break(
    mut sections: Vec<Section>,
    position_mm: f64,
) -> Result<Vec<Section>, DesignError> {
    let outer_index = sections
        .windows(2)
        .position(|p| p[0].position_mm < position_mm && position_mm < p[1].position_mm)
        .ok_or(DesignError::PositionOutsideWing)?
        + 1;
    let (inner, outer) = (&sections[outer_index - 1], &sections[outer_index]);
    let at = (position_mm - inner.position_mm) / (outer.position_mm - inner.position_mm);
    let between = |a: Option<f64>, b: Option<f64>| Some(lerp(a?, b?, at));
    let section = Section {
        position_mm,
        chord_mm: lerp(inner.chord_mm, outer.chord_mm, at),
        sweep_offset_mm: lerp(inner.sweep_offset_mm, outer.sweep_offset_mm, at),
        airfoil: None,
        thickness_percent: between(inner.thickness_percent, outer.thickness_percent),
        spar_width_mm: between(inner.spar_width_mm, outer.spar_width_mm),
    };
    sections.insert(outer_index, section);
    Ok(sections)
}

fn lerp(from: f64, to: f64, at: f64) -> f64 {
    from + (to - from) * at
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::sample_models;

    fn section(position_mm: f64, chord_mm: f64, sweep_offset_mm: f64) -> Section {
        Section {
            position_mm,
            chord_mm,
            sweep_offset_mm,
            airfoil: None,
            thickness_percent: None,
            spar_width_mm: None,
        }
    }

    fn close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-6 * expected.abs().max(1.0),
            "{actual} is not {expected}"
        );
    }

    #[test]
    fn straight_taper_matches_the_closed_formula() {
        let wing =
            Planform::new(&[section(0.0, 200.0, 0.0), section(1000.0, 100.0, 50.0)]).unwrap();
        close(wing.area_mm2, 300_000.0);
        close(wing.aspect_ratio, 4_000_000.0 / 300_000.0);
        // 2/3 * root * (1 + t + t^2) / (1 + t) with a taper ratio t of 0.5.
        close(
            wing.mean_aerodynamic_chord_mm,
            2.0 / 3.0 * 200.0 * 1.75 / 1.5,
        );
    }

    #[test]
    fn a_break_on_a_straight_line_changes_no_result() {
        for mut sample in sample_models() {
            let before = design_model(&sample.variant).unwrap();
            sample.variant.wing.sections =
                insert_panel_break(sample.variant.wing.sections, 333.0).unwrap();
            let after = design_model(&sample.variant).unwrap();
            close(after.neutral_point_mm, before.neutral_point_mm);
            close(after.center_of_gravity_mm, before.center_of_gravity_mm);
            close(after.area_dm2, before.area_dm2);
        }
    }

    #[test]
    fn the_center_of_gravity_is_in_front_of_the_neutral_point() {
        for sample in sample_models() {
            let result = design_model(&sample.variant).unwrap();
            assert!(result.center_of_gravity_mm > 0.0);
            assert!(result.center_of_gravity_mm < result.neutral_point_mm);
        }
    }

    #[test]
    fn rejects_broken_shapes() {
        for sections in [
            vec![section(0.0, 200.0, 0.0)],
            vec![section(0.0, 200.0, 0.0), section(0.0, 100.0, 0.0)],
            vec![section(0.0, 200.0, 0.0), section(500.0, 0.0, 0.0)],
            vec![section(0.0, 200.0, 0.0), section(500.0, f64::NAN, 0.0)],
        ] {
            assert!(Planform::new(&sections).is_err());
        }
    }

    #[test]
    fn a_break_must_lie_between_two_sections() {
        let sections = vec![section(0.0, 200.0, 0.0), section(500.0, 100.0, 0.0)];
        for position_mm in [-1.0, 0.0, 500.0, 501.0, f64::NAN] {
            assert_eq!(
                insert_panel_break(sections.clone(), position_mm),
                Err(DesignError::PositionOutsideWing)
            );
        }
    }
}
