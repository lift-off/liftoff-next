use std::collections::BTreeMap;

use liftoff_core::airfoil::{Airfoil, Coordinate, Polar, PolarPoint};
use liftoff_core::airfoil_characteristics::{AirfoilCharacteristics, AirfoilCharacteristicsByName};
use liftoff_core::design::{Design, design_model};
use liftoff_core::error::{CalculationError, Input};
use liftoff_core::model::{
    CalculationMode, DesignInputs, HorizontalTail, NeutralPointInputs, Section, SparInputs,
    Variant, Wing, WingJoinerShape,
};
use liftoff_core::neutral_point::{NeutralPoint, neutral_point};
use liftoff_core::performance::PerformancePoint;
use liftoff_core::spar::{JoinerSizes, SparStation, spar};
use liftoff_core::spar_build::{RovingCut, laid_rovings, roving_cuts};
use liftoff_core::suggestion::suggest;
use liftoff_core::units::{Degrees, Grams, GramsPerSquareDecimeter, Millimeters, Percent};

const MODERN: CalculationMode = CalculationMode::Modern;

fn section(position: f64, chord: f64, sweep_offset: f64) -> Section {
    Section {
        position_mm: Millimeters(position),
        chord_mm: Millimeters(chord),
        sweep_offset_mm: Some(Millimeters(sweep_offset)),
        airfoil: Some("A".to_owned()),
        thickness_percent: Some(Percent(10.0)),
        spar_width_mm: Some(Millimeters(15.0)),
    }
}

fn variant(sections: Vec<Section>) -> Variant {
    Variant {
        name: "Test".to_owned(),
        wing: Wing { sections },
        horizontal_tail: Some(HorizontalTail {
            distance_from_wing_mm: Millimeters(900.0),
            sections: vec![section(0.0, 120.0, 0.0), section(250.0, 90.0, 10.0)],
        }),
        v_tail_opening_angle_degrees: None,
        design: DesignInputs {
            wing_loading_g_per_dm2: Some(GramsPerSquareDecimeter(40.0)),
            static_margin_percent: Some(Percent(15.0)),
            mass_without_wing_g: None,
            lift_coefficient: Some(0.5),
            tail_arm_mm: Some(Millimeters(900.0)),
            ..DesignInputs::default()
        },
        neutral_point: NeutralPointInputs::default(),
        spar: SparInputs::default(),
        wing_joiner: Some(WingJoinerShape::Round),
        legacy_panel_break: None,
    }
}

fn tapered_wing() -> Vec<Section> {
    vec![section(0.0, 200.0, 0.0), section(1500.0, 100.0, 25.0)]
}

#[test]
fn thickness_and_camber_come_from_the_outline() {
    let points = [
        (1.0, 0.0),
        (0.4, 0.08),
        (0.0, 0.0),
        (0.3, -0.03),
        (1.0, 0.0),
    ];
    let airfoil = Airfoil {
        coordinates: points.map(|(x, y)| Coordinate { x, y }).to_vec(),
        polars: Vec::new(),
    };
    // At 40 % of the chord the lower side is 0.03 * 6 / 7 below.
    let lower = 0.03 * 6.0 / 7.0;
    let thickness = airfoil.thickness_percent().unwrap().0;
    assert!((thickness - 100.0 * (0.08 + lower)).abs() < 1e-9);
    let camber = airfoil.camber_percent().unwrap().0;
    assert!((camber - 50.0 * (0.08 - lower)).abs() < 1e-9);
    assert_eq!(Airfoil::default().thickness_percent(), None);
}

/// The same drag at every Reynolds number, for lift coefficients from 0 to 0.8.
fn airfoils(drag: f64) -> AirfoilCharacteristicsByName {
    let polar = |reynolds| Polar {
        reynolds,
        points: [0.0, 0.8]
            .map(|lift_coefficient| PolarPoint {
                lift_coefficient,
                drag_coefficient: drag,
            })
            .to_vec(),
    };
    let airfoil = AirfoilCharacteristics {
        zero_lift_angle_degrees: Degrees(-2.0),
        zero_lift_moment_coefficient: -0.05,
        polars: vec![polar(10_000.0), polar(5_000_000.0)],
    };
    BTreeMap::from([("A".to_owned(), airfoil)])
}

fn design(sections: Vec<Section>) -> Design {
    design_model(&variant(sections), &airfoils(0.01), MODERN).unwrap()
}

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} instead of {expected}"
    );
}

