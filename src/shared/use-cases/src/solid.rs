//! The shape of the whole model for drawings in 3D, the same as `solid.ts` of the desktop app.

use liftoff_adapters::liftoff_file::{Section, Variant};

use crate::sweep::fill_missing_offsets;

/// Millimeters to the right, back and up from the leading edge of the wing root.
pub type Vector = [f64; 3];

/// The model as closed parts. The fuselage, the vertical tail and the dihedral of the wing are
/// assumed.
#[derive(Debug, Clone, PartialEq)]
pub struct Solid {
    pub parts: Vec<Vec<Face>>,
    pub nose_mm: f64,
    pub end_mm: f64,
}

/// The corners run around the face so that the normal by Newell's method points out of the solid.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub corners: Vec<Vector>,
    pub is_canopy: bool,
}

const ASSUMED_DIHEDRAL: f64 = 0.045;
const USUAL_THICKNESS_PERCENT: f64 = 9.0;
const TAIL_THICKNESS: f64 = 0.08;
const CAMBER: f64 = 0.02;
const CHORD_STEPS: usize = 9;
const FUSELAGE_STEPS: usize = 14;
/// Stations of the fuselage and steps around it that belong to the canopy.
const CANOPY_STATIONS: std::ops::RangeInclusive<usize> = 3..=5;

/// `variant` needs a wing with at least two sections, as every file has.
pub fn solid(variant: &Variant) -> Solid {
    let mut variant = variant.clone();
    fill_missing_offsets(&mut variant);
    let wing = &variant.wing.sections;
    let root_chord = wing[0].chord_mm;
    let tail = variant.horizontal_tail.as_ref();
    let tail_mm = tail.map_or(4.0 * root_chord, |t| t.distance_from_wing_mm);
    let tail_chord = tail.map_or(root_chord / 2.0, |t| t.sections[0].chord_mm);
    let half_width = (tail_mm * 0.044).max(18.0);
    let half_height = half_width * 1.25;
    let nose_mm = -tail_mm * 0.3;
    let end_mm = tail_mm + tail_chord * 1.15;

    let dihedral = variant
        .v_tail_opening_angle_degrees
        .map_or(0.0, |angle| ((180.0 - angle) / 2.0).to_radians());
    let mut parts = vec![fuselage(nose_mm, end_mm, root_chord, half_width, tail_mm)];
    for side in [-1.0, 1.0] {
        let (height, start) = (half_height * 0.45, half_width * 0.8);
        parts.push(wing_half(wing, side, height, start));
        if let Some(tail) = tail {
            let (height, start) = (half_height * 0.2, half_width * 0.12);
            parts.push(tail_half(
                &tail.sections,
                side,
                tail_mm,
                height,
                start,
                dihedral,
            ));
        }
    }
    if variant.v_tail_opening_angle_degrees.is_none() {
        parts.push(vertical_tail(tail_mm, tail_chord, half_height));
    }
    Solid {
        parts,
        nose_mm,
        end_mm,
    }
}

fn wing_half(sections: &[Section], side: f64, height: f64, start: f64) -> Vec<Face> {
    let ring = |mm: f64| {
        let thickness = value_at(sections, mm, |s| s.thickness_percent);
        let outline = airfoil(thickness.unwrap_or(USUAL_THICKNESS_PERCENT) / 100.0, CAMBER);
        lifting_ring(
            sections,
            &outline,
            side,
            mm,
            0.0,
            height + mm * ASSUMED_DIHEDRAL,
        )
    };
    let rings: Vec<_> = positions(sections, start).map(ring).collect();
    loft(&rings, |_, _| false)
}

fn tail_half(
    sections: &[Section],
    side: f64,
    back: f64,
    height: f64,
    start: f64,
    dihedral: f64,
) -> Vec<Face> {
    let outline = airfoil(TAIL_THICKNESS, 0.0);
    let (sin, cos) = dihedral.sin_cos();
    let raised = |[right, back, up]: Vector| {
        let (out, above) = (side * right, up - height);
        let out_raised = out * cos - above * sin;
        [side * out_raised, back, height + out * sin + above * cos]
    };
    let ring = |mm: f64| -> Vec<Vector> {
        let flat = lifting_ring(sections, &outline, side, mm, back, height);
        flat.into_iter().map(raised).collect()
    };
    let rings: Vec<_> = positions(sections, start).map(ring).collect();
    loft(&rings, |_, _| false)
}

