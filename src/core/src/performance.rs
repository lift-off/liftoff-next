use crate::airfoil::Polar;
use crate::design::WingAirfoils;
use crate::model::CalculationMode;
use crate::planform::Planform;
use crate::units::{Degrees, MetersPerSecond, Millimeters};

/// Reynolds number per m/s and mm of chord, for air near the ground.
pub(crate) const REYNOLDS_FACTOR: f64 = 70.0;

/// How fast a wing with this chord flies at the Reynolds number.
pub fn speed_at_reynolds(reynolds: f64, chord: Millimeters) -> MetersPerSecond {
    MetersPerSecond(reynolds / (REYNOLDS_FACTOR * chord.0))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Performance {
    /// For the lift coefficients 0.1 to 1.1. Empty without polars. The classic mode stops where
    /// the polars end.
    pub points: Vec<PerformancePoint>,
    pub index: PerformanceIndex,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PerformancePoint {
    pub lift_coefficient: f64,
    pub speed_m_per_s: MetersPerSecond,
    pub reynolds_at_root: f64,
    pub reynolds_at_area_bisector: f64,
    pub reynolds_at_tip: f64,
    pub profile_drag_coefficient: f64,
    pub induced_drag_coefficient: f64,
    pub fuselage_drag_coefficient: f64,
    pub horizontal_tail_drag_coefficient: f64,
    /// Total of the model.
    pub drag_coefficient: f64,
    pub glide_ratio: f64,
    pub sink_rate_m_per_s: MetersPerSecond,
    /// In the plane of symmetry, also for a V-tail.
    pub decalage_degrees: Degrees,
    /// Behind the leading edge of the wing root.
    pub center_of_pressure_mm: Millimeters,
    /// Behind the leading edge of the wing root.
    pub center_of_gravity_mm: Millimeters,
    /// The polars do not cover this point. The drag is then too low and the glide ratio too high.
    pub is_outside_polars: bool,
}

/// Compares models of different size, from FMT-Kolleg 5. Higher is better.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PerformanceIndex {
    /// Lift coefficients 0.3 to 0.9.
    pub allround: f64,
    /// Lift coefficients 0.6 to 1.0.
    pub thermal: f64,
    /// Lift coefficients 0.2 to 0.6.
    pub speed: f64,
}

pub(crate) struct Flight<'a> {
    pub planform: &'a Planform,
    pub airfoils: &'a WingAirfoils<'a>,
    pub mode: CalculationMode,
    pub wing_loading_g_per_dm2: f64,
    pub mass_g: f64,
    pub tail_arm_dm: f64,
    pub tail_chord: f64,
    /// With the real area of the tail.
    pub tail_area_ratio: f64,
    pub recommended_static_margin_percent: f64,
}

pub(crate) fn calculate(flight: &Flight) -> Performance {
    if !flight.airfoils.have_polars() {
        return Performance::default();
    }
    let mut classic_polars = ClassicPolars {
        root: flight.airfoils.root().polars.clone(),
        tip: flight.airfoils.tip().polars.clone(),
    };
    let points: Vec<_> = (1..=11)
        .map_while(|step| flight.point(f64::from(step) / 10.0, &mut classic_polars))
        .collect();
    let index = PerformanceIndex {
        allround: flight.index(&points, 0.3, 0.9),
        thermal: flight.index(&points, 0.6, 1.0),
        speed: flight.index(&points, 0.2, 0.6),
    };
    Performance { points, index }
}

/// The old Liftoff changes the polars while it reads them.
struct ClassicPolars {
    root: Vec<Polar>,
    tip: Vec<Polar>,
}

struct ProfileDrag {
    coefficient: f64,
    is_outside_polars: bool,
}

