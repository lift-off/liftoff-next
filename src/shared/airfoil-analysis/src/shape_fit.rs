//! Describes an airfoil by the 18 numbers that the network understands.
//!
//! The numbers are weights of class and shape functions (CST), see B. M. Kulfan, "Universal
//! Parametric Geometry Representation Method", Journal of Aircraft 45 (2008). The method to fit
//! them is the one of NeuralFoil, because the results depend on it.

use std::error::Error;
use std::fmt;

const SIDE_WEIGHT_COUNT: usize = 8;
const WEIGHT_COUNT: usize = 2 * SIDE_WEIGHT_COUNT + 2;
const THICKNESS: usize = WEIGHT_COUNT - 1;

type Weights = [f64; WEIGHT_COUNT];
type Matrix = Vec<Weights>;

/// The shape at chord 1, and where it lies in the given coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeFit {
    pub upper_weights: [f64; SIDE_WEIGHT_COUNT],
    pub lower_weights: [f64; SIDE_WEIGHT_COUNT],
    pub leading_edge_weight: f64,
    pub trailing_edge_thickness: f64,
    pub leading_edge: [f64; 2],
    pub chord: f64,
    /// Angle of the chord line against the x axis, positive nose up.
    pub incidence_degrees: f64,
}

/// Why coordinates do not describe an airfoil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidCoordinates {
    TooFewPoints,
    /// A coordinate is infinite or not a number.
    NotFinite,
    /// The contour encloses no area.
    NoArea,
    /// The contour does not start and end at the trailing edge.
    OpenContour,
}

impl fmt::Display for InvalidCoordinates {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(match self {
            Self::TooFewPoints => "an airfoil needs at least three points",
            Self::NotFinite => "a coordinate is not a finite number",
            Self::NoArea => "the contour encloses no area",
            Self::OpenContour => "the contour must start and end at the trailing edge",
        })
    }
}

impl Error for InvalidCoordinates {}

pub fn fit(coordinates: &[[f64; 2]]) -> Result<ShapeFit, InvalidCoordinates> {
    let points = from_upper_trailing_edge(coordinates)?;
    let nose = Nose::find(&points);
    let at_point = Candidate::fit(&points, &nose, 0.0)?;
    let on_curve = Candidate::fit(&points, &nose, nose.distance)?;
    Ok(blend(&at_point, &on_curve))
}

fn from_upper_trailing_edge(coordinates: &[[f64; 2]]) -> Result<Vec<[f64; 2]>, InvalidCoordinates> {
    if coordinates.len() < 3 {
        return Err(InvalidCoordinates::TooFewPoints);
    }
    if !coordinates.iter().flatten().all(|value| value.is_finite()) {
        return Err(InvalidCoordinates::NotFinite);
    }
    let next = coordinates.iter().cycle().skip(1);
    let area: f64 = coordinates
        .iter()
        .zip(next)
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum();
    if area == 0.0 {
        return Err(InvalidCoordinates::NoArea);
    }
    let mut points = coordinates.to_vec();
    if area < 0.0 {
        points.reverse();
    }
    Ok(points)
}

fn trailing_edge(points: &[[f64; 2]]) -> [f64; 2] {
    let (first, last) = (points[0], points[points.len() - 1]);
    [(first[0] + last[0]) / 2.0, (first[1] + last[1]) / 2.0]
}

/// The point farthest from the trailing edge, and the curve through it and its two neighbors.
struct Nose {
    index: usize,
    point: [f64; 2],
    step_before: f64,
    step_after: f64,
    direction_before: [f64; 2],
    direction_after: [f64; 2],
    /// Along the curve from the point to the leading edge, negative towards the upper side.
    distance: f64,
}

impl Nose {
    fn find(points: &[[f64; 2]]) -> Self {
        let trailing_edge = trailing_edge(points);
        let with_distance: Vec<[f64; 3]> = points
            .iter()
            .map(|&[x, y]| {
                let squared = (x - trailing_edge[0]).powi(2) + (y - trailing_edge[1]).powi(2);
                [x, y, squared]
            })
            .collect();
        let mut index = 1;
        for candidate in 2..points.len() - 1 {
            if with_distance[candidate][2] > with_distance[index][2] {
                index = candidate;
            }
        }

        let farthest = with_distance[index];
        // Only matters for repeated points, which are no distance apart.
        let smallest_step = 1e-12 * farthest[2];
        let direction = |from: [f64; 3], to: [f64; 3]| {
            let step: [f64; 3] = std::array::from_fn(|i| to[i] - from[i]);
            let length = (step[0].powi(2) + step[1].powi(2) + smallest_step).sqrt();
            (length, step.map(|value| value / length))
        };
        let (step_before, before) = direction(with_distance[index - 1], farthest);
        let (step_after, after) = direction(farthest, with_distance[index + 1]);
        let to_maximum = (before[2] * step_after + after[2] * step_before)
            / (2.0 * (before[2] - after[2] + 1e-30));
        // A nose that turns by more than 120 degrees in one point is a corner: that point is the tip.
        let cosine_of_turn = before[0] * after[0] + before[1] * after[1];
        let roundness = (2.0 + 2.0 * cosine_of_turn).clamp(0.0, 1.0).powi(2);
        Self {
            index,
            point: [farthest[0], farthest[1]],
            step_before,
            step_after,
            direction_before: [before[0], before[1]],
            direction_after: [after[0], after[1]],
            distance: to_maximum * roundness,
        }
    }

