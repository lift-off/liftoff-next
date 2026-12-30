//! The motion of the model in the vertical plane, without steering and in calm air.
//!
//! The equations of motion are the usual ones, see Etkin and Reid, Dynamics of Flight, chapter 4.
//! Drag comes from the same formulas as in [`performance`](crate::performance), and the neutral
//! point from [`neutral_point`]. So a steady glide agrees with these results.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use crate::airfoil_characteristics::AirfoilCharacteristicsByName;
use crate::classic;
use crate::design::{MM2_PER_DM2, WingAirfoils, recommended_static_margin};
use crate::error::{CalculationError, Input};
use crate::model::{CalculationMode, Section, Variant};
use crate::neutral_point::neutral_point;
use crate::performance::{REYNOLDS_FACTOR, fuselage_drag, induced_drag, tail_drag};
use crate::planform::{Planform, interpolate};
use crate::units::{Degrees, Grams, Meters, MetersPerSecond, Millimeters, Percent, Seconds};
use crate::v_tail::TailDihedral;

pub const START_HEIGHT: Meters = Meters(40.0);
/// The flight ends here, if it does not reach the ground before.
pub const RANGE: Meters = Meters(170.0);

const MAX_DURATION_S: f64 = 40.0;
const TIME_STEP_S: f64 = 0.01;
const STEPS_PER_POINT: usize = 5;
const NOSE_DOWN_DEGREES: f64 = 20.0;

const AIR_DENSITY_KG_PER_M3: f64 = 1.225;
const GRAVITY_M_PER_S2: f64 = 9.81;

/// Assumed, as a share of the tail arm. Nobody knows the masses before the model is built.
const RADIUS_OF_GYRATION: f64 = 0.35;
/// Assumed. The line of Torunski would reach 0 at a low lift coefficient.
const LEAST_FUSELAGE_DRAG: f64 = 0.0015;
/// Assumed, for a thin symmetrical airfoil at a low Reynolds number.
const TAIL_STALL_LIFT: f64 = 0.75;
const STALLED_TAIL_LIFT: f64 = 0.6;
const STALLED_TAIL_SLOPE: f64 = -0.5;

const BARELY_STABLE_PERCENT: f64 = 5.0;
const LIFT_TOLERANCE: f64 = 0.08;
/// Steeper or harder ground contact is a crash.
const LANDING_ANGLE_DEGREES: f64 = 20.0;
const LANDING_SINK_RATE_M_PER_S: f64 = 3.0;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LiftAndDrag {
    pub lift_coefficient: f64,
    pub drag_coefficient: f64,
}

impl LiftAndDrag {
    fn blend(self, other: Self, t: f64) -> Self {
        let mix = |a: f64, b: f64| a + (b - a) * t;
        Self {
            lift_coefficient: mix(self.lift_coefficient, other.lift_coefficient),
            drag_coefficient: mix(self.drag_coefficient, other.drag_coefficient),
        }
    }
}

/// Lift and drag of an airfoil over the angle of attack, also after the stall.
#[derive(Debug, Clone, PartialEq)]
pub struct CoefficientTable {
    angles_of_attack_degrees: Vec<f64>,
    reynolds: Vec<f64>,
    /// One row of angles for each Reynolds number.
    rows: Vec<Vec<LiftAndDrag>>,
}

/// Keyed by the name that [`Section::airfoil`] uses.
pub type CoefficientTablesByName<'a> = BTreeMap<String, &'a CoefficientTable>;

impl CoefficientTable {
    /// Angles are measured from the chord line. Angles and Reynolds numbers are in ascending order.
    /// `rows` holds one row of angles for each Reynolds number.
    ///
    /// # Errors
    ///
    /// [`CalculationError::UnusableAirfoil`] if the sizes or the order are wrong or a value is not
    /// finite.
    pub fn new(
        angles_of_attack_degrees: Vec<f64>,
        reynolds: Vec<f64>,
        rows: Vec<Vec<LiftAndDrag>>,
    ) -> Result<Self, CalculationError> {
        let is_ascending = |values: &[f64]| {
            !values.is_empty()
                && values.iter().all(|v| v.is_finite())
                && values.windows(2).all(|pair| pair[0] < pair[1])
        };
        let is_usable = is_ascending(&angles_of_attack_degrees)
            && is_ascending(&reynolds)
            && reynolds[0] > 0.0
            && rows.len() == reynolds.len()
            && rows
                .iter()
                .all(|row| row.len() == angles_of_attack_degrees.len())
            && rows
                .iter()
                .flatten()
                .all(|c| c.lift_coefficient.is_finite() && c.drag_coefficient.is_finite());
        if !is_usable {
            return Err(CalculationError::UnusableAirfoil);
        }
        Ok(Self {
            angles_of_attack_degrees,
            reynolds,
            rows,
        })
    }

    /// Outside the table, the nearest value counts.
    fn at(&self, angle_degrees: f64, reynolds: f64) -> LiftAndDrag {
        let (angle, t_angle) = place_in(&self.angles_of_attack_degrees, angle_degrees);
        let (row, t_row) = place_in(&self.reynolds, reynolds);
        let in_row = |row: usize| {
            let row = &self.rows[row];
            row[angle].blend(row[(angle + 1).min(row.len() - 1)], t_angle)
        };
        in_row(row).blend(in_row((row + 1).min(self.rows.len() - 1)), t_row)
    }
}