impl Flight<'_> {
    fn point(&self, lift: f64, classic_polars: &mut ClassicPolars) -> Option<PerformancePoint> {
        let planform = self.planform;
        let bisector = planform.area_bisector();
        let speed = 4.0 * (self.wing_loading_g_per_dm2 / (lift * 10.0)).sqrt();
        let reynolds = |chord: f64| REYNOLDS_FACTOR * speed * chord;

        let induced = induced_drag(planform, lift);
        let fuselage = fuselage_drag(lift);
        let tail = tail_drag(reynolds(self.tail_chord), self.tail_area_ratio);
        let other_drag = induced + fuselage + tail;

        let (profile, glide_ratio, sink_rate) = match self.mode {
            CalculationMode::Modern => {
                let profile = self.profile_drag(lift, speed);
                let glide_ratio = lift / (profile.coefficient + other_drag);
                (profile, glide_ratio, speed / glide_ratio)
            }
            CalculationMode::Classic => {
                let blend = |root: f64, tip: f64| {
                    root + 2.0 * bisector.y * (tip - root) / planform.wingspan()
                };
                let root = self.classic_profile_drag(&mut classic_polars.root, lift, speed)?;
                let tip = self.classic_profile_drag(&mut classic_polars.tip, lift, speed)?;
                let (root_total, tip_total) = (root + other_drag, tip + other_drag);
                let profile = ProfileDrag {
                    coefficient: blend(root, tip),
                    is_outside_polars: false,
                };
                (
                    profile,
                    blend(lift / root_total, lift / tip_total),
                    blend(speed * root_total / lift, speed * tip_total / lift),
                )
            }
        };

        let chord = bisector.chord;
        let zero_lift_moment =
            (self.airfoils).blend(bisector.y, |a| a.zero_lift_moment_coefficient);
        // Dubs, p. 184, as cited in the old Liftoff.
        let center_of_pressure =
            chord * (0.25 - zero_lift_moment / lift) + (planform.root_chord() - chord) / 4.0;
        let margin = self.recommended_static_margin_percent / 100.0;

        Some(PerformancePoint {
            lift_coefficient: lift,
            speed_m_per_s: MetersPerSecond(speed),
            reynolds_at_root: reynolds(planform.root_chord()),
            reynolds_at_area_bisector: reynolds(chord),
            reynolds_at_tip: reynolds(planform.tip().chord),
            profile_drag_coefficient: profile.coefficient,
            induced_drag_coefficient: induced,
            fuselage_drag_coefficient: fuselage,
            horizontal_tail_drag_coefficient: tail,
            drag_coefficient: profile.coefficient + other_drag,
            glide_ratio,
            sink_rate_m_per_s: MetersPerSecond(sink_rate),
            decalage_degrees: Degrees(self.decalage(lift)),
            center_of_pressure_mm: Millimeters(center_of_pressure),
            center_of_gravity_mm: Millimeters(center_of_pressure * (1.0 - margin)),
            is_outside_polars: profile.is_outside_polars,
        })
    }

    /// Perseke, volume 3, p. 125.
    fn decalage(&self, lift: f64) -> f64 {
        let aspect_ratio = self.planform.aspect_ratio();
        let bisector = self.planform.area_bisector();
        let zero_lift_angle = (self.airfoils).blend(bisector.y, |a| a.zero_lift_angle_degrees.0);
        let distance = aspect_ratio * bisector.chord / (200.0 * self.tail_arm_dm);
        let angle_of_attack = 9.119 * lift * (1.0 + 2.0 / aspect_ratio) + zero_lift_angle;
        let downwash = 9.119 * lift / aspect_ratio * (1.0 + (1.0 + distance.powi(2)).sqrt());
        angle_of_attack - downwash
    }

    /// `2 / S * integral of cd * c dy`, for the same lift coefficient along the wing.
    fn profile_drag(&self, lift: f64, speed: f64) -> ProfileDrag {
        const STEPS_PER_PANEL: u32 = 20;
        let mut is_outside_polars = false;
        let mut integral = 0.0;
        for (inner, outer) in self.planform.panels() {
            let width = (outer.y - inner.y) / f64::from(STEPS_PER_PANEL);
            for step in 0..STEPS_PER_PANEL {
                let t = (f64::from(step) + 0.5) / f64::from(STEPS_PER_PANEL);
                let y = inner.y + (outer.y - inner.y) * t;
                let chord = inner.chord + (outer.chord - inner.chord) * t;
                let reynolds = REYNOLDS_FACTOR * speed * chord;
                let drag = self
                    .airfoils
                    .blend(y, |a| drag_at(&a.polars, reynolds, lift).0);
                let outside = self.airfoils.blend(y, |a| {
                    f64::from(u8::from(drag_at(&a.polars, reynolds, lift).1))
                });
                is_outside_polars |= outside > 0.0;
                integral += drag * chord * width;
            }
        }
        ProfileDrag {
            coefficient: 2.0 * integral / self.planform.area(),
            is_outside_polars,
        }
    }

    /// Repeats the errors of the old Liftoff: the mean over the span instead of the area, `F1`
    /// not set for the outer panel (varianten.pas:984) and no new drag for the inner panel
    /// (varianten.pas:974). `None` where the polars end.
    fn classic_profile_drag(&self, polars: &mut [Polar], lift: f64, speed: f64) -> Option<f64> {
        let factor = REYNOLDS_FACTOR * speed;
        let root = self.planform.root_chord();
        let panel_break = self.planform.stations[1];
        let tip = self.planform.tip();

        let split_chord = polars[classic_polar_index(polars, factor * root)].reynolds / factor;
        let splits_outer_panel =
            split_chord <= root && split_chord >= tip.chord && split_chord >= panel_break.chord;
        let (chords, widths) = if splits_outer_panel {
            let split_y = panel_break.y
                + (tip.y - panel_break.y) * (panel_break.chord - split_chord)
                    / (panel_break.chord - tip.chord);
            (
                [root, panel_break.chord, split_chord],
                [
                    panel_break.y,
                    (panel_break.y - split_y).abs(),
                    tip.y - split_y,
                ],
            )
        } else {
            let middle = (root + panel_break.chord) / 2.0;
            let middle_y = panel_break.y * (root - middle) / (root - panel_break.chord);
            (
                [root, middle, panel_break.chord],
                [
                    middle_y,
                    (panel_break.y - middle_y).abs(),
                    tip.y - panel_break.y,
                ],
            )
        };

        let mut law = DragLaw::new(polars, factor * root, lift)?;
        let mut sum = widths[0] * law.mean(factor, chords[0], chords[1]);
        sum += widths[1] * law.mean(factor, chords[1], chords[2]);
        if splits_outer_panel {
            law = DragLaw::new(polars, factor * split_chord, lift)?;
        }
        sum += widths[2] * law.mean(factor, chords[1], tip.chord);
        Some(sum / tip.y)
    }

    fn index(&self, points: &[PerformancePoint], from: f64, to: f64) -> f64 {
        let covered = points
            .iter()
            .filter(|p| (from - 0.01..to + 0.01).contains(&p.lift_coefficient));
        let (glide, sink) = covered.fold((0.0, 0.0), |(glide, sink), p| {
            (glide + p.glide_ratio, sink + p.sink_rate_m_per_s.0)
        });
        if sink == 0.0 {
            return 0.0;
        }
        let value = 1000.0 * glide / (sink * self.planform.wingspan());
        let value = match self.mode {
            CalculationMode::Modern => value,
            CalculationMode::Classic => (100.0 * value).trunc() / 100.0,
        };
        value * (self.mass_g / 100.0).sqrt()
    }
}

