use std::collections::BTreeMap;

use crate::airfoil::{Airfoil, Coordinate, Polar};
use crate::error::CalculationError;
use crate::model::CalculationMode;
use crate::units::Degrees;

/// What the calculation needs to know about an airfoil.
#[derive(Debug, Clone, PartialEq)]
pub struct AirfoilCharacteristics {
    pub zero_lift_angle_degrees: Degrees,
    /// About the quarter-chord point.
    pub zero_lift_moment_coefficient: f64,
    pub polars: Vec<Polar>,
}

/// Keyed by the name that [`Section::airfoil`](crate::model::Section::airfoil) uses.
pub type AirfoilCharacteristicsByName = BTreeMap<String, AirfoilCharacteristics>;

struct CamberWeight {
    x: f64,
    zero_lift_angle: f64,
    zero_lift_moment: f64,
}

/// Eleven-point quadrature of the thin airfoil theory (Glauert, The Elements of Aerofoil and
/// Airscrew Theory, chapter 7). The numbers are from Lichte and Wiechers, "Profile für Windows".
#[rustfmt::skip]
const CAMBER_WEIGHTS: [CamberWeight; 11] = [
    CamberWeight { x: 0.982_962_9, zero_lift_angle: -4.8919, zero_lift_moment: -7.937 },
    CamberWeight { x: 0.933_012_5, zero_lift_angle:  0.0,    zero_lift_moment: -0.2267 },
    CamberWeight { x: 0.853_553_2, zero_lift_angle: -0.569,  zero_lift_moment: -1.079 },
    CamberWeight { x: 0.75,        zero_lift_angle:  0.0,    zero_lift_moment: -0.1309 },
    CamberWeight { x: 0.629_409_3, zero_lift_angle: -0.2249, zero_lift_moment: -0.421 },
    CamberWeight { x: 0.5,         zero_lift_angle:  0.0,    zero_lift_moment:  0.0 },
    CamberWeight { x: 0.370_590_4, zero_lift_angle: -0.1324, zero_lift_moment: -0.1402 },
    CamberWeight { x: 0.25,        zero_lift_angle:  0.0,    zero_lift_moment:  0.1309 },
    CamberWeight { x: 0.146_446_6, zero_lift_angle: -0.0976, zero_lift_moment:  0.0318 },
    CamberWeight { x: 0.066_987_27, zero_lift_angle: 0.0,    zero_lift_moment:  0.2267 },
    CamberWeight { x: 0.017_037_08, zero_lift_angle: -0.0848, zero_lift_moment: 0.1197 },
];

impl AirfoilCharacteristics {
    pub fn new(airfoil: &Airfoil, mode: CalculationMode) -> Result<Self, CalculationError> {
        let nose = airfoil
            .coordinates
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.x.total_cmp(&b.x))
            .map(|(index, _)| index)
            .ok_or(CalculationError::UnusableAirfoil)?;
        if nose < 3 || airfoil.coordinates.len() < nose + 4 {
            return Err(CalculationError::UnusableAirfoil);
        }
        let (outline, upper, lower_start) = match mode {
            CalculationMode::Modern => (airfoil.coordinates_on_chord_line(), 0..nose, nose),
            CalculationMode::Classic => (
                classic_outline(&airfoil.coordinates, nose),
                0..nose - 1,
                nose + 1,
            ),
        };

        let spline = OutlineSpline::new(&outline);
        let mut angle = 0.0;
        let mut moment = 0.0;
        for weight in &CAMBER_WEIGHTS {
            let upper = spline.y_at(weight.x, upper.clone());
            let lower = spline.y_at(weight.x, lower_start..outline.len() - 1);
            let camber_percent = 50.0 * (upper + lower);
            angle += weight.zero_lift_angle * camber_percent;
            moment += weight.zero_lift_moment * camber_percent;
        }
        Ok(Self {
            zero_lift_angle_degrees: Degrees(1.146 * angle),
            zero_lift_moment_coefficient: moment / 50.0,
            polars: airfoil.polars.clone(),
        })
    }
}

/// The old Liftoff loads the trailing edge of the upper side a second time, between the two sides
/// (profile.pas:835). It also starts the curve at the second point, so behind that point it uses
/// the height of the second point (profile.pas, CalcAlpha0Cm0).
fn classic_outline(coordinates: &[Coordinate], nose: usize) -> Vec<Coordinate> {
    let mut outline = coordinates[1..=nose].to_vec();
    outline.push(coordinates[0]);
    outline.extend_from_slice(&coordinates[nose..]);
    outline
}

/// Natural cubic spline through the outline, with the point number as parameter.
struct OutlineSpline<'a> {
    points: &'a [Coordinate],
    curvature_x: Vec<f64>,
    curvature_y: Vec<f64>,
}

impl<'a> OutlineSpline<'a> {
    fn new(points: &'a [Coordinate]) -> Self {
        Self {
            points,
            curvature_x: natural_spline_curvature(points, |p| p.x),
            curvature_y: natural_spline_curvature(points, |p| p.y),
        }
    }

    /// `segments` holds the side of the outline to search, by the number of the first point.
    fn y_at(&self, x: f64, mut segments: std::ops::Range<usize>) -> f64 {
        let fallback = if self.points[segments.start].x > x {
            segments.end - 1
        } else {
            segments.start
        };
        let segment = segments
            .find(|&i| {
                let (a, b) = (self.points[i].x, self.points[i + 1].x);
                a.min(b) <= x && x <= a.max(b)
            })
            .unwrap_or(fallback);

        let is_rising = self.points[segment + 1].x > self.points[segment].x;
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..50 {
            let middle = (low + high) / 2.0;
            let value = self.evaluate(segment, middle, |p| p.x, &self.curvature_x);
            if (value > x) == is_rising {
                high = middle;
            } else {
                low = middle;
            }
        }
        self.evaluate(segment, (low + high) / 2.0, |p| p.y, &self.curvature_y)
    }

    fn evaluate(
        &self,
        segment: usize,
        t: f64,
        value: impl Fn(&Coordinate) -> f64,
        curvature: &[f64],
    ) -> f64 {
        let (start, end) = (
            value(&self.points[segment]),
            value(&self.points[segment + 1]),
        );
        let (c0, c1) = (curvature[segment], curvature[segment + 1]);
        let b = end - start - (2.0 * c0 + c1) / 3.0;
        let d = (c1 - c0) / 3.0;
        ((d * t + c0) * t + b) * t + start
    }
}

/// Half of the second derivative at each point.
fn natural_spline_curvature(points: &[Coordinate], value: impl Fn(&Coordinate) -> f64) -> Vec<f64> {
    let n = points.len();
    let mut curvature = vec![0.0; n];
    let mut diagonal = vec![4.0; n];
    for i in 1..n - 1 {
        let second_difference =
            value(&points[i + 1]) - 2.0 * value(&points[i]) + value(&points[i - 1]);
        curvature[i] = 3.0 * second_difference;
        if i > 1 {
            diagonal[i] -= 1.0 / diagonal[i - 1];
            curvature[i] -= curvature[i - 1] / diagonal[i - 1];
        }
    }
    for i in (1..n - 1).rev() {
        curvature[i] = (curvature[i] - curvature[i + 1]) / diagonal[i];
    }
    curvature
}
