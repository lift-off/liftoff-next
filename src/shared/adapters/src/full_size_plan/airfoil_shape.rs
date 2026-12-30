use super::drawing::Point;

const POINTS_PER_SIDE: usize = 120;
const STEPS_ALONG_SHEETING: usize = 48;

/// Upper and lower side as heights over the chord, both from the leading to the trailing edge.
struct Sides {
    upper: Vec<Point>,
    lower: Vec<Point>,
}

impl Sides {
    /// `outline` starts at the trailing edge and begins with the upper side.
    fn new(outline: &[Point]) -> Option<Self> {
        let nose = (0..outline.len()).min_by(|&a, &b| outline[a].0.total_cmp(&outline[b].0))?;
        let upper = rising(outline[..=nose].iter().rev());
        let lower = rising(outline[nose..].iter());
        (upper.len() > 1 && lower.len() > 1).then_some(Self { upper, lower })
    }

    fn start(&self) -> f64 {
        self.upper[0].0
    }

    fn end(&self) -> f64 {
        self.upper[self.upper.len() - 1]
            .0
            .min(self.lower[self.lower.len() - 1].0)
    }

    fn at(&self, x: f64) -> (f64, f64) {
        (height_at(&self.upper, x), height_at(&self.lower, x))
    }
}

/// Leaves out points that go back.
fn rising<'a>(points: impl Iterator<Item = &'a Point>) -> Vec<Point> {
    let mut rising: Vec<Point> = Vec::new();
    for &point in points {
        if rising.last().is_none_or(|last| point.0 > last.0) {
            rising.push(point);
        }
    }
    rising
}

/// Straight lines between the points. Outside, the nearest one counts.
pub(super) fn height_at(points: &[Point], x: f64) -> f64 {
    let next = points.partition_point(|p| p.0 <= x);
    if next == 0 {
        return points[0].1;
    }
    if next == points.len() {
        return points[next - 1].1;
    }
    let (from, to) = (points[next - 1], points[next]);
    from.1 + (to.1 - from.1) * (x - from.0) / (to.0 - from.0)
}

/// Closer together at both ends, where the outline curves most.
fn spread(from: f64, to: f64, count: usize) -> impl DoubleEndedIterator<Item = f64> + Clone {
    (0..count).map(move |i| {
        let share = i as f64 / (count - 1) as f64;
        from + (to - from) * (1.0 - (std::f64::consts::PI * share).cos()) / 2.0
    })
}

/// The shape between two airfoils. `share` is 0 at `inner` and 1 at `outer`. `None` if an outline
/// has no two sides.
pub(super) fn blended(inner: &[Point], outer: &[Point], share: f64) -> Option<Vec<Point>> {
    let (a, b) = (Sides::new(inner)?, Sides::new(outer)?);
    let mix = |from: f64, to: f64| from + (to - from) * share;
    let at = |part: f64| {
        let place = |sides: &Sides| sides.start() + part * (sides.end() - sides.start());
        let (xa, xb) = (place(&a), place(&b));
        let ((upper_a, lower_a), (upper_b, lower_b)) = (a.at(xa), b.at(xb));
        let x = mix(xa, xb);
        ((x, mix(upper_a, upper_b)), (x, mix(lower_a, lower_b)))
    };
    let parts = spread(0.0, 1.0, POINTS_PER_SIDE);
    let upper = parts.clone().rev().map(|part| at(part).0);
    Some(upper.chain(parts.skip(1).map(|part| at(part).1)).collect())
}

/// Where the airfoil is thickest, as the distance from the leading edge.
pub(super) fn thickest_place(outline: &[Point]) -> Option<f64> {
    let sides = Sides::new(outline)?;
    let thickness = |x: f64| {
        let (upper, lower) = sides.at(x);
        upper - lower
    };
    let places = spread(sides.start(), sides.end(), 4 * POINTS_PER_SIDE);
    places.max_by(|&a, &b| thickness(a).total_cmp(&thickness(b)))
}

/// The heights of the upper and the lower side.
pub(super) fn sides_at(outline: &[Point], x: f64) -> Option<(f64, f64)> {
    Some(Sides::new(outline)?.at(x))
}

