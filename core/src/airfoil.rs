use crate::units::Percent;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Airfoil {
    /// Trailing edge, upper side, leading edge, lower side, trailing edge.
    pub coordinates: Vec<Coordinate>,
    pub polars: Vec<Polar>,
}

impl Airfoil {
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
        let heights = self.heights()?.into_iter().map(camber);
        heights
            .max_by(|a, b| a.abs().total_cmp(&b.abs()))
            .map(|h| Percent(100.0 * h))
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
        is_between.then(|| a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x))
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