    fn point_at(&self, distance: f64) -> [f64; 2] {
        std::array::from_fn(|i| {
            let (before, after) = (self.direction_before[i], self.direction_after[i]);
            let bend = before - after;
            self.point[i]
                + distance * (before * self.step_after + after * self.step_before - distance * bend)
                    / (self.step_before + self.step_after)
        })
    }
}

/// A fit that assumes one position of the leading edge.
struct Candidate {
    weights: Weights,
    leading_edge: [f64; 2],
    chord: f64,
    chord_direction: [f64; 2],
    errors: Vec<f64>,
}

impl Candidate {
    fn fit(points: &[[f64; 2]], nose: &Nose, distance: f64) -> Result<Self, InvalidCoordinates> {
        let trailing_edge = trailing_edge(points);
        let leading_edge = nose.point_at(distance);
        let (dx, dy) = (
            trailing_edge[0] - leading_edge[0],
            trailing_edge[1] - leading_edge[1],
        );
        let chord = dx.hypot(dy);
        if chord == 0.0 {
            return Err(InvalidCoordinates::OpenContour);
        }
        let [cos, sin] = [dx / chord, dy / chord];
        let normalized: Vec<[f64; 2]> = points
            .iter()
            .map(|point| {
                let (x, y) = (point[0] - leading_edge[0], point[1] - leading_edge[1]);
                [(x * cos + y * sin) / chord, (y * cos - x * sin) / chord]
            })
            .collect();
        // The ends of a blunt trailing edge lie above each other. If one lies behind the other, a
        // piece of the contour is missing.
        let [first_x, first_y] = normalized[0];
        if (first_x - 1.0).abs() > (2.0 * first_y.abs()).max(0.01) {
            return Err(InvalidCoordinates::OpenContour);
        }

        let last_upper = if distance < 0.0 {
            nose.index - 1
        } else {
            nose.index
        };
        let scale = 1.0 / (points.len() as f64).sqrt();
        let shapes: Matrix = normalized
            .iter()
            .enumerate()
            .map(|(i, point)| {
                shape_functions(point[0].clamp(0.0, 1.1), i <= last_upper).map(|v| v * scale)
            })
            .collect();
        let heights: Vec<f64> = normalized.iter().map(|point| point[1] * scale).collect();
        let (weights, errors) = least_squares(shapes, &heights);
        Ok(Self {
            weights,
            leading_edge,
            chord,
            chord_direction: [cos, sin],
            errors,
        })
    }
}

/// The height at `x` that one unit of each weight adds.
fn shape_functions(x: f64, is_upper: bool) -> Weights {
    const BINOMIALS: [f64; SIDE_WEIGHT_COUNT] = [1.0, 7.0, 21.0, 35.0, 35.0, 21.0, 7.0, 1.0];
    let mut shapes = [0.0; WEIGHT_COUNT];
    let class = x.sqrt() * (1.0 - x);
    let side = if is_upper { 0 } else { SIDE_WEIGHT_COUNT };
    for (i, binomial) in BINOMIALS.iter().enumerate() {
        let i_power = i as i32;
        shapes[side + i] = class * binomial * x.powi(i_power) * (1.0 - x).powi(7 - i_power);
    }
    shapes[16] = x * (1.0 - x).max(0.0).powf(8.5);
    shapes[THICKNESS] = if is_upper { x / 2.0 } else { -x / 2.0 };
    shapes
}