/// The outline of the rib under a sheeting: all centers of a circle with the radius of the sheeting
/// that stays inside the airfoil. `None` if nothing is left.
pub(super) fn without_sheeting(outline: &[Point], sheeting: f64) -> Option<Vec<Point>> {
    if sheeting <= 0.0 {
        return Some(outline.to_vec());
    }
    let sides = Sides::new(outline)?;
    let circle: Vec<Point> = spread(-1.0, 1.0, STEPS_ALONG_SHEETING)
        .map(|x| (x * sheeting, sheeting * (1.0 - x * x).max(0.0).sqrt()))
        .collect();
    let limits = |x: f64| {
        let touching = circle.iter().map(|&(dx, dy)| {
            let (upper, lower) = sides.at(x + dx);
            (upper - dy, lower + dy)
        });
        touching.fold((f64::INFINITY, f64::NEG_INFINITY), |(top, bottom), t| {
            (top.min(t.0), bottom.max(t.1))
        })
    };
    let has_room = |x: f64| {
        let (top, bottom) = limits(x);
        top > bottom
    };

    let (first, last) = (sides.start() + sheeting, sides.end() - sheeting);
    if first >= last {
        return None;
    }
    let middle = thickest_place(outline)?.clamp(first, last);
    if !has_room(middle) {
        return None;
    }
    let edge = |outside: f64| {
        if has_room(outside) {
            return outside;
        }
        let (mut inside, mut outside) = (middle, outside);
        for _ in 0..50 {
            let between = f64::midpoint(inside, outside);
            if has_room(between) {
                inside = between;
            } else {
                outside = between;
            }
        }
        inside
    };
    let places = spread(edge(first), edge(last), POINTS_PER_SIDE);
    let upper = places.clone().rev().map(|x| (x, limits(x).0));
    Some(
        upper
            .chain(places.skip(1).map(|x| (x, limits(x).1)))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use liftoff_core::airfoil::Airfoil;

    use super::*;

    fn naca(digits: u16, chord: f64) -> Vec<Point> {
        let points = Airfoil::naca_four_digit(digits, 200).coordinates;
        points.iter().map(|p| (p.x * chord, p.y * chord)).collect()
    }

    fn distance_to(outline: &[Point], point: Point) -> f64 {
        let to_line = |pair: &[Point]| {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let along = ((point.0 - a.0) * dx + (point.1 - a.1) * dy) / (dx * dx + dy * dy);
            let along = along.clamp(0.0, 1.0);
            (point.0 - a.0 - along * dx).hypot(point.1 - a.1 - along * dy)
        };
        let distances = outline.windows(2).map(to_line);
        distances.fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn a_rib_keeps_the_distance_of_the_sheeting_everywhere() {
        for digits in [12, 2412, 4409] {
            let outline = naca(digits, 200.0);
            let rib = without_sheeting(&outline, 1.5).unwrap();
            for &point in &rib {
                let distance = distance_to(&outline, point);
                assert!(
                    (distance - 1.5).abs() < 0.02,
                    "{digits} {point:?}: {distance}"
                );
            }
        }
    }

    #[test]
    fn a_sheeting_thicker_than_half_the_airfoil_leaves_nothing() {
        assert!(without_sheeting(&naca(12, 100.0), 6.1).is_none());
        assert!(without_sheeting(&naca(12, 100.0), 5.5).is_some());
    }

    #[test]
    fn without_a_sheeting_the_outline_stays() {
        let outline = naca(2412, 200.0);
        assert_eq!(without_sheeting(&outline, 0.0).unwrap(), outline);
    }

    #[test]
    fn halfway_between_two_thicknesses_is_the_mean() {
        let blend = blended(&naca(8, 1.0), &naca(16, 1.0), 0.5).unwrap();
        for x in [0.05, 0.3, 0.7] {
            let (upper, lower) = sides_at(&blend, x).unwrap();
            let expected = sides_at(&naca(12, 1.0), x).unwrap();
            assert!((upper - expected.0).abs() < 1e-4 && (lower - expected.1).abs() < 1e-4);
        }
    }

    #[test]
    fn naca_airfoils_are_thickest_at_30_percent() {
        assert!((thickest_place(&naca(12, 1.0)).unwrap() - 0.3).abs() < 0.01);
    }
}