/// The root lies inside the fuselage.
fn positions(sections: &[Section], start: f64) -> impl Iterator<Item = f64> {
    let outer = sections.iter().map(|s| s.position_mm);
    std::iter::once(start).chain(outer.filter(move |&mm| mm > start))
}

fn lifting_ring(
    sections: &[Section],
    outline: &[[f64; 2]],
    side: f64,
    position: f64,
    back: f64,
    up: f64,
) -> Vec<Vector> {
    let chord = value_at(sections, position, |s| Some(s.chord_mm)).unwrap_or_default();
    let offset = value_at(sections, position, |s| s.sweep_offset_mm).unwrap_or_default();
    let point = |&[x, y]: &[f64; 2]| [side * position, back + offset + x * chord, up + y * chord];
    outline.iter().map(point).collect()
}

fn fuselage(nose: f64, end: f64, root_chord: f64, half_width: f64, tail: f64) -> Vec<Face> {
    let stations = [
        (nose, 0.02),
        (nose * 0.965, 0.24),
        (nose * 0.88, 0.5),
        (nose * 0.74, 0.76),
        (nose * 0.55, 0.94),
        (nose * 0.32, 1.0),
        (0.0, 1.0),
        (root_chord * 0.5, 0.9),
        (root_chord, 0.66),
        (root_chord * 1.5, 0.45),
        ((root_chord * 1.6).max(tail * 0.7), 0.3),
        (end, 0.2),
    ];
    let half_height = half_width * 1.25;
    let ring = |(back, size): (f64, f64)| {
        let point = |step: usize| {
            let angle = std::f64::consts::TAU * (step as f64 + 0.5) / FUSELAGE_STEPS as f64;
            let (sin, cos) = angle.sin_cos();
            [sin * half_width * size, back, cos * half_height * size]
        };
        (0..FUSELAGE_STEPS).map(point).collect()
    };
    let rings: Vec<Vec<Vector>> = stations.map(ring).into();
    loft(&rings, |station, step| {
        CANOPY_STATIONS.contains(&station) && !(2..=FUSELAGE_STEPS - 4).contains(&step)
    })
}

fn vertical_tail(tail: f64, chord: f64, half_height: f64) -> Vec<Face> {
    let outline = airfoil(TAIL_THICKNESS, 0.0);
    let ring = |size: f64, front: f64, up: f64| -> Vec<Vector> {
        let point = |&[x, y]: &[f64; 2]| [y * size, tail + front + x * size, up];
        outline.iter().map(point).collect()
    };
    let bottom = half_height * 0.15;
    let rings = [
        ring(chord * 1.12, chord * 0.05, bottom),
        ring(chord * 0.7, chord * 0.47, bottom + chord * 1.75),
    ];
    loft(&rings, |_, _| false)
}

/// Thickness by the NACA four-digit formula with a closed trailing edge. The real airfoil would
/// look the same at this size.
fn airfoil(thickness: f64, camber: f64) -> Vec<[f64; 2]> {
    let x_at = |step: usize| {
        let angle = std::f64::consts::PI * step as f64 / CHORD_STEPS as f64;
        (1.0 - angle.cos()) / 2.0
    };
    let point = |x: f64, side: f64| {
        let polynomial = 0.2969 * x.sqrt() - 0.126 * x - 0.3516 * x.powi(2) + 0.2843 * x.powi(3)
            - 0.1036 * x.powi(4);
        [
            x,
            4.0 * camber * x * (1.0 - x) + side * 5.0 * thickness * polynomial,
        ]
    };
    let upper = (0..=CHORD_STEPS).rev().map(|step| point(x_at(step), 1.0));
    let lower = (1..CHORD_STEPS).map(|step| point(x_at(step), -1.0));
    upper.chain(lower).collect()
}

