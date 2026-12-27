//! Import of `.dat` files with the coordinates of one airfoil, in the order of Selig or Lednicer
//! (<https://m-selig.ae.illinois.edu/ads/coord_database.html>).

use crate::legacy::{self, CoordinateOrder, ImportError};
use crate::liftoff_file::Airfoil;

const DECIMALS: usize = 7;

type Point = [f64; 2];

/// Longer first lines are descriptions, not names.
const MAX_NAME_LENGTH: usize = 40;
/// How far the ends of the chord may be off.
const CHORD_TOLERANCE: f64 = 0.01;
/// How far a point may lie on the wrong side of the one before. Rounded noses need a little.
const ORDER_TOLERANCE: f64 = 0.005;

#[derive(Debug, Clone, PartialEq)]
pub struct DatAirfoil {
    /// From the first line, if it looks like a name.
    pub name: Option<String>,
    pub airfoil: Airfoil,
}

/// Coordinates in percent or millimeters are scaled to the chord 1.
pub fn import_dat(content: &[u8]) -> Result<DatAirfoil, ImportError> {
    let text = legacy::decode(content);
    let mut header = None;
    let mut points: Vec<Point> = Vec::new();
    for line in text.lines().map(str::trim) {
        match numbers(line) {
            Some(point) => points.push(point),
            None if !points.is_empty() && !line.is_empty() => break,
            None if header.is_none() && !line.is_empty() && !line.starts_with('#') => {
                header = Some(line.split_whitespace().collect::<Vec<_>>().join(" "));
            }
            None => {}
        }
    }

    let mut points = scale_to_chord(&in_selig_order(without_parameters(points)))?;
    points.dedup();
    let outline_unclear = !goes_around(&points);
    if signed_area(&points) < 0.0 {
        points.reverse();
    }
    let (coordinates, outline_unclear) = if outline_unclear {
        let percent: Vec<Point> = points.iter().map(|p| p.map(|v| v * 100.0)).collect();
        let (outline, order) = legacy::outline(&percent)?;
        let outline = outline.iter().map(|p| p.map(|v| round(v / 100.0)));
        (outline.collect(), order == CoordinateOrder::Unclear)
    } else {
        (points, false)
    };

    let (name, description) = match header {
        Some(line) if line.chars().count() <= MAX_NAME_LENGTH => (Some(line), None),
        line => (None, line),
    };
    Ok(DatAirfoil {
        name,
        airfoil: Airfoil {
            description,
            outline_unclear,
            coordinates,
            ..Airfoil::default()
        },
    })
}

/// In the order of Selig, which most other programs read.
pub fn export_dat(name: &str, coordinates: &[Point]) -> String {
    let line = |[x, y]: &Point| format!("{x:>11.DECIMALS$} {y:>11.DECIMALS$}\n");
    let points: String = coordinates.iter().map(line).collect();
    format!("{name}\n{points}")
}

/// The first two numbers of a line. `None` if it does not start with two numbers.
fn numbers(line: &str) -> Option<Point> {
    let is_separator = |c: char| c.is_whitespace() || c == ';';
    let mut parts: Vec<&str> = line
        .split(is_separator)
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() == 1 {
        parts = line.split(',').collect();
    }
    let number = |text: &str| {
        let text = text.trim_end_matches(',').replace(',', ".");
        text.parse::<f64>().ok().filter(|value| value.is_finite())
    };
    Some([number(parts.first()?)?, number(parts.get(1)?)?])
}

/// Files of MSES have a line with the limits of the calculation grid before the points, for example
/// `-2.0 3.0 -2.5 3.5`.
fn without_parameters(mut points: Vec<Point>) -> Vec<Point> {
    if let Some((first, rest)) = points.split_first()
        && first[0] < -0.5
        && rest.iter().all(|p| p[0] > -0.5)
    {
        points.remove(0);
    }
    points
}

/// Lednicer files begin with the number of points of each side. Both sides start at the nose.
fn in_selig_order(points: Vec<Point>) -> Vec<Point> {
    let Some((&[upper, lower], sides)) = points.split_first() else {
        return points;
    };
    let is_count = |value: f64| value >= 3.0 && value.fract() == 0.0;
    if !is_count(upper) || !is_count(lower) || (upper + lower) as usize != sides.len() {
        return points;
    }
    let (upper, lower) = sides.split_at(upper as usize);
    upper.iter().rev().chain(lower).copied().collect()
}

/// Larger numbers are percent or millimeters.
fn scale_to_chord(points: &[Point]) -> Result<Vec<Point>, ImportError> {
    let xs = || points.iter().map(|p| p[0]);
    let start = xs().fold(f64::INFINITY, f64::min);
    let end = xs().fold(f64::NEG_INFINITY, f64::max);
    if points.len() < 3 || end <= start || end <= 0.0 {
        return Err(ImportError::NoOutline);
    }
    let chord = if end > 1.0 + CHORD_TOLERANCE {
        end
    } else {
        1.0
    };
    let scaled = points.iter().map(|p| p.map(|value| round(value / chord)));
    Ok(scaled.collect())
}

/// Whether the points run from the trailing edge to the nose and back.
pub fn goes_around(points: &[Point]) -> bool {
    let nose = (0..points.len())
        .min_by(|&a, &b| points[a][0].total_cmp(&points[b][0]))
        .unwrap_or(0);
    let (first, second) = points.split_at(nose);
    let is_at_trailing_edge = |p: Option<&Point>| p.is_some_and(|p| p[0] > 0.9);
    is_at_trailing_edge(points.first())
        && is_at_trailing_edge(points.last())
        && first.len() > 1
        && second[0][0].abs() <= CHORD_TOLERANCE
        && first.is_sorted_by(|a, b| b[0] <= a[0] + ORDER_TOLERANCE)
        && second.is_sorted_by(|a, b| b[0] >= a[0] - ORDER_TOLERANCE)
}

/// Positive if the upper side comes first.
fn signed_area(points: &[Point]) -> f64 {
    let next = points.iter().cycle().skip(1);
    let pairs = points.iter().zip(next);
    pairs.map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum()
}

fn round(value: f64) -> f64 {
    (value * 1e7).round() / 1e7
}