fn naca_2412() -> Airfoil {
    let (camber, position, thickness) = (0.02, 0.4, 0.12);
    let camber_line = |x: f64| {
        if x < position {
            camber / f64::powi(position, 2) * (2.0 * position * x - x * x)
        } else {
            camber / f64::powi(1.0 - position, 2)
                * (1.0 - 2.0 * position + 2.0 * position * x - x * x)
        }
    };
    let half_thickness = |x: f64| {
        5.0 * thickness
            * (0.2969 * x.sqrt() - 0.126 * x - 0.3516 * x.powi(2) + 0.2843 * x.powi(3)
                - 0.1036 * x.powi(4))
    };
    // Thickness is added vertically, so that the camber line is exact.
    let point = |step: i32| {
        let x = (1.0 - (std::f64::consts::PI * f64::from(step.abs()) / 40.0).cos()) / 2.0;
        let y = camber_line(x) + f64::from(step.signum()) * half_thickness(x);
        Coordinate { x, y }
    };
    Airfoil {
        coordinates: (-40..=40).rev().map(point).collect(),
        polars: Vec::new(),
    }
}

/// Thin airfoil theory gives -2.077 degrees and -0.0531 for the NACA 24xx camber line, see
/// Abbott and von Doenhoff, Theory of Wing Sections, chapter 4.
#[test]
fn zero_lift_values_agree_with_thin_airfoil_theory() {
    let airfoil = AirfoilCharacteristics::new(&naca_2412(), MODERN).unwrap();
    assert_close(airfoil.zero_lift_angle_degrees.0, -2.077, 0.01);
    assert_close(airfoil.zero_lift_moment_coefficient, -0.0531, 0.0003);
}

#[test]
fn a_tilted_outline_gives_the_same_zero_lift_values_and_camber() {
    let straight = naca_2412();
    let mut tilted = straight.clone();
    for point in &mut tilted.coordinates {
        point.y += 0.01 - 0.03 * point.x;
    }
    let values = |airfoil: &Airfoil| {
        let characteristics = AirfoilCharacteristics::new(airfoil, MODERN).unwrap();
        [
            characteristics.zero_lift_angle_degrees.0,
            characteristics.zero_lift_moment_coefficient,
            airfoil.camber_percent().unwrap().0,
        ]
    };
    for (actual, expected) in values(&tilted).into_iter().zip(values(&straight)) {
        assert_close(actual, expected, 1e-9);
    }
}

#[test]
fn an_airfoil_without_two_sides_is_an_error() {
    let mut airfoil = naca_2412();
    airfoil.coordinates.truncate(3);
    for mode in [MODERN, CalculationMode::Classic] {
        let result = AirfoilCharacteristics::new(&airfoil, mode);
        assert_eq!(result, Err(CalculationError::UnusableAirfoil));
    }
}

#[test]
fn a_tapered_wing_has_the_textbook_dimensions() {
    let wing = design(tapered_wing()).wing;
    assert_close(wing.area_dm2.0, 45.0, 1e-9);
    assert_close(wing.aspect_ratio, 20.0, 1e-9);
    assert_close(wing.effective_taper_ratio, 0.5, 1e-9);
    // c² is the mean of the squares of both ends where the area is halved.
    assert_close(wing.area_bisecting_chord_mm.0, 25_000.0_f64.sqrt(), 1e-9);

    let wing = variant(tapered_wing());
    let result = neutral_point(&wing, &airfoils(0.01), Percent(10.0), MODERN).unwrap();
    // 2/3 * root * (1 + t + t²) / (1 + t)
    let chord = 2.0 / 3.0 * 200.0 * 1.75 / 1.5;
    assert_close(result.mean_aerodynamic_chord_mm.0, chord, 1e-9);
    // The quarter-chord line is straight.
    assert_close(result.wing_aerodynamic_center_mm.0, 50.0, 1e-9);
}

#[test]
fn a_rectangular_wing_needs_no_special_case() {
    let design = design(vec![section(0.0, 200.0, 0.0), section(1500.0, 200.0, 0.0)]);
    assert_close(design.wing.area_bisecting_chord_mm.0, 200.0, 1e-9);
    assert_close(design.wing.area_bisecting_position_mm.0, 750.0, 1e-9);
    // 200 * (0.25 + 0.05 / 0.5)
    assert_close(design.center_of_pressure_mm.0, 70.0, 1e-9);
    assert_close(design.neutral_point_mm.0, 100.0, 1e-9);
}