/// Joins the rings and closes both ends. `is_canopy` gets the index of the ring and of the step.
fn loft(rings: &[Vec<Vector>], is_canopy: impl Fn(usize, usize) -> bool) -> Vec<Face> {
    let end = |corners: Vec<Vector>| Face {
        corners,
        is_canopy: false,
    };
    let mut faces = vec![
        end(rings[0].iter().rev().copied().collect()),
        end(rings[rings.len() - 1].clone()),
    ];
    for (index, pair) in rings.windows(2).enumerate() {
        let (inner, outer) = (&pair[0], &pair[1]);
        for step in 0..outer.len() {
            let next = (step + 1) % outer.len();
            faces.push(Face {
                corners: vec![inner[step], inner[next], outer[next], outer[step]],
                is_canopy: is_canopy(index + 1, step),
            });
        }
    }
    if volume(&faces) < 0.0 {
        for face in &mut faces {
            face.corners.reverse();
        }
    }
    faces
}

/// Positive if the normals point out. Six times the real volume.
fn volume(faces: &[Face]) -> f64 {
    let share = |face: &Face| dot(face.corners[0], normal(&face.corners));
    faces.iter().map(share).sum()
}

/// Newell's method. The length is twice the area.
fn normal(corners: &[Vector]) -> Vector {
    let mut sum = [0.0; 3];
    for (index, a) in corners.iter().enumerate() {
        let b = corners[(index + 1) % corners.len()];
        sum[0] += (a[1] - b[1]) * (a[2] + b[2]);
        sum[1] += (a[2] - b[2]) * (a[0] + b[0]);
        sum[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    sum
}

fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The value along the half span. Sections without one are skipped.
fn value_at(
    sections: &[Section],
    position: f64,
    value: impl Fn(&Section) -> Option<f64>,
) -> Option<f64> {
    let known = sections
        .iter()
        .filter_map(|s| Some((s.position_mm, value(s)?)));
    let mut inner: Option<(f64, f64)> = None;
    for (at, own) in known {
        if at >= position {
            return Some(match inner {
                Some((from, before)) if at > from => {
                    before + (own - before) * (position - from) / (at - from)
                }
                _ => own,
            });
        }
        inner = Some((at, own));
    }
    inner.map(|(_, value)| value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples;

    #[test]
    fn every_part_is_closed() {
        for file in samples::files() {
            for part in solid(&file.variants[0]).parts {
                let mut sum = [0.0; 3];
                for face in &part {
                    let normal = normal(&face.corners);
                    (0..3).for_each(|axis| sum[axis] += normal[axis]);
                }
                assert!(sum.iter().all(|value| value.abs() < 1e-3), "{sum:?}");
                assert!(volume(&part) > 0.0);
            }
        }
    }

    #[test]
    fn the_wing_reaches_the_tip() {
        let variant = &samples::files()[0].variants[0];
        let tip = variant.wing.sections.last().unwrap().position_mm;
        let solid = solid(variant);
        let corners = solid.parts.iter().flatten().flat_map(|f| &f.corners);
        let widest = corners.map(|c| c[0]).fold(0.0, f64::max);
        assert!((widest - tip).abs() < 1e-9);
    }

    #[test]
    fn a_v_tail_rises_and_replaces_the_vertical_tail() {
        let mut variant = samples::files()[0].variants[0].clone();
        let flat = solid(&variant).parts;
        variant.v_tail_opening_angle_degrees = Some(110.0);
        let raised = solid(&variant).parts;
        assert_eq!(raised.len(), flat.len() - 1);
        let right_half = &raised[4];
        let corners = || right_half.iter().flat_map(|f| &f.corners);
        let widest = corners().map(|c| c[0]).fold(0.0, f64::max);
        let tip = variant
            .horizontal_tail
            .unwrap()
            .sections
            .last()
            .unwrap()
            .position_mm;
        assert!((widest - tip * 35_f64.to_radians().cos()).abs() < 10.0);
        assert!(corners().any(|c| c[2] > tip * 35_f64.to_radians().sin()));
        assert!(volume(right_half) > 0.0);
    }

    #[test]
    fn a_model_without_a_tail_has_a_shape() {
        let variant = samples::new_variant("Test".to_owned(), None);
        assert!(variant.horizontal_tail.is_none());
        assert_eq!(solid(&variant).parts.len(), 4);
    }
}