/// Returns the weights and the remaining error at each point.
///
/// The shape functions are nearly dependent, so small weights are preferred a little. Two Cholesky
/// factorizations turn the columns into orthonormal ones.
fn least_squares(shapes: Matrix, heights: &[f64]) -> (Weights, Vec<f64>) {
    let point_count = shapes.len();
    let mut columns = shapes;
    columns.extend(scaled_identity(1e-4));
    let mut transform = scaled_identity(1.0);
    for _ in 0..2 {
        let inverse = inverse_of_cholesky_factor(&columns);
        columns = multiply_by_transposed(&columns, &inverse);
        transform = multiply_by_transposed(&transform, &inverse);
    }
    columns.truncate(point_count);

    let mut projection = project(&columns, heights);
    // The second pass undoes the preference for small weights where the points decide.
    let correction = project(&columns, &residuals(&columns, heights, &projection));
    for (value, correction) in projection.iter_mut().zip(correction) {
        *value += correction;
    }
    let errors = residuals(&columns, heights, &projection);

    let mut weights: Weights = std::array::from_fn(|i| dot(&transform[i], &projection));
    if weights[THICKNESS] < 0.0 {
        // The best fit with a closed trailing edge.
        let thickening: Weights =
            std::array::from_fn(|i| dot(&transform[i], &transform[THICKNESS]));
        let excess = weights[THICKNESS] / thickening[THICKNESS];
        for (weight, thickening) in weights.iter_mut().zip(thickening) {
            *weight -= thickening * excess;
        }
    }
    (weights, errors)
}

fn dot(a: &Weights, b: &Weights) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn project(columns: &Matrix, values: &[f64]) -> Weights {
    std::array::from_fn(|i| columns.iter().zip(values).map(|(row, v)| row[i] * v).sum())
}

fn residuals(columns: &Matrix, values: &[f64], projection: &Weights) -> Vec<f64> {
    columns
        .iter()
        .zip(values)
        .map(|(row, value)| value - dot(row, projection))
        .collect()
}

fn scaled_identity(scale: f64) -> Matrix {
    (0..WEIGHT_COUNT)
        .map(|row| std::array::from_fn(|column| if row == column { scale } else { 0.0 }))
        .collect()
}

fn multiply_by_transposed(matrix: &Matrix, other: &Matrix) -> Matrix {
    matrix
        .iter()
        .map(|row| std::array::from_fn(|i| dot(row, &other[i])))
        .collect()
}

/// Inverse of the lower Cholesky factor of `columns^T * columns + 1e-6 * identity`.
fn inverse_of_cholesky_factor(columns: &Matrix) -> Matrix {
    let mut factor = scaled_identity(0.0);
    for i in 0..WEIGHT_COUNT {
        for j in 0..=i {
            let mut value: f64 = columns.iter().map(|row| row[i] * row[j]).sum();
            for k in 0..j {
                value -= factor[i][k] * factor[j][k];
            }
            factor[i][j] = if i == j {
                (value + 1e-6).sqrt()
            } else {
                value / factor[j][j]
            };
        }
    }
    let mut inverse = scaled_identity(0.0);
    for column in 0..WEIGHT_COUNT {
        for i in column..WEIGHT_COUNT {
            let unit = if i == column { 1.0 } else { 0.0 };
            let sum: f64 = (column..i).map(|k| factor[i][k] * inverse[k][column]).sum();
            inverse[i][column] = (unit - sum) / factor[i][i];
        }
    }
    inverse
}

/// The curve is wrong if the nose is rounder on one side, and the farthest point can be the leading
/// edge itself. So go only as far towards the curve as the errors ask for. Airfoils have errors for
/// other reasons too, so stay near the curve (standard deviation 0.02) unless the errors are clear.
fn blend(at_point: &Candidate, on_curve: &Candidate) -> ShapeFit {
    let (mut slope, mut curvature, mut total) = (0.0, 1e-20, 0.0);
    for (point_error, curve_error) in at_point.errors.iter().zip(&on_curve.errors) {
        let change = curve_error - point_error;
        slope += curve_error * change;
        curvature += change * change;
        total += curve_error * curve_error;
    }
    let smallest = total - slope * slope / curvature;
    // The farthest point always fits 21 or fewer points.
    let spare = on_curve.errors.len().saturating_sub(21) as f64;
    let cut = slope * spare / (curvature * spare + smallest / 0.02_f64.powi(2) + 1e-20);
    let part = 1.0 - cut.clamp(0.0, 1.0);
    let mix = |from: f64, to: f64| from + part * (to - from);

    let weights: Weights = std::array::from_fn(|i| mix(at_point.weights[i], on_curve.weights[i]));
    let [cos, sin] =
        std::array::from_fn(|i| mix(at_point.chord_direction[i], on_curve.chord_direction[i]));
    ShapeFit {
        upper_weights: std::array::from_fn(|i| weights[i]),
        lower_weights: std::array::from_fn(|i| weights[SIDE_WEIGHT_COUNT + i]),
        leading_edge_weight: weights[16],
        trailing_edge_thickness: weights[THICKNESS],
        leading_edge: std::array::from_fn(|i| {
            mix(at_point.leading_edge[i], on_curve.leading_edge[i])
        }),
        chord: mix(at_point.chord, on_curve.chord),
        incidence_degrees: -sin.atan2(cos).to_degrees(),
    }
}