#[test]
fn twice_the_size_gives_four_times_the_area() {
    let small = design(tapered_wing()).wing;
    let doubled = tapered_wing()
        .iter()
        .map(|s| section(s.position_mm.0 * 2.0, s.chord_mm.0 * 2.0, 50.0))
        .collect::<Vec<_>>();
    let large = design(doubled).wing;
    assert_close(large.area_dm2.0, 4.0 * small.area_dm2.0, 1e-9);
    assert_close(large.aspect_ratio, small.aspect_ratio, 1e-9);
}

#[test]
fn a_break_on_a_straight_line_changes_nothing() {
    let mut with_break = tapered_wing();
    with_break.insert(1, section(600.0, 160.0, 10.0));
    let (a, b) = (design(tapered_wing()), design(with_break.clone()));
    assert_close(a.center_of_gravity_mm.0, b.center_of_gravity_mm.0, 1e-9);
    assert_close(a.wing.area_dm2.0, b.wing.area_dm2.0, 1e-9);
    for (a, b) in a.performance.points.iter().zip(&b.performance.points) {
        assert_close(a.glide_ratio, b.glide_ratio, 1e-6);
    }

    let (a, b) = (variant(tapered_wing()), variant(with_break));
    let np = |v| neutral_point(v, &airfoils(0.01), Percent(10.0), MODERN).unwrap();
    assert_close(np(&a).neutral_point_mm.0, np(&b).neutral_point_mm.0, 1e-9);
    let (a, b) = (spar(&a, MODERN).unwrap(), spar(&b, MODERN).unwrap());
    for (a, b) in a.stations.iter().zip(&b.stations) {
        assert_close(a.spar_cap_height_mm.0, b.spar_cap_height_mm.0, 1e-9);
    }
}

#[test]
fn profile_drag_is_the_mean_of_the_airfoil_drag() {
    let points = design(tapered_wing()).performance.points;
    assert_eq!(points.len(), 11);
    for point in &points {
        assert_close(point.profile_drag_coefficient, 0.01, 1e-12);
        let glide_ratio = point.lift_coefficient / point.drag_coefficient;
        assert_close(point.glide_ratio, glide_ratio, 1e-9);
        // The polars end at 0.8.
        assert_eq!(point.is_outside_polars, point.lift_coefficient > 0.85);
    }
}

#[test]
fn the_spar_carries_the_bending_moment() {
    let spar = spar(&variant(tapered_wing()), MODERN).unwrap();
    // 0.6 * 1.0 * 40² * 0.45 m²
    assert_close(spar.max_lift_n.0, 432.0, 1e-9);
    // Half the lift at a quarter of the wingspan.
    assert_close(spar.max_bending_moment_nmm.0, 216.0 * 750.0, 1e-6);

    let root = &spar.stations[0];
    let (width, web) = (root.spar_width_mm.0, root.shear_web_height_mm.0);
    let height = web + 2.0 * root.spar_cap_height_mm.0;
    let modulus = width * (height.powi(3) - web.powi(3)) / (6.0 * height);
    assert_close(root.bending_moment_nmm.0 / modulus, 800.0, 1e-6);

    let tip = spar.stations.last().unwrap();
    assert_eq!(tip.position_mm, Millimeters(1500.0));
    assert_eq!(tip.bending_moment_nmm.0, 0.0);
}

#[test]
fn a_spar_that_is_too_weak_is_an_error() {
    let mut variant = variant(tapered_wing());
    variant.spar.max_lift_coefficient = Some(20.0);
    let position_mm = Millimeters(0.0);
    let expected = Err(CalculationError::SparTooWeak { position_mm });
    assert_eq!(spar(&variant, MODERN), expected);
}

fn stations(roving_counts: &[u32]) -> Vec<SparStation> {
    let mut stations = spar(&variant(tapered_wing()), MODERN).unwrap().stations;
    stations.truncate(roving_counts.len());
    for (station, count) in stations.iter_mut().zip(roving_counts) {
        station.roving_count = *count;
    }
    stations
}

fn cut(length: f64, count: u32) -> RovingCut {
    RovingCut {
        length_mm: Millimeters(length),
        count,
    }
}

#[test]
fn a_roving_ends_one_station_after_the_last_one_that_needs_it() {
    let cuts = roving_cuts(&stations(&[5, 3, 3, 1, 0]), Millimeters(400.0));
    assert_eq!(cuts, [cut(400.0, 1), cut(300.0, 2), cut(100.0, 2)]);
}

#[test]
fn a_station_with_more_rovings_than_the_one_before_still_gets_them() {
    let cuts = roving_cuts(&stations(&[2, 1, 3, 0]), Millimeters(300.0));
    assert_eq!(cuts, [cut(300.0, 3)]);
}