/// The last value not above `at`, and how far `at` is on the way to the next one.
fn place_in(values: &[f64], at: f64) -> (usize, f64) {
    let next = values.partition_point(|&v| v <= at);
    if next == 0 {
        return (0, 0.0);
    }
    if next == values.len() {
        return (next - 1, 0.0);
    }
    let (from, to) = (values[next - 1], values[next]);
    (next - 1, (at - from) / (to - from))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// Level, at the speed of the design lift coefficient.
    Glide,
    /// The same, 20 degrees nose down.
    NoseDown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TestFlightSettings {
    /// Behind the leading edge of the wing root.
    pub center_of_gravity_mm: Millimeters,
    /// In the plane of symmetry, also for a V-tail.
    pub decalage_degrees: Degrees,
    pub mass_g: Grams,
    pub start: Start,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TestFlight {
    /// Every 0.05 s, and the last moment.
    pub points: Vec<FlightPoint>,
    pub verdict: Verdict,
    /// `None` if the model does not fly steadily with these settings.
    pub trim: Option<Trim>,
    pub static_margin_percent: Percent,
    pub ground_contact: Option<GroundContact>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightPoint {
    pub time_s: Seconds,
    pub distance_m: Meters,
    pub height_m: Meters,
    /// Nose up is positive.
    pub pitch_degrees: Degrees,
    pub speed_m_per_s: MetersPerSecond,
    pub is_stalled: bool,
}

/// The steady glide in which no moment is left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trim {
    pub lift_coefficient: f64,
    pub speed_m_per_s: MetersPerSecond,
    pub glide_ratio: f64,
    pub sink_rate_m_per_s: MetersPerSecond,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundContact {
    pub is_crash: bool,
}

/// The first one that fits counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The center of gravity lies at the neutral point or behind it.
    Unstable,
    /// Dives into the ground.
    DivesIn,
    Stalls,
    NoEquilibrium,
    BarelyStable,
    TooFast,
    TooSlow,
    Calm,
    /// Like [`Verdict::Calm`], after a start with the nose down.
    Recovers,
}

/// The aerodynamics of a variant, ready for any number of flights. Lengths in m, areas in m².
#[derive(Debug, Clone)]
pub struct TestGlider {
    wing: WingCoefficients,
    planform: Planform,
    area: f64,
    chord: f64,
    wing_center: f64,
    neutral_point: f64,
    zero_lift_moment: f64,
    tail_arm: f64,
    /// The part that works as a horizontal tail.
    tail_area_ratio: f64,
    real_tail_area_ratio: f64,
    /// Of `tail_lift`. A V-tail meets the air at a smaller angle, so it stalls later.
    tail_stall_lift: f64,
    stalled_tail_lift: f64,
    tail_chord_mm: f64,
    tail_lift_slope: f64,
    /// Radians per lift coefficient.
    downwash_slope: f64,
    design_lift: f64,
}

impl TestGlider {
    /// Needs a wing, a tail, a lift coefficient and the table of each airfoil.
    pub fn new(
        variant: &Variant,
        airfoils: &AirfoilCharacteristicsByName,
        tables: &CoefficientTablesByName,
        mode: CalculationMode,
    ) -> Result<Self, CalculationError> {
        let design_lift = variant
            .design
            .lift_coefficient
            .filter(|&lift| lift > 0.0)
            .ok_or(CalculationError::MissingInput(Input::LiftCoefficient))?;
        let margin = recommended_static_margin(variant, airfoils, mode)?;
        let stability = neutral_point(variant, airfoils, margin, mode)?;
        let sections = match mode {
            CalculationMode::Modern => variant.wing.sections.clone(),
            CalculationMode::Classic => classic::geometry_sections(variant),
        };
        let planform = Planform::new(&sections)?;
        let wing_airfoils = WingAirfoils::new(&variant.wing.sections, airfoils, mode)?;
        let zero_lift_moment = wing_airfoils.blend(planform.area_bisector().y, |a| {
            a.zero_lift_moment_coefficient
        });

        let aspect_ratio = planform.aspect_ratio();
        let chord = stability.mean_aerodynamic_chord_mm.0 / 1000.0;
        let wing_center = stability.wing_aerodynamic_center_mm.0 / 1000.0;
        let neutral_point = stability.neutral_point_mm.0 / 1000.0;
        let tail_arm = stability.tail_arm_mm.0 / 1000.0;
        let dihedral = TailDihedral::of(variant)?;
        let real_tail_area_ratio = stability.tail_area_dm2.0 * MM2_PER_DM2 / planform.area();
        let tail_area_ratio = real_tail_area_ratio * dihedral.horizontal_share();

        // Horseshoe vortex of the wing. Perseke, volume 3, p. 125, uses the same downwash.
        let half_span = planform.wingspan() / 2000.0;
        let downwash_slope =
            (1.0 + (1.0 + (half_span / tail_arm).powi(2)).sqrt()) / (2.0 * PI * aspect_ratio);
        // The tail slope that gives the neutral point of the other views.
        let wing_lift_slope = 2.0 * PI * aspect_ratio / (aspect_ratio + 2.0);
        let volume = tail_area_ratio * tail_arm / chord;
        let tail_lift_slope = (neutral_point - wing_center) / chord * wing_lift_slope
            / (volume * (1.0 - downwash_slope * wing_lift_slope));

        Ok(Self {
            wing: WingCoefficients::new(&planform, &variant.wing.sections, tables)?,
            area: planform.area() / 1e6,
            planform,
            chord,
            wing_center,
            neutral_point,
            zero_lift_moment,
            tail_arm,
            tail_area_ratio,
            real_tail_area_ratio,
            tail_stall_lift: TAIL_STALL_LIFT / dihedral.cos(),
            stalled_tail_lift: STALLED_TAIL_LIFT / dihedral.cos(),
            tail_chord_mm: stability.tail_mean_aerodynamic_chord_mm.0,
            tail_lift_slope,
            downwash_slope,
            design_lift,
        })
    }

    /// With this decalage, the model flies steadily at the design lift coefficient. `None` if the
    /// wing or the tail cannot do that.
    pub fn fitting_decalage(&self, center_of_gravity: Millimeters, mass: Grams) -> Option<Degrees> {
        let loading = Loading::new(self, center_of_gravity, mass);
        let angle = self.angle_at_design_lift(&loading)?;
        let lift = self.steady_wing(angle, &loading)?.1.lift_coefficient;
        let tail_lift = (lift * loading.lever + self.zero_lift_moment * self.chord)
            / (self.tail_area_ratio * loading.tail_lever);
        let is_possible = tail_lift.abs() < self.tail_stall_lift;
        let tail_angle = tail_lift / self.tail_lift_slope;
        let decalage = angle - self.downwash_slope * lift - tail_angle;
        is_possible.then(|| Degrees(decalage.to_degrees()))
    }

    /// # Errors
    ///
    /// [`CalculationError::UnusableSettings`] if a setting is not finite or the mass not above 0.
    pub fn fly(&self, settings: &TestFlightSettings) -> Result<TestFlight, CalculationError> {
        let TestFlightSettings {
            center_of_gravity_mm: center_of_gravity,
            decalage_degrees: decalage,
            mass_g: mass,
            start,
        } = *settings;
        let is_usable = center_of_gravity.0.is_finite()
            && decalage.0.is_finite()
            && mass.0.is_finite()
            && mass.0 > 0.0;
        if !is_usable {
            return Err(CalculationError::UnusableSettings);
        }
        let loading = Loading::new(self, center_of_gravity, mass);
        let decalage = decalage.0.to_radians();
        let (points, ground_contact) = self.simulate(&loading, decalage, start, TIME_STEP_S);
        let static_margin_percent =
            (self.neutral_point - center_of_gravity.0 / 1000.0) / self.chord * 100.0;
        let is_stable = static_margin_percent > 0.0;
        let trim = is_stable.then(|| self.trim(&loading, decalage)).flatten();
        Ok(TestFlight {
            verdict: self.verdict(&points, ground_contact, trim, static_margin_percent, start),
            points,
            trim,
            static_margin_percent: Percent(static_margin_percent),
            ground_contact,
        })
    }

    fn verdict(
        &self,
        points: &[FlightPoint],
        ground_contact: Option<GroundContact>,
        trim: Option<Trim>,
        static_margin_percent: f64,
        start: Start,
    ) -> Verdict {
        if static_margin_percent <= 0.0 {
            return Verdict::Unstable;
        }
        if ground_contact.is_some_and(|contact| contact.is_crash) {
            return Verdict::DivesIn;
        }
        if points.iter().any(|point| point.is_stalled) {
            return Verdict::Stalls;
        }
        let Some(trim) = trim else {
            return Verdict::NoEquilibrium;
        };
        let too_much_lift = trim.lift_coefficient - self.design_lift;
        match start {
            _ if static_margin_percent < BARELY_STABLE_PERCENT => Verdict::BarelyStable,
            _ if too_much_lift < -LIFT_TOLERANCE => Verdict::TooFast,
            _ if too_much_lift > LIFT_TOLERANCE => Verdict::TooSlow,
            Start::Glide => Verdict::Calm,
            Start::NoseDown => Verdict::Recovers,
        }
    }

    /// The lowest angle at which a small disturbance turns the model back.
    fn trim(&self, loading: &Loading, decalage: f64) -> Option<Trim> {
        let moment = |angle: f64| {
            let (speed, wing) = self.steady_wing(angle, loading)?;
            let tail_angle = angle - decalage - self.downwash_slope * wing.lift_coefficient;
            let tail_lift = self.tail_lift(tail_angle);
            Some((speed, wing, self.moment_arm(wing, tail_lift, loading)))
        };
        let step = 0.25_f64.to_radians();
        let first = WingCoefficients::FIRST_ANGLE_DEGREES.to_radians();
        let last = WingCoefficients::LAST_ANGLE_DEGREES.to_radians();
        let angles = (0..).map(|i| first + step * f64::from(i));
        let angles: Vec<f64> = angles.take_while(|&angle| angle < last).collect();
        let is_nose_up = |angle: f64| moment(angle).map(|(_, _, moment)| moment > 0.0);
        let pair = angles
            .windows(2)
            .find(|pair| is_nose_up(pair[0]) == Some(true) && is_nose_up(pair[1]) == Some(false))?;
        let (mut low, mut high) = (pair[0], pair[1]);
        for _ in 0..40 {
            let middle = (low + high) / 2.0;
            if is_nose_up(middle)? {
                low = middle;
            } else {
                high = middle;
            }
        }
        let (speed, wing, _) = moment(low)?;
        let glide_ratio = wing.lift_coefficient / self.drag(wing, speed);
        Some(Trim {
            lift_coefficient: wing.lift_coefficient,
            speed_m_per_s: MetersPerSecond(speed),
            glide_ratio,
            sink_rate_m_per_s: MetersPerSecond(speed / glide_ratio),
        })
    }

    /// Before the stall. `None` if the wing cannot carry that much.
    fn angle_at_design_lift(&self, loading: &Loading) -> Option<f64> {
        let speed = loading.steady_speed(self.design_lift);
        let lift = |angle: f64| self.wing.at(angle, speed).lift_coefficient;
        let mut high = self.wing.stall_angle(speed);
        let mut low = WingCoefficients::FIRST_ANGLE_DEGREES.to_radians();
        if lift(high) < self.design_lift || lift(low) > self.design_lift {
            return None;
        }
        for _ in 0..50 {
            let middle = (low + high) / 2.0;
            if lift(middle) < self.design_lift {
                low = middle;
            } else {
                high = middle;
            }
        }
        Some(high)
    }

    /// Speed and coefficients of a steady glide at an angle of attack. `None` without lift.
    fn steady_wing(&self, angle: f64, loading: &Loading) -> Option<(f64, LiftAndDrag)> {
        let mut speed = loading.steady_speed(self.design_lift);
        for _ in 0..8 {
            let lift = self.wing.at(angle, speed).lift_coefficient;
            if lift < 0.01 {
                return None;
            }
            speed = loading.steady_speed(lift);
        }
        Some((speed, self.wing.at(angle, speed)))
    }

    /// Of the whole model. Like in the performance, the lift of the tail does not count.
    fn drag(&self, wing: LiftAndDrag, speed: f64) -> f64 {
        let lift = wing.lift_coefficient;
        let elliptical = lift.powi(2) / (PI * self.planform.aspect_ratio());
        let reynolds = REYNOLDS_FACTOR * speed.max(1.0) * self.tail_chord_mm;
        wing.drag_coefficient
            + induced_drag(&self.planform, lift).max(elliptical)
            + fuselage_drag(lift).max(LEAST_FUSELAGE_DRAG)
            + tail_drag(reynolds, self.real_tail_area_ratio)
    }

    /// Upwards, per part of the area that works as a horizontal tail. `angle` is in the plane of
    /// symmetry.
    fn tail_lift(&self, angle: f64) -> f64 {
        let linear = self.tail_lift_slope * angle;
        if linear.abs() <= self.tail_stall_lift {
            return linear;
        }
        let stall_angle = self.tail_stall_lift / self.tail_lift_slope.abs();
        let stalled = self.tail_stall_lift + STALLED_TAIL_SLOPE * (angle.abs() - stall_angle);
        stalled.max(self.stalled_tail_lift).copysign(linear)
    }

    /// Pitching moment about the center of gravity, divided by dynamic pressure and wing area.
    fn moment_arm(&self, wing: LiftAndDrag, tail_lift: f64, loading: &Loading) -> f64 {
        wing.lift_coefficient * loading.lever + self.zero_lift_moment * self.chord
            - tail_lift * self.tail_area_ratio * loading.tail_lever
    }

    fn simulate(
        &self,
        loading: &Loading,
        decalage: f64,
        start: Start,
        time_step_s: f64,
    ) -> (Vec<FlightPoint>, Option<GroundContact>) {
        let mut state = self.start_state(loading, start);
        let mut points = vec![self.point(0.0, &state)];
        let steps = (MAX_DURATION_S / time_step_s).round() as usize;
        let steps_per_point = STEPS_PER_POINT * (TIME_STEP_S / time_step_s).round() as usize;
        for step in 1..=steps {
            let before = state;
            state = self.step(&before, loading, decalage, time_step_s);
            if !state.is_finite() {
                break;
            }
            let time = time_step_s * step as f64;
            if state.height <= 0.0 {
                let share = before.height / (before.height - state.height);
                let touch = before.plus(&state.plus(&before, -1.0), share);
                points.push(self.point(time - time_step_s * (1.0 - share), &touch));
                return (points, Some(touch.ground_contact()));
            }
            let is_over = state.distance >= RANGE.0 || step == steps;
            if is_over || step % steps_per_point == 0 {
                points.push(self.point(time, &state));
            }
            if is_over {
                break;
            }
        }
        (points, None)
    }

    fn start_state(&self, loading: &Loading, start: Start) -> State {
        const USUAL_ANGLE_DEGREES: f64 = 2.0;
        let speed = loading.steady_speed(self.design_lift);
        let angle = self
            .angle_at_design_lift(loading)
            .unwrap_or(USUAL_ANGLE_DEGREES.to_radians());
        let path = match start {
            Start::Glide => 0.0,
            Start::NoseDown => -NOSE_DOWN_DEGREES.to_radians() - angle,
        };
        State {
            distance: 0.0,
            height: START_HEIGHT.0,
            forward: speed * path.cos(),
            up: speed * path.sin(),
            pitch: path + angle,
            pitch_rate: 0.0,
            downwash: self.downwash_slope * self.wing.at(angle, speed).lift_coefficient,
        }
    }

    /// Runge-Kutta of fourth order.
    fn step(&self, state: &State, loading: &Loading, decalage: f64, dt: f64) -> State {
        let change = |state: &State| self.change(state, loading, decalage);
        let k1 = change(state);
        let k2 = change(&state.plus(&k1, dt / 2.0));
        let k3 = change(&state.plus(&k2, dt / 2.0));
        let k4 = change(&state.plus(&k3, dt));
        state
            .plus(&k1, dt / 6.0)
            .plus(&k2, dt / 3.0)
            .plus(&k3, dt / 3.0)
            .plus(&k4, dt / 6.0)
    }

    /// The change of each value per second.
    fn change(&self, state: &State, loading: &Loading, decalage: f64) -> State {
        const LEAST_SPEED_M_PER_S: f64 = 0.5;
        let speed = state.speed();
        let angle = state.angle_of_attack();
        let wing = self.wing.at(angle, speed);
        let force = AIR_DENSITY_KG_PER_M3 / 2.0 * speed.powi(2) * self.area;
        let (lift, drag) = (
            force * wing.lift_coefficient,
            force * self.drag(wing, speed),
        );
        let path = state.path_angle();
        let tail_speed = state.pitch_rate * loading.tail_lever / speed.max(LEAST_SPEED_M_PER_S);
        let tail_lift = self.tail_lift(angle - decalage - state.downwash + tail_speed);
        let steady_downwash = self.downwash_slope * wing.lift_coefficient;
        State {
            distance: state.forward,
            height: state.up,
            forward: -(drag * path.cos() + lift * path.sin()) / loading.mass,
            up: (lift * path.cos() - drag * path.sin()) / loading.mass - GRAVITY_M_PER_S2,
            pitch: state.pitch_rate,
            pitch_rate: force * self.moment_arm(wing, tail_lift, loading) / loading.inertia,
            // The air needs this time from the wing to the tail.
            downwash: (steady_downwash - state.downwash) * speed / self.tail_arm,
        }
    }

    fn point(&self, time: f64, state: &State) -> FlightPoint {
        let speed = state.speed();
        FlightPoint {
            time_s: Seconds(time),
            distance_m: Meters(state.distance),
            height_m: Meters(state.height),
            pitch_degrees: Degrees(state.pitch.to_degrees()),
            speed_m_per_s: MetersPerSecond(speed),
            is_stalled: state.angle_of_attack() > self.wing.stall_angle(speed),
        }
    }
}

/// What the settings decide.
struct Loading {
    mass: f64,
    inertia: f64,
    weight_per_area: f64,
    /// Center of gravity behind the aerodynamic center of the wing.
    lever: f64,
    /// Center of gravity to the aerodynamic center of the tail.
    tail_lever: f64,
}

impl Loading {
    fn new(glider: &TestGlider, center_of_gravity: Millimeters, mass: Grams) -> Self {
        let mass = mass.0 / 1000.0;
        let lever = center_of_gravity.0 / 1000.0 - glider.wing_center;
        Self {
            mass,
            inertia: mass * (RADIUS_OF_GYRATION * glider.tail_arm).powi(2),
            weight_per_area: mass * GRAVITY_M_PER_S2 / glider.area,
            lever,
            tail_lever: glider.tail_arm - lever,
        }
    }

    fn steady_speed(&self, lift: f64) -> f64 {
        (2.0 * self.weight_per_area / (AIR_DENSITY_KG_PER_M3 * lift)).sqrt()
    }
}

/// Also used for the change per second. In m, s and radians.
#[derive(Debug, Clone, Copy)]
struct State {
    distance: f64,
    height: f64,
    forward: f64,
    up: f64,
    pitch: f64,
    pitch_rate: f64,
    downwash: f64,
}

impl State {
    fn plus(&self, change: &Self, factor: f64) -> Self {
        Self {
            distance: self.distance + change.distance * factor,
            height: self.height + change.height * factor,
            forward: self.forward + change.forward * factor,
            up: self.up + change.up * factor,
            pitch: self.pitch + change.pitch * factor,
            pitch_rate: self.pitch_rate + change.pitch_rate * factor,
            downwash: self.downwash + change.downwash * factor,
        }
    }

    fn is_finite(&self) -> bool {
        [
            self.distance,
            self.height,
            self.forward,
            self.up,
            self.pitch,
            self.pitch_rate,
            self.downwash,
        ]
        .iter()
        .all(|value| value.is_finite())
    }

    fn speed(&self) -> f64 {
        self.forward.hypot(self.up)
    }

    fn path_angle(&self) -> f64 {
        self.up.atan2(self.forward)
    }

    /// From -180 to 180 degrees.
    fn angle_of_attack(&self) -> f64 {
        (self.pitch - self.path_angle() + PI).rem_euclid(2.0 * PI) - PI
    }

    fn ground_contact(&self) -> GroundContact {
        let is_steep = self.path_angle() < -LANDING_ANGLE_DEGREES.to_radians();
        GroundContact {
            is_crash: is_steep || -self.up > LANDING_SINK_RATE_M_PER_S,
        }
    }
}

/// Lift and profile drag of the whole wing over its angle of attack and the speed.
#[derive(Debug, Clone)]
struct WingCoefficients {
    speeds: Vec<f64>,
    columns: Vec<SpeedColumn>,
    aspect_ratio: f64,
}

#[derive(Debug, Clone)]
struct SpeedColumn {
    coefficients: Vec<LiftAndDrag>,
    /// The highest lift before it falls.
    stall_angle: f64,
}

impl WingCoefficients {
    const FIRST_ANGLE_DEGREES: f64 = -12.0;
    const LAST_ANGLE_DEGREES: f64 = 20.0;
    const ANGLE_STEP_DEGREES: f64 = 0.5;
    const ANGLE_COUNT: usize = 65;
    const SPEED_COUNT: u32 = 20;
    const FIRST_SPEED_M_PER_S: f64 = 2.0;
    const LAST_SPEED_M_PER_S: f64 = 70.0;
    const STRIPS_PER_PANEL: u32 = 8;

    fn new(
        planform: &Planform,
        sections: &[Section],
        tables: &CoefficientTablesByName,
    ) -> Result<Self, CalculationError> {
        let mut stations = Vec::new();
        for section in sections {
            if let Some(name) = &section.airfoil {
                let table = tables
                    .get(name)
                    .ok_or_else(|| CalculationError::UnknownAirfoil(name.clone()))?;
                stations.push((section.position_mm.0, *table));
            }
        }
        if stations.is_empty() {
            return Err(CalculationError::MissingInput(Input::Airfoil));
        }
        let growth = Self::LAST_SPEED_M_PER_S / Self::FIRST_SPEED_M_PER_S;
        let speeds: Vec<f64> = (0..Self::SPEED_COUNT)
            .map(|i| {
                let share = f64::from(i) / f64::from(Self::SPEED_COUNT - 1);
                Self::FIRST_SPEED_M_PER_S * growth.powf(share)
            })
            .collect();
        let columns = speeds
            .iter()
            .map(|&speed| Self::column(planform, &stations, speed))
            .collect();
        Ok(Self {
            speeds,
            columns,
            aspect_ratio: planform.aspect_ratio(),
        })
    }

    fn angle_degrees(index: usize) -> f64 {
        Self::FIRST_ANGLE_DEGREES + Self::ANGLE_STEP_DEGREES * index as f64
    }

    /// The mean over the area. The chord lines are parallel, because the files have no twist.
    fn column(
        planform: &Planform,
        stations: &[(f64, &CoefficientTable)],
        speed: f64,
    ) -> SpeedColumn {
        let mut sums = vec![LiftAndDrag::default(); Self::ANGLE_COUNT];
        for (inner, outer) in planform.panels() {
            for strip in 0..Self::STRIPS_PER_PANEL {
                let t = (f64::from(strip) + 0.5) / f64::from(Self::STRIPS_PER_PANEL);
                let y = inner.y + (outer.y - inner.y) * t;
                let chord = inner.chord + (outer.chord - inner.chord) * t;
                let width = (outer.y - inner.y) / f64::from(Self::STRIPS_PER_PANEL);
                let share = 2.0 * chord * width / planform.area();
                let reynolds = REYNOLDS_FACTOR * speed * chord;
                let (from, to, blend) = neighbors(stations, y);
                for (index, sum) in sums.iter_mut().enumerate() {
                    let angle = Self::angle_degrees(index);
                    let mut value = from.at(angle, reynolds);
                    if blend > 0.0 {
                        value = value.blend(to.at(angle, reynolds), blend);
                    }
                    sum.lift_coefficient += value.lift_coefficient * share;
                    sum.drag_coefficient += value.drag_coefficient * share;
                }
            }
        }
        Self::finite_wing(&sums, planform.aspect_ratio())
    }

    /// The wing needs a larger angle than its airfoil. Prandtl, for an elliptical lift
    /// distribution.
    fn finite_wing(airfoil: &[LiftAndDrag], aspect_ratio: f64) -> SpeedColumn {
        let induced = |c: &LiftAndDrag| (c.lift_coefficient / (PI * aspect_ratio)).to_degrees();
        let angles: Vec<f64> = airfoil
            .iter()
            .enumerate()
            .map(|(index, c)| Self::angle_degrees(index) + induced(c))
            .collect();
        let over_angle = |value: fn(&LiftAndDrag) -> f64| -> Vec<(f64, f64)> {
            angles
                .iter()
                .copied()
                .zip(airfoil.iter().map(value))
                .collect()
        };
        let lift = over_angle(|c| c.lift_coefficient);
        let drag = over_angle(|c| c.drag_coefficient);
        let coefficients: Vec<LiftAndDrag> = (0..Self::ANGLE_COUNT)
            .map(|index| LiftAndDrag {
                lift_coefficient: interpolate(&lift, Self::angle_degrees(index)),
                drag_coefficient: interpolate(&drag, Self::angle_degrees(index)),
            })
            .collect();
        SpeedColumn {
            stall_angle: stall_angle_degrees(&coefficients).to_radians(),
            coefficients,
        }
    }

    /// Angle in radians.
    fn at(&self, angle: f64, speed: f64) -> LiftAndDrag {
        let angle_degrees = angle.to_degrees();
        let end = angle_degrees.clamp(Self::FIRST_ANGLE_DEGREES, Self::LAST_ANGLE_DEGREES);
        let place = (end - Self::FIRST_ANGLE_DEGREES) / Self::ANGLE_STEP_DEGREES;
        let index = (place as usize).min(Self::ANGLE_COUNT - 2);
        let (column, t) = place_in(&self.speeds, speed);
        let in_column = |column: usize| {
            let values = &self.columns[column].coefficients;
            values[index].blend(values[index + 1], place - index as f64)
        };
        let next = (column + 1).min(self.columns.len() - 1);
        let at_end = in_column(column).blend(in_column(next), t);
        if end == angle_degrees {
            at_end
        } else {
            self.beyond_table(at_end, end.to_radians(), angle)
        }
    }

    /// The wing becomes a flat plate. Drag of a plate across the flow from Viterna and Corrigan,
    /// Fixed pitch rotor performance of large horizontal axis wind turbines, NASA 1982.
    fn beyond_table(&self, at_end: LiftAndDrag, end: f64, angle: f64) -> LiftAndDrag {
        let plate_drag = 1.11 + 0.018 * self.aspect_ratio.min(50.0);
        let more_drag = plate_drag * (angle.sin().powi(2) - end.sin().powi(2));
        LiftAndDrag {
            lift_coefficient: at_end.lift_coefficient * (2.0 * angle).sin() / (2.0 * end).sin(),
            drag_coefficient: (at_end.drag_coefficient + more_drag)
                .max(at_end.drag_coefficient.min(0.02)),
        }
    }

    fn stall_angle(&self, speed: f64) -> f64 {
        let (column, t) = place_in(&self.speeds, speed);
        let next = (column + 1).min(self.columns.len() - 1);
        let (from, to) = (
            self.columns[column].stall_angle,
            self.columns[next].stall_angle,
        );
        from + (to - from) * t
    }
}

/// The airfoils on both sides of a place, and how far it is on the way to the outer one.
fn neighbors<'a>(
    stations: &[(f64, &'a CoefficientTable)],
    y: f64,
) -> (&'a CoefficientTable, &'a CoefficientTable, f64) {
    let last = stations.len() - 1;
    match stations.iter().position(|station| station.0 > y) {
        None => (stations[last].1, stations[last].1, 0.0),
        Some(0) => (stations[0].1, stations[0].1, 0.0),
        Some(next) => {
            let (from, to) = (stations[next - 1], stations[next]);
            (from.1, to.1, (y - from.0) / (to.0 - from.0))
        }
    }
}

/// Where the lift is highest before it clearly falls. At low Reynolds numbers it can dip a little
/// long before the stall.
fn stall_angle_degrees(coefficients: &[LiftAndDrag]) -> f64 {
    const CLEAR_FALL: f64 = 0.02;
    let mut best = 0;
    for (index, value) in coefficients.iter().enumerate() {
        let highest = coefficients[best].lift_coefficient;
        if value.lift_coefficient > highest {
            best = index;
        } else if highest > 0.0 && value.lift_coefficient < highest - CLEAR_FALL {
            break;
        }
    }
    WingCoefficients::angle_degrees(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::airfoil_characteristics::AirfoilCharacteristics;
    use crate::model::{DesignInputs, HorizontalTail, NeutralPointInputs, SparInputs, Wing};

    const MODE: CalculationMode = CalculationMode::Modern;
    const MASS: Grams = Grams(2000.0);

    fn section(position: f64, chord: f64) -> Section {
        Section {
            position_mm: Millimeters(position),
            chord_mm: Millimeters(chord),
            airfoil: Some("A".to_owned()),
            ..Section::default()
        }
    }

    fn variant(wing: Vec<Section>, tail_chord: f64) -> Variant {
        Variant {
            name: String::new(),
            wing: Wing { sections: wing },
            horizontal_tail: Some(HorizontalTail {
                distance_from_wing_mm: Millimeters(850.0),
                sections: vec![section(0.0, tail_chord), section(300.0, tail_chord)],
            }),
            v_tail_opening_angle_degrees: None,
            design: DesignInputs {
                lift_coefficient: Some(0.5),
                ..DesignInputs::default()
            },
            neutral_point: NeutralPointInputs::default(),
            spar: SparInputs::default(),
            wing_joiner: None,
            legacy_panel_break: None,
        }
    }

    /// Thin airfoil theory with 2 degrees of camber and a stall at 12 degrees.
    fn table() -> CoefficientTable {
        let angles: Vec<f64> = (-12..=20).map(f64::from).collect();
        let row = |drag: f64| {
            let value = |angle: &f64| {
                let lift = 0.105 * (angle.min(12.0) + 2.0) - 0.06 * (angle - 12.0).max(0.0);
                LiftAndDrag {
                    lift_coefficient: lift,
                    drag_coefficient: drag
                        + 0.01 * (lift - 0.4).powi(2)
                        + 0.03 * (angle - 12.0).max(0.0),
                }
            };
            angles.iter().map(value).collect()
        };
        let rows = vec![row(0.02), row(0.01)];
        CoefficientTable::new(angles.clone(), vec![30_000.0, 300_000.0], rows).unwrap()
    }

    fn try_glider(variant: &Variant) -> Result<TestGlider, CalculationError> {
        let characteristics = AirfoilCharacteristics {
            zero_lift_angle_degrees: Degrees(-2.0),
            zero_lift_moment_coefficient: -0.05,
            polars: Vec::new(),
        };
        let table = table();
        TestGlider::new(
            variant,
            &BTreeMap::from([("A".to_owned(), characteristics)]),
            &BTreeMap::from([("A".to_owned(), &table)]),
            MODE,
        )
    }

    fn glider() -> TestGlider {
        let wing = vec![
            section(0.0, 200.0),
            section(900.0, 180.0),
            section(1500.0, 110.0),
        ];
        try_glider(&variant(wing, 110.0)).unwrap()
    }

    /// With this share of the mean chord between center of gravity and neutral point.
    fn center(glider: &TestGlider, margin_percent: f64) -> Millimeters {
        Millimeters(1000.0 * (glider.neutral_point - margin_percent / 100.0 * glider.chord))
    }

    fn settings(center: Millimeters, decalage: Degrees, start: Start) -> TestFlightSettings {
        TestFlightSettings {
            center_of_gravity_mm: center,
            decalage_degrees: decalage,
            mass_g: MASS,
            start,
        }
    }

    #[test]
    fn trim_and_fitting_decalage_are_inverse() {
        let glider = glider();
        for margin in [6.0, 10.0, 15.0, 25.0] {
            let center = center(&glider, margin);
            let decalage = glider.fitting_decalage(center, MASS).unwrap();
            let flight = glider
                .fly(&settings(center, decalage, Start::Glide))
                .unwrap();
            let lift = flight.trim.unwrap().lift_coefficient;
            assert!((lift - 0.5).abs() < 0.001, "{margin}: {lift}");
            assert!((flight.static_margin_percent.0 - margin).abs() < 1e-9);
            assert_eq!(flight.verdict, Verdict::Calm);
        }
    }

    /// The tail that works the same has a larger real area, and its halves stall later.
    #[test]
    fn a_v_tail_flies_like_the_horizontal_tail_it_replaces() {
        let wing = || vec![section(0.0, 200.0), section(1500.0, 110.0)];
        let flat = try_glider(&variant(wing(), 110.0)).unwrap();
        let mut raised = variant(wing(), 110.0 / 0.75);
        raised.v_tail_opening_angle_degrees = Some(Degrees(120.0));
        for section in &mut raised.horizontal_tail.as_mut().unwrap().sections {
            section.sweep_offset_mm = Some(Millimeters(0.0));
        }
        let raised = try_glider(&raised).unwrap();
        assert!((raised.tail_area_ratio - flat.tail_area_ratio).abs() < 1e-12);
        assert!((raised.real_tail_area_ratio * 0.75 - flat.tail_area_ratio).abs() < 1e-12);
        let largest_force = |glider: &TestGlider| glider.tail_stall_lift * glider.tail_area_ratio;
        // The normal force of each half stalls as usual, and only its vertical part counts.
        let expected = TAIL_STALL_LIFT * raised.real_tail_area_ratio * 30_f64.to_radians().cos();
        assert!((largest_force(&raised) - expected).abs() < 1e-12);

        let center = center(&raised, 12.0);
        let decalage = raised.fitting_decalage(center, MASS).unwrap();
        let flight = raised
            .fly(&settings(center, decalage, Start::Glide))
            .unwrap();
        assert!((flight.trim.unwrap().lift_coefficient - 0.5).abs() < 0.001);
        assert_eq!(flight.verdict, Verdict::Calm);
    }

    #[test]
    fn a_disturbance_dies_out_only_ahead_of_the_neutral_point() {
        let glider = glider();
        let moment_change = |margin: f64| {
            let loading = Loading::new(&glider, center(&glider, margin), MASS);
            let decalage = 2.0_f64.to_radians();
            let moment = |angle: f64| {
                let wing = glider.wing.at(angle, 12.0);
                let tail = angle - decalage - glider.downwash_slope * wing.lift_coefficient;
                glider.moment_arm(wing, glider.tail_lift(tail), &loading)
            };
            moment(4.0_f64.to_radians()) - moment(3.0_f64.to_radians())
        };
        assert!(moment_change(8.0) < 0.0);
        assert!(moment_change(-8.0) > 0.0);
        let behind = settings(center(&glider, -1.0), Degrees(0.0), Start::Glide);
        let flight = glider.fly(&behind).unwrap();
        assert_eq!((flight.verdict, flight.trim), (Verdict::Unstable, None));
    }

    #[test]
    fn a_forward_center_of_gravity_makes_the_model_faster() {
        let glider = glider();
        let decalage = glider
            .fitting_decalage(center(&glider, 12.0), MASS)
            .unwrap();
        let speed = |margin: f64| {
            let settings = settings(center(&glider, margin), decalage, Start::Glide);
            let trim = glider.fly(&settings).unwrap().trim;
            trim.unwrap().speed_m_per_s.0
        };
        assert!(speed(18.0) > speed(15.0) && speed(15.0) > speed(12.0));
    }

    #[test]
    fn a_heavier_model_flies_the_same_glide_faster() {
        let glider = glider();
        let center = center(&glider, 12.0);
        let decalage = glider.fitting_decalage(center, MASS).unwrap();
        let trim = |mass: f64| {
            let settings = TestFlightSettings {
                mass_g: Grams(mass),
                ..settings(center, decalage, Start::Glide)
            };
            glider.fly(&settings).unwrap().trim.unwrap()
        };
        let (light, heavy) = (trim(2000.0), trim(2880.0));
        assert!((heavy.speed_m_per_s.0 / light.speed_m_per_s.0 - 1.2).abs() < 0.02);
        // Only the higher Reynolds number helps.
        assert!((1.0..1.08).contains(&(heavy.glide_ratio / light.glide_ratio)));
    }

    #[test]
    fn energy_never_rises() {
        let glider = glider();
        for decalage in [-1.0, 1.0, 3.0, 6.0] {
            for start in [Start::Glide, Start::NoseDown] {
                let settings = settings(center(&glider, 12.0), Degrees(decalage), start);
                let points = glider.fly(&settings).unwrap().points;
                let energy = |p: &FlightPoint| {
                    GRAVITY_M_PER_S2 * p.height_m.0 + p.speed_m_per_s.0.powi(2) / 2.0
                };
                assert!(
                    points
                        .windows(2)
                        .all(|p| energy(&p[1]) <= energy(&p[0]) + 1e-6)
                );
            }
        }
    }

    #[test]
    fn half_the_time_step_gives_the_same_path() {
        let glider = glider();
        for (margin, decalage) in [(12.0, 3.0), (12.0, 6.0), (12.0, -1.0)] {
            let loading = Loading::new(&glider, center(&glider, margin), MASS);
            let decalage = f64::to_radians(decalage);
            let end = |step| {
                let (points, _) = glider.simulate(&loading, decalage, Start::NoseDown, step);
                let last = points.last().unwrap();
                (last.distance_m.0, last.height_m.0)
            };
            let (coarse, fine) = (end(TIME_STEP_S), end(TIME_STEP_S / 2.0));
            assert!((coarse.0 - fine.0).abs() < 0.3, "{coarse:?} {fine:?}");
            assert!((coarse.1 - fine.1).abs() < 0.1, "{coarse:?} {fine:?}");
        }
    }

    /// Lanchester's phugoid takes pi * sqrt(2) * V / g at a constant angle of attack. In a curved
    /// path, the tail damps the rotation, which changes the angle of attack. That lengthens the
    /// oscillation by the root of maneuver margin over static margin.
    #[test]
    fn the_slow_oscillation_agrees_with_lanchester() {
        let glider = glider();
        let center = center(&glider, 12.0);
        let decalage = glider.fitting_decalage(center, MASS).unwrap();
        let settings = settings(center, decalage, Start::NoseDown);
        let speed = glider.fly(&settings).unwrap().trim.unwrap().speed_m_per_s.0;
        let loading = Loading::new(&glider, center, MASS);
        let static_margin = (glider.neutral_point - center.0 / 1000.0) / glider.chord;
        let tail_volume = glider.tail_area_ratio * loading.tail_lever / glider.chord;
        let damping = AIR_DENSITY_KG_PER_M3 * glider.area * loading.tail_lever
            / (2.0 * loading.mass)
            * glider.tail_lift_slope
            * tail_volume;
        let lanchester = PI * 2.0_f64.sqrt() * speed / GRAVITY_M_PER_S2;
        let expected = lanchester * ((static_margin + damping) / static_margin).sqrt();
        let mut state = glider.start_state(&loading, Start::NoseDown);
        let mut peaks = Vec::new();
        for step in 0..2500 {
            let next = glider.step(&state, &loading, decalage.0.to_radians(), TIME_STEP_S);
            if state.up > 0.0 && next.up <= 0.0 {
                peaks.push(TIME_STEP_S * f64::from(step));
            }
            state = next;
        }
        let period = peaks[1] - peaks[0];
        assert!(
            (0.9..1.1).contains(&(period / expected)),
            "{period} instead of {expected}"
        );
    }

    #[test]
    fn unusual_inputs_end_without_a_panic() {
        let glider = glider();
        for center in [-5000.0, -100.0, 0.0, 80.0, 300.0, 850.0, 5000.0] {
            for decalage in [-1000.0, -20.0, 0.0, 20.0, 1000.0] {
                for mass in [0.001, 50.0, 1e6] {
                    let settings = TestFlightSettings {
                        center_of_gravity_mm: Millimeters(center),
                        decalage_degrees: Degrees(decalage),
                        mass_g: Grams(mass),
                        start: Start::NoseDown,
                    };
                    let flight = glider.fly(&settings).unwrap();
                    assert!(flight.points.iter().all(|p| p.height_m.0.is_finite()));
                    glider.fitting_decalage(settings.center_of_gravity_mm, settings.mass_g);
                }
            }
        }
        for mass in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let settings = TestFlightSettings {
                mass_g: Grams(mass),
                ..settings(Millimeters(80.0), Degrees(2.0), Start::Glide)
            };
            assert_eq!(
                glider.fly(&settings),
                Err(CalculationError::UnusableSettings)
            );
        }
        // A tail that is larger than the wing, a very short and a very long wing.
        for (span, chord, tail_chord) in [
            (400.0, 200.0, 900.0),
            (450.0, 200.0, 90.0),
            (9000.0, 60.0, 20.0),
        ] {
            let wing = vec![section(0.0, chord), section(span, chord)];
            if let Ok(glider) = try_glider(&variant(wing, tail_chord)) {
                let settings = settings(Millimeters(60.0), Degrees(2.0), Start::Glide);
                glider.fly(&settings).unwrap();
            }
        }
    }

    #[test]
    fn missing_inputs_are_named() {
        let wing = || vec![section(0.0, 200.0), section(1500.0, 150.0)];
        let mut without_tail = variant(wing(), 110.0);
        without_tail.horizontal_tail = None;
        assert_eq!(
            try_glider(&without_tail).err(),
            Some(CalculationError::MissingInput(Input::HorizontalTail))
        );
        let mut without_lift = variant(wing(), 110.0);
        without_lift.design.lift_coefficient = None;
        assert_eq!(
            try_glider(&without_lift).err(),
            Some(CalculationError::MissingInput(Input::LiftCoefficient))
        );
        assert!(CoefficientTable::new(vec![1.0, 0.0], vec![1e5], Vec::new()).is_err());
    }
}