/// Perseke, volume 3, p. 17.
pub(crate) fn induced_drag(planform: &Planform, lift: f64) -> f64 {
    let aspect_ratio = planform.aspect_ratio();
    let taper = planform.tip().chord / planform.root_chord();
    let loss_percent = taper.powi(2) * aspect_ratio.powf(0.8);
    lift.powi(2) / (std::f64::consts::PI * aspect_ratio * (100.0 - loss_percent) / 100.0)
}

/// Torunski, FMT 7/1985, p. 572.
pub(crate) fn fuselage_drag(lift: f64) -> f64 {
    0.008 * (lift - 0.3) + 0.0025
}

/// Torunski, FMT 7/1985, p. 572.
pub(crate) fn tail_drag(reynolds: f64, tail_area_ratio: f64) -> f64 {
    0.036 * (0.3_f64.powf(2.4) / 20.0 + 28.0 / reynolds.powf(0.7)) * tail_area_ratio
}

/// Drag as a power of the Reynolds number between two polars.
struct DragLaw {
    drag: f64,
    reynolds: f64,
    exponent: f64,
}

impl DragLaw {
    fn new(polars: &mut [Polar], reynolds: f64, lift: f64) -> Option<Self> {
        let upper = classic_polar_index(polars, reynolds);
        let lower = upper.checked_sub(1)?;
        let mut drag = |index: usize| {
            // The old Liftoff cuts off everything from 0.1.
            Some((10.0 * classic_drag(&mut polars[index], lift)?).fract() / 10.0)
                .filter(|&drag| drag > 0.0)
        };
        let (from_drag, to_drag) = (drag(lower)?, drag(upper)?);
        let (from, to) = (polars[lower].reynolds, polars[upper].reynolds);
        Some(Self {
            drag: from_drag,
            reynolds: from,
            exponent: (from_drag / to_drag).ln() / (to / from).ln(),
        })
    }

