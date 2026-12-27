use roxmltree::Document;

use super::xml::{self, ImportError, attribute_number, child, children, non_empty};
use crate::liftoff_file::{Airfoil, Polar, UnknownFields};

type Point = [f64; 2];

/// A jump in x of more than half the chord starts a new side.
const SIDE_JUMP_PERCENT: f64 = 50.0;
/// Both sides must start this close to the leading edge.
const NOSE_GAP_PERCENT: f64 = 5.0;

#[derive(Debug, Clone, PartialEq)]
pub struct ImportedAirfoil {
    pub airfoil: Airfoil,
    pub order: CoordinateOrder,
}

/// How the points of the old file were ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateOrder {
    /// Upper side, then lower side, both from the leading to the trailing edge.
    Usual,
    /// Another order that was put right.
    Sorted,
    /// The outline is probably damaged. A person has to check it.
    Unclear,
}

/// Imports an `.airfoil` file.
pub fn import_airfoil(content: &[u8]) -> Result<ImportedAirfoil, ImportError> {
    let text = xml::decode(content);
    let document = Document::parse(&text).map_err(ImportError::Xml)?;
    let root = xml::root(&document, "airfoil")?;

    let points = children(child(root, "coordinates"), "point")
        .map(|n| Ok([attribute_number(n, "x")?, attribute_number(n, "y")?]))
        .collect::<Result<Vec<Point>, ImportError>>()?;
    let (outline, order) = outline(&points)?;

    // The old Liftoff reads only the calculation "default" (profile.pas, LoadPolaren).
    let calculation = children(child(root, "polar"), "calculation")
        .find(|n| n.attribute("name") == Some("default"));
    let polars = children(calculation, "re_set")
        .map(|set| {
            let points = children(Some(set), "value")
                .map(|n| Ok([attribute_number(n, "cl")?, attribute_number(n, "cd")?]))
                .collect::<Result<_, ImportError>>()?;
            Ok(Polar {
                reynolds: attribute_number(set, "value")?,
                method: None,
                confidence: None,
                points,
                unknown: UnknownFields::new(),
            })
        })
        .collect::<Result<_, ImportError>>()?;

    let airfoil = Airfoil {
        description: non_empty(root.attribute("description")),
        source: None,
        outline_unclear: order == CoordinateOrder::Unclear,
        coordinates: outline.iter().map(|p| p.map(percent_to_fraction)).collect(),
        polars,
        unknown: UnknownFields::new(),
    };
    Ok(ImportedAirfoil { airfoil, order })
}

/// Orders the points in one line: trailing edge, upper side, leading edge, lower side, trailing
/// edge. The points are in percent of the chord.
pub(crate) fn outline(points: &[Point]) -> Result<(Vec<Point>, CoordinateOrder), ImportError> {
    let mut runs = split_into_runs(points);
    runs.sort_by_key(|run| run.len());
    let (Some(a), Some(b)) = (runs.pop(), runs.pop()) else {
        return Err(ImportError::NoOutline);
    };
    let has_stray_points = runs
        .iter()
        .flatten()
        .any(|p| !a.contains(p) && !b.contains(p));

    let (mut upper, mut lower) = if mean_y(&a) >= mean_y(&b) {
        (a, b)
    } else {
        (b, a)
    };
    for side in [&mut upper, &mut lower] {
        side.sort_by(|p, q| p[0].total_cmp(&q[0]));
    }

    let has_nose = upper[0][0] <= NOSE_GAP_PERCENT && lower[0][0] <= NOSE_GAP_PERCENT;
    let order = if has_stray_points || !has_nose {
        CoordinateOrder::Unclear
    } else if upper.iter().chain(&lower).eq(points) {
        CoordinateOrder::Usual
    } else {
        CoordinateOrder::Sorted
    };

    let shared_nose = usize::from(upper[0] == lower[0]);
    let line = upper.iter().rev().chain(&lower[shared_nose..]);
    Ok((line.copied().collect(), order))
}

/// Splits where the points change between forward and backward, or jump from one end to the other.
fn split_into_runs(points: &[Point]) -> Vec<Vec<Point>> {
    let mut runs: Vec<Vec<Point>> = Vec::new();
    let mut direction = 0.0;
    for &point in points {
        let Some(&last) = runs.last().and_then(|run| run.last()) else {
            runs.push(vec![point]);
            continue;
        };
        let step = point[0] - last[0];
        let step_direction = if step == 0.0 { 0.0 } else { step.signum() };
        if step.abs() > SIDE_JUMP_PERCENT {
            runs.push(vec![point]);
            direction = 0.0;
            continue;
        }
        if step_direction * direction < 0.0 {
            // The leading edge belongs to both sides.
            let is_nose = last[0] <= NOSE_GAP_PERCENT;
            runs.push(if is_nose {
                vec![last, point]
            } else {
                vec![point]
            });
            direction = if is_nose { step_direction } else { 0.0 };
            continue;
        }
        if direction == 0.0 {
            direction = step_direction;
        }
        if let Some(run) = runs.last_mut() {
            run.push(point);
        }
    }
    runs
}

fn mean_y(points: &[Point]) -> f64 {
    points.iter().map(|p| p[1]).sum::<f64>() / points.len() as f64
}

/// Rounds to the four decimals of the old number type.
pub(super) fn percent_to_fraction(value: f64) -> f64 {
    (value * 10_000.0).round() / 1_000_000.0
}