#[test]
fn no_roving_is_longer_than_the_wing_half() {
    // The classic mode has a station outside the tip.
    let cuts = roving_cuts(&stations(&[2, 1, 1]), Millimeters(150.5));
    assert_eq!(cuts, [cut(151.0, 1), cut(100.0, 1)]);
}

#[test]
fn the_cuts_cover_every_station_of_a_real_wing() {
    let spar = spar(&variant(tapered_wing()), MODERN).unwrap();
    let cuts = roving_cuts(&spar.stations, Millimeters(1500.0));
    for station in &spar.stations {
        let passing = cuts
            .iter()
            .filter(|c| c.length_mm.0 > station.position_mm.0);
        assert_eq!(passing.map(|c| c.count).sum::<u32>(), station.roving_count);
    }
}

#[test]
fn a_laid_roving_counts_where_it_is_long_enough() {
    let cuts = [cut(500.0, 2), cut(300.0, 1), cut(100.0, 1)];
    let laid = [300.0, 495.0, 480.0, 90.0, 50.0].map(Millimeters);
    let sorted = laid_rovings(&cuts, &laid);
    let expected = [vec![495.0], vec![480.0], vec![300.0]];
    let by_cut = expected.map(|lengths| lengths.into_iter().map(Millimeters).collect::<Vec<_>>());
    assert_eq!(sorted.by_cut, by_cut);
    assert_eq!(sorted.unused, [90.0, 50.0].map(Millimeters));
}

#[test]
fn a_joiner_fits_between_the_spar_caps() {
    let mut sizes = JoinerSizes {
        carbon_mm: None,
        glass_mm: None,
        steel_mm: None,
        max_width_mm: Millimeters(12.0),
        max_height_mm: Millimeters(9.0),
        height_mm: None,
    };
    assert!(sizes.fits(Millimeters(9.0)));
    assert!(!sizes.fits(Millimeters(10.0)));
    sizes.height_mm = Some(sizes.max_height_mm);
    assert!(sizes.fits(Millimeters(12.0)));
    assert!(!sizes.fits(Millimeters(12.1)));
}

#[test]
fn missing_inputs_are_errors() {
    let mut variant = variant(tapered_wing());
    variant.horizontal_tail = None;
    let result = neutral_point(&variant, &airfoils(0.01), Percent(10.0), MODERN);
    let missing = |input| Err(CalculationError::MissingInput(input));
    assert_eq!(result, missing(Input::HorizontalTail));

    variant.design.lift_coefficient = None;
    let result = design_model(&variant, &airfoils(0.01), MODERN).map(|_| ());
    assert_eq!(
        result,
        Err(CalculationError::MissingInput(Input::LiftCoefficient))
    );
}

/// Old files contain such wings.
#[test]
fn a_break_outside_the_tip_does_not_panic() {
    let mut sections = tapered_wing();
    sections.insert(1, section(1501.0, 101.0, 25.0));
    let variant = variant(sections);
    for mode in [MODERN, CalculationMode::Classic] {
        let design = design_model(&variant, &airfoils(0.01), mode).unwrap();
        assert!(design.center_of_gravity_mm.0.is_finite());
        neutral_point(&variant, &airfoils(0.01), Percent(10.0), mode).unwrap();
        spar(&variant, mode).unwrap();
    }
}

#[test]
fn missing_inputs_are_suggested() {
    let complete = variant(tapered_wing());
    let suggested = |variant: &Variant| suggest(variant, &airfoils(0.01), MODERN);
    assert_eq!(suggested(&complete), Default::default());

    let mut rough = complete.clone();
    rough.horizontal_tail = None;
    rough.design = DesignInputs {
        mass_without_wing_g: Some(Grams(1500.0)),
        lift_coefficient: Some(0.5),
        ..DesignInputs::default()
    };
    let found = suggested(&rough);
    // Area 45 dm2, aspect ratio 20: 0.43 * (3^0.25 + 20^0.333) kg/m2 for the wing.
    let loading = found.wing_loading_g_per_dm2.unwrap().0;
    assert_close(loading, 4.3 * (1.3161 + 2.7117) + 1500.0 / 45.0, 0.06);
    rough.design.wing_loading_g_per_dm2 = found.wing_loading_g_per_dm2;
    rough.design.static_margin_percent = found.static_margin_percent;
    let design = design_model(&rough, &airfoils(0.01), MODERN).unwrap();
    let margin = design.recommended_static_margin_percent.0;
    assert_close(found.static_margin_percent.unwrap().0, margin, 0.051);

    let tail = found.horizontal_tail.unwrap();
    let wanted = design.horizontal_tail;
    assert_close(
        2.0 * tail.sections[1].position_mm.0,
        wanted.wingspan_mm.0,
        1.0,
    );
    assert_close(tail.sections[0].chord_mm.0, wanted.mean_chord_mm.0, 0.5);
}

