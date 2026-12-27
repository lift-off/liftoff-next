use crate::units::Percent;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Airfoil {
    /// Trailing edge, upper side, leading edge, lower side, trailing edge.
    pub coordinates: Vec<Coordinate>,
    pub polars: Vec<Polar>,
}

impl Airfoil {
    /// An airfoil of the four-digit series of NACA with a closed trailing edge, for example 2412.
    ///
    /// E. N. Jacobs, K. E. Ward, R. M. Pinkerton: The characteristics of 78 related airfoil sections
    /// from tests in the variable-density wind tunnel. NACA Report 460, 1933. The last factor of the
    /// thickness is the usual one for a closed trailing edge.
    pub fn naca_four_digit(digits: u16, points_per_side: usize) -> Self {
        let digit = |place: u16| f64::from(digits / place % 10);
        let (camber, position) = (digit(1000) / 100.0, digit(100) / 10.0);
        let thickness = f64::from(digits % 100) / 100.0;
        let surface = |x: f64, side: f64| {
            let half_thickness = 5.0
                * thickness
                * (0.2969 * x.sqrt() - 0.1260 * x - 0.3516 * x.powi(2) + 0.2843 * x.powi(3)
                    - 0.1036 * x.powi(4));
            let (height, slope) = if camber == 0.0 {
                (0.0, 0.0)
            } else {
                let length = if x < position {
                    position
                } else {
                    1.0 - position
                };
                let start = if x < position {
                    0.0
                } else {
                    1.0 - 2.0 * position
                };
                (
                    camber / length.powi(2) * (start + 2.0 * position * x - x.powi(2)),
                    2.0 * camber / length.powi(2) * (position - x),
                )
            };
            let angle = slope.atan();
            Coordinate {
                x: x - side * half_thickness * angle.sin(),
                y: height + side * half_thickness * angle.cos(),
            }
        };
        // Closer together at both ends, where the outline curves most.
        let position_of = |i: usize| {
            let share = i as f64 / (points_per_side - 1) as f64;
            (1.0 - (std::f64::consts::PI * share).cos()) / 2.0
        };
        let upper = (0..points_per_side)
            .rev()
            .map(|i| surface(position_of(i), 1.0));
        let lower = (1..points_per_side).map(|i| surface(position_of(i), -1.0));
        Self {
            coordinates: upper.chain(lower).collect(),
            polars: Vec::new(),
        }
    }

    /// The greatest thickness. `None` if the outline has no two sides.
    pub fn thickness_percent(&self) -> Option<Percent> {
        let thickness = |(upper, lower): (f64, f64)| upper - lower;
        let heights = self.heights()?.into_iter().map(thickness);
        heights.max_by(f64::total_cmp).map(|h| Percent(100.0 * h))
    }

    /// The greatest height of the center line above the chord, negative if it lies below. `None`
    /// if the outline has no two sides.
    pub fn camber_percent(&self) -> Option<Percent> {
        let camber = |(upper, lower): (f64, f64)| (upper + lower) / 2.0;
        let airfoil = Airfoil {
            coordinates: self.coordinates_on_chord_line(),
            polars: Vec::new(),
        };
        let heights = airfoil.heights()?.into_iter().map(camber);
        heights
            .max_by(|a, b| a.abs().total_cmp(&b.abs()))
            .map(|h| Percent(100.0 * h))
    }

    /// The heights measured from the line between the leading and the trailing edge. Some airfoils
    /// are stored at an angle, for example with a flat lower side on the x axis.
    pub(crate) fn coordinates_on_chord_line(&self) -> Vec<Coordinate> {
        let points = &self.coordinates;
        let nose = points.iter().min_by(|a, b| a.x.total_cmp(&b.x));
        let (Some(nose), Some(first), Some(last)) = (nose, points.first(), points.last()) else {
            return Vec::new();
        };
        let (tail_x, tail_y) = ((first.x + last.x) / 2.0, (first.y + last.y) / 2.0);
        if tail_x <= nose.x {
            return points.clone();
        }
        let slope = (tail_y - nose.y) / (tail_x - nose.x);
        let on_chord_line = |p: &Coordinate| Coordinate {
            x: p.x,
            y: p.y - nose.y - slope * (p.x - nose.x),
        };
        points.iter().map(on_chord_line).collect()
    }

    /// Upper and lower side at every point of the outline, with straight lines between the points.
    fn heights(&self) -> Option<Vec<(f64, f64)>> {
        let nose = (0..self.coordinates.len())
            .min_by(|&a, &b| self.coordinates[a].x.total_cmp(&self.coordinates[b].x))?;
        let (upper, lower) = (&self.coordinates[..=nose], &self.coordinates[nose..]);
        if upper.len() < 2 || lower.len() < 2 {
            return None;
        }
        let points = self.coordinates.iter();
        let heights = points.filter_map(|p| Some((height_at(upper, p.x)?, height_at(lower, p.x)?)));
        Some(heights.collect())
    }
}

fn height_at(side: &[Coordinate], x: f64) -> Option<f64> {
    side.windows(2).find_map(|pair| {
        let (a, b) = (pair[0], pair[1]);
        let is_between = a.x.min(b.x) <= x && x <= a.x.max(b.x) && a.x != b.x;
        is_between.then_some(a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x))
    })
}

/// Fractions of the chord, 0 at the leading edge and 1 at the trailing edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coordinate {
    pub x: f64,
    pub y: f64,
}

/// The points of one Reynolds number.
#[derive(Debug, Clone, PartialEq)]
pub struct Polar {
    pub reynolds: f64,
    pub points: Vec<PolarPoint>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolarPoint {
    pub lift_coefficient: f64,
    pub drag_coefficient: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naca_2412_has_the_dimensions_of_its_name() {
        let airfoil = Airfoil::naca_four_digit(2412, 31);
        assert_eq!(airfoil.coordinates.len(), 61);
        assert!((airfoil.thickness_percent().unwrap().0 - 12.0).abs() < 0.05);
        assert!((airfoil.camber_percent().unwrap().0 - 2.0).abs() < 0.05);
        let ends = [airfoil.coordinates[0], airfoil.coordinates[60]];
        assert!(
            ends.iter()
                .all(|p| (p.x - 1.0).abs() < 1e-9 && p.y.abs() < 1e-9)
        );
        // From the table in NACA Report 460 at 30 % of the chord: 7.88 and -4.12.
        let upper = height_at(&airfoil.coordinates[..=30], 0.3).unwrap();
        let lower = height_at(&airfoil.coordinates[30..], 0.3).unwrap();
        assert!((upper - 0.0788).abs() < 0.0003 && (lower + 0.0412).abs() < 0.0003);
    }
}