    /// Mean between two chords.
    fn mean(&self, reynolds_per_mm: f64, from: f64, to: f64) -> f64 {
        let power = 1.0 - self.exponent;
        self.drag
            * (self.reynolds / reynolds_per_mm).powf(self.exponent)
            * (from.powf(power) - to.powf(power))
            / ((from - to) * power)
    }
}

/// The first polar above the Reynolds number, otherwise the last one.
fn classic_polar_index(polars: &[Polar], reynolds: f64) -> usize {
    polars
        .iter()
        .position(|p| p.reynolds > reynolds)
        .unwrap_or(polars.len() - 1)
}

/// `None` for a polar without points.
fn classic_drag(polar: &mut Polar, lift: f64) -> Option<f64> {
    let points = &mut polar.points;
    let last = points.len().checked_sub(1)?;
    let is_same = |a: f64| (a - lift).abs() < 1e-9;
    if let Some(point) = points.iter().find(|p| is_same(p.lift_coefficient)) {
        return Some(point.drag_coefficient);
    }
    let lower = points.iter().rposition(|p| p.lift_coefficient <= lift);
    let upper = points.iter().position(|p| p.lift_coefficient >= lift);
    let (lower, upper) = (lower.unwrap_or(0), upper.unwrap_or(last));
    let (from, to) = (points[lower], &mut points[upper]);
    let range = to.lift_coefficient - from.lift_coefficient;
    if range == 0.0 {
        return Some(from.drag_coefficient);
    }
    // The old Liftoff raises the upper value for good if both are equal (profile.pas,
    // GetCWcalcByCA). This changes the next lift coefficients too.
    if to.drag_coefficient == from.drag_coefficient {
        to.drag_coefficient += 0.001;
    }
    let slope = (to.drag_coefficient - from.drag_coefficient) / range;
    Some(from.drag_coefficient + slope * (lift - from.lift_coefficient))
}

/// Drag coefficient, and whether the polars do not cover the point. Outside, the nearest value
/// counts.
fn drag_at(polars: &[Polar], reynolds: f64, lift: f64) -> (f64, bool) {
    let below = polars
        .iter()
        .filter(|p| p.reynolds <= reynolds && !p.points.is_empty())
        .max_by(|a, b| a.reynolds.total_cmp(&b.reynolds));
    let above = polars
        .iter()
        .filter(|p| p.reynolds >= reynolds && !p.points.is_empty())
        .min_by(|a, b| a.reynolds.total_cmp(&b.reynolds));
    match (below, above) {
        (Some(from), Some(to)) => {
            let (from_drag, from_outside) = drag_of_polar(from, lift);
            let (to_drag, to_outside) = drag_of_polar(to, lift);
            let drag = if from.reynolds == to.reynolds {
                from_drag
            } else {
                let t = (reynolds / from.reynolds).ln() / (to.reynolds / from.reynolds).ln();
                from_drag * (to_drag / from_drag).powf(t)
            };
            (drag, from_outside || to_outside)
        }
        (Some(polar), None) | (None, Some(polar)) => (drag_of_polar(polar, lift).0, true),
        (None, None) => (0.0, true),
    }
}

fn drag_of_polar(polar: &Polar, lift: f64) -> (f64, bool) {
    // A polar can turn back at maximum lift, so the first crossing counts.
    let crossing = polar.points.windows(2).find(|pair| {
        let (a, b) = (pair[0].lift_coefficient, pair[1].lift_coefficient);
        a.min(b) <= lift + 1e-9 && lift - 1e-9 <= a.max(b)
    });
    if let Some([from, to]) = crossing {
        let range = to.lift_coefficient - from.lift_coefficient;
        let t = if range == 0.0 {
            0.0
        } else {
            (lift - from.lift_coefficient) / range
        };
        let drag = from.drag_coefficient + (to.drag_coefficient - from.drag_coefficient) * t;
        return (drag, false);
    }
    let nearest = polar.points.iter().min_by(|a, b| {
        let distance = |p: &crate::airfoil::PolarPoint| (p.lift_coefficient - lift).abs();
        distance(a).total_cmp(&distance(b))
    });
    (nearest.map_or(0.0, |p| p.drag_coefficient), true)
}