#[test]
fn without_a_mass_there_is_no_wing_loading() {
    let mut unknown = variant(tapered_wing());
    unknown.horizontal_tail = None;
    unknown.design.wing_loading_g_per_dm2 = None;
    let found = suggest(&unknown, &airfoils(0.01), MODERN);
    assert_eq!(
        (found.wing_loading_g_per_dm2, found.horizontal_tail),
        (None, None)
    );
}

fn with_v_tail(opening_angle: f64) -> Variant {
    Variant {
        v_tail_opening_angle_degrees: Some(Degrees(opening_angle)),
        ..variant(tapered_wing())
    }
}

/// Equations 13 to 16 of NACA Report 823. 120 degrees raise each half by 30 degrees.
#[test]
fn a_v_tail_works_as_both_tails() {
    let result = |v: &Variant| neutral_point(v, &airfoils(0.01), Percent(10.0), MODERN).unwrap();
    let flat = result(&variant(tapered_wing()));
    let raised = result(&with_v_tail(120.0));
    let areas = raised.v_tail_areas.unwrap();
    assert_close(areas.horizontal_dm2.0, 0.75 * flat.tail_area_dm2.0, 1e-9);
    assert_close(areas.vertical_dm2.0, 0.25 * flat.tail_area_dm2.0, 1e-9);
    assert_eq!(raised.tail_area_dm2, flat.tail_area_dm2);
    let behind_wing = |n: &NeutralPoint| n.perseke_mm.0 - n.wing_aerodynamic_center_mm.0;
    assert_close(behind_wing(&raised), 0.75 * behind_wing(&flat), 1e-9);
    assert_eq!(flat.v_tail_areas, None);
}

#[test]
fn a_flat_v_tail_is_a_horizontal_tail() {
    for mode in [MODERN, CalculationMode::Classic] {
        let (flat, opened) = (variant(tapered_wing()), with_v_tail(180.0));
        let point = |v: &Variant| neutral_point(v, &airfoils(0.01), Percent(10.0), mode).unwrap();
        assert_eq!(
            point(&flat).neutral_point_mm,
            point(&opened).neutral_point_mm
        );
        let design = |v: &Variant| design_model(v, &airfoils(0.01), mode).unwrap();
        assert_eq!(
            design(&flat).horizontal_tail,
            design(&opened).horizontal_tail
        );
        assert_eq!(design(&flat).performance, design(&opened).performance);
    }
}

#[test]
fn a_suggested_v_tail_is_larger_and_gives_the_same_balance() {
    let design = |v: &Variant| design_model(v, &airfoils(0.01), MODERN).unwrap();
    let (flat, raised) = (
        design(&variant(tapered_wing())),
        design(&with_v_tail(120.0)),
    );
    let area = |d: &Design| d.horizontal_tail.area_dm2.0;
    assert_close(area(&raised), area(&flat) / 0.75, 1e-9);
    assert_eq!(raised.neutral_point_mm, flat.neutral_point_mm);
    assert_eq!(raised.center_of_gravity_mm, flat.center_of_gravity_mm);
    for (raised, flat) in raised
        .performance
        .points
        .iter()
        .zip(&flat.performance.points)
    {
        // The tail then carries no load, so the angle in the plane of symmetry stays.
        assert_eq!(raised.decalage_degrees, flat.decalage_degrees);
        let drag = |p: &PerformancePoint| p.horizontal_tail_drag_coefficient;
        assert!(drag(raised) > drag(flat) && drag(raised) < 1.4 * drag(flat));
    }

    let mut open = with_v_tail(120.0);
    open.horizontal_tail = None;
    let tail = suggest(&open, &airfoils(0.01), MODERN)
        .horizontal_tail
        .unwrap();
    let area_dm2 = 2.0 * tail.sections[1].position_mm.0 * tail.sections[0].chord_mm.0 / 10_000.0;
    assert_close(area_dm2, area(&raised), 0.05);
}

#[test]
fn an_impossible_opening_angle_is_an_error() {
    for angle in [0.0, -110.0, 181.0, f64::NAN] {
        let result = design_model(&with_v_tail(angle), &airfoils(0.01), MODERN).map(|_| ());
        assert_eq!(result, Err(CalculationError::UnusablePlanform));
    }
}
