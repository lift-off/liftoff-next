//! Compares the classic mode with results of the old Liftoff.
//!
//! `old_liftoff_results.tsv` comes from the old Delphi code, compiled with Free Pascal. The
//! names of the values are those of the old code, see `specs/calculation.md`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use liftoff_adapters::legacy::{import_airfoil, import_model};
use liftoff_core::airfoil_characteristics::{AirfoilCharacteristics, AirfoilCharacteristicsByName};
use liftoff_core::design::{Design, design_model};
use liftoff_core::model::{CalculationMode, Model, Variant};
use liftoff_core::neutral_point::{NeutralPoint, neutral_point};
use liftoff_core::spar::{Spar, spar};
use liftoff_core::units::Degrees;

type Values = BTreeMap<String, f64>;

/// The old airfoils are not in this repository because of their rights. These are the zero-lift
/// angle and moment that the old Liftoff calculates from their coordinates.
const AIRFOILS: [(&str, f64, f64); 13] = include!("old_liftoff_airfoils.in");

fn test_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}

fn old_results() -> BTreeMap<String, Values> {
    let mut cases: BTreeMap<String, Values> = BTreeMap::new();
    for line in include_str!("old_liftoff_results.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let values = cases.entry(fields[0].to_owned()).or_default();
        values.insert(fields[1].to_owned(), fields[2].parse().unwrap());
    }
    cases
}

/// `case` is the file name, a slash and the name of the variant.
fn load(case: &str, airfoil_folder: Option<&Path>) -> (Model, Variant) {
    let (file, variant) = case.split_once(".mdl/").unwrap();
    let path = test_folder().join(format!("legacy_models/{file}.mdl"));
    let model = import_model(&std::fs::read(path).unwrap(), file, |name| {
        let content = std::fs::read(airfoil_folder?.join(format!("{name}.airfoil"))).ok()?;
        Some(import_airfoil(&content).unwrap().airfoil)
    });
    let model = model.unwrap().file.to_domain();
    let variant = model.variants.iter().find(|v| v.name == variant).unwrap();
    let variant = variant.clone();
    (model, variant)
}

fn design_values(design: &Design) -> Vec<(&'static str, f64)> {
    let (wing, tail) = (&design.wing, &design.horizontal_tail);
    vec![
        ("F", wing.area_dm2.0),
        ("TMF", wing.area_bisecting_chord_mm.0),
        ("XTMF", wing.area_bisecting_position_mm.0),
        ("T4", wing.mean_chord_mm.0),
        ("L1", wing.aspect_ratio),
        ("Z", wing.effective_taper_ratio),
        ("G", design.mass_g.0),
        ("cm0", design.zero_lift_moment_coefficient),
        ("NE", design.static_margin_mm.0),
        ("DP", design.center_of_pressure_mm.0),
        ("NP", design.neutral_point_mm.0),
        ("NPNeu", design.recommended_static_margin_percent.0),
        ("SPca", design.center_of_gravity_mm.0),
        ("RH", tail.tail_arm_mm.0 / 100.0),
        ("FH", tail.area_dm2.0),
        ("VH", tail.area_percent_of_wing.0),
        ("FAI", tail.fai_wing_loading_g_per_dm2.0),
        ("BHLw", tail.wingspan_mm.0),
        ("TMH", tail.mean_chord_mm.0),
        ("STFH", tail.horizontal_tail_volume_coefficient),
        ("FS", design.vertical_tail_area_dm2.0),
        ("STFS", design.thies_yaw_stability_factor),
    ]
}

fn neutral_point_values(result: &NeutralPoint) -> Vec<(String, f64)> {
    let single = [
        ("LM", result.mean_aerodynamic_chord_mm),
        ("XN", result.wing_aerodynamic_center_mm),
        ("XNH", result.tail_aerodynamic_center_mm),
        ("XNAlth", result.althaus_mm),
        ("XNPerseke", result.perseke_mm),
        ("XNSchenk", result.schenk_mm),
    ];
    let safe = result.centers_of_gravity.iter().map(|c| c.safe_mm.0);
    single
        .map(|(name, value)| (name.to_owned(), value.0))
        .into_iter()
        .chain(
            (0..)
                .zip(safe)
                .map(|(i, value)| (format!("Stab1@{i}"), value)),
        )
        .collect()
}

fn spar_values(result: &Spar) -> Vec<(String, f64)> {
    let mut values = Vec::new();
    for (index, station) in result.stations.iter().enumerate() {
        let joiner = station.wing_joiner.as_ref().unwrap();
        for (name, value) in [
            ("HB", station.spar_width_mm.0),
            ("MB", station.bending_moment_nmm.0),
            ("PH", station.airfoil_thickness_mm.0),
            ("Steg", station.shear_web_height_mm.0),
            ("Gurt", station.spar_cap_height_mm.0),
            ("Rov", f64::from(station.roving_count)),
            ("CFK", joiner.carbon_mm.unwrap().0),
        ] {
            values.push((format!("{name}@{index}"), value));
        }
    }
    values
}

fn performance_values(design: &Design) -> Vec<(String, f64)> {
    let index = &design.performance.index;
    let mut values = vec![
        ("LKZ".to_owned(), index.allround),
        ("LKZTH".to_owned(), index.thermal),
        ("LKZSTR".to_owned(), index.speed),
    ];
    for (row, point) in (1..).zip(&design.performance.points) {
        for (name, value) in [
            ("V", point.speed_m_per_s.0),
            ("Rei", point.reynolds_at_root),
            ("cwp", point.profile_drag_coefficient),
            ("cwi", point.induced_drag_coefficient),
            ("cwges", point.drag_coefficient),
            ("E", point.glide_ratio),
            ("Vs", point.sink_rate_m_per_s.0),
            ("EWD", point.decalage_degrees.0),
            ("SP", point.center_of_gravity_mm.0),
        ] {
            values.push((format!("{name}@{row}"), value));
        }
    }
    values
}

/// Absolute, and relative to the old value. The larger one counts.
fn tolerance(name: &str) -> (f64, f64) {
    match name.split('@').next().unwrap() {
        // The old code rounds the slopes of the panels to four decimals and multiplies them with
        // the square of the span.
        "LM" | "XN" | "XNAlth" | "XNPerseke" | "XNSchenk" | "Stab1" => (0.45, 0.0),
        "MB" => (1.0, 0.001),
        // Can fall on the other side of the rounding limit.
        "Rov" => (1.0, 0.0),
        // Rounded to four decimals.
        "cwp" | "cwi" | "cwges" => (0.0002, 0.015),
        "E" | "Vs" | "LKZ" | "LKZTH" | "LKZSTR" => (0.0, 0.015),
        "Rei" => (0.0, 0.0001),
        "alpha0" | "EWD" => (0.001, 0.0),
        "cm0" | "cm0i" => (0.0002, 0.0),
        "L1" | "Z" | "STFH" | "F" | "FS" => (0.001, 0.0),
        "FH" | "VH" | "FAI" | "NPNeu" | "STFS" => (0.01, 0.0),
        _ => (0.2, 0.0),
    }
}

/// Returns the number of compared values.
fn compare(case: &str, old: &Values, new: Vec<(String, f64)>) -> usize {
    let new: Values = new.into_iter().collect();
    for (name, value) in &new {
        let old = old
            .get(name)
            .unwrap_or_else(|| panic!("{case} {name}: the old Liftoff has no value"));
        let (absolute, relative) = tolerance(name);
        assert!(
            (value - old).abs() <= absolute.max(relative * old.abs()),
            "{case} {name}: {value}, old {old}"
        );
    }
    new.len()
}

fn owned(values: Vec<(&'static str, f64)>) -> Vec<(String, f64)> {
    values.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
}

#[test]
fn classic_mode_gives_the_old_dimensions() {
    let airfoils: AirfoilCharacteristicsByName = AIRFOILS
        .iter()
        .map(|&(name, angle, moment)| {
            let characteristics = AirfoilCharacteristics {
                zero_lift_angle_degrees: Degrees(angle),
                zero_lift_moment_coefficient: moment,
                polars: Vec::new(),
            };
            (name.to_owned(), characteristics)
        })
        .collect();
    let mode = CalculationMode::Classic;

    let mut count = 0;
    for (case, old) in &old_results() {
        let (_, variant) = load(case, None);
        let design = design_model(&variant, &airfoils, mode).unwrap();
        count += compare(case, old, owned(design_values(&design)));

        let margin = design.recommended_static_margin_percent;
        if old.contains_key("XN") {
            let result = neutral_point(&variant, &airfoils, margin, mode).unwrap();
            count += compare(case, old, neutral_point_values(&result));
        }
        if old.contains_key("Rov@0") {
            // The old Liftoff stops this variant at a spar that is too weak.
            match spar(&variant, mode) {
                Ok(result) => count += compare(case, old, spar_values(&result)),
                Err(error) => assert!(case.starts_with("Smash 1.mdl/MH-32"), "{case}: {error}"),
            }
        }
    }
    assert!(count > 2000, "only {count} values");
}

#[test]
#[ignore = "needs the airfoils of the old Liftoff in LIFTOFF_LEGACY_AIRFOILS"]
fn classic_mode_gives_the_old_performance() {
    let folder = PathBuf::from(std::env::var("LIFTOFF_LEGACY_AIRFOILS").unwrap());
    let mode = CalculationMode::Classic;

    let mut count = 0;
    for (case, old) in &old_results() {
        let (model, variant) = load(case, Some(&folder));
        let airfoils: AirfoilCharacteristicsByName = model
            .airfoils
            .iter()
            .map(|(name, a)| (name.clone(), AirfoilCharacteristics::new(a, mode).unwrap()))
            .collect();
        for (name, angle, moment) in AIRFOILS {
            if let Some(airfoil) = airfoils.get(name) {
                assert!(
                    (airfoil.zero_lift_angle_degrees.0 - angle).abs() < 1e-6,
                    "{name}"
                );
                assert!(
                    (airfoil.zero_lift_moment_coefficient - moment).abs() < 1e-8,
                    "{name}"
                );
            }
        }
        let root = &airfoils[variant.wing.sections[0].airfoil.as_ref().unwrap()];
        let root_values = vec![
            ("alpha0", root.zero_lift_angle_degrees.0),
            ("cm0i", root.zero_lift_moment_coefficient),
        ];
        count += compare(case, old, owned(root_values));

        let design = design_model(&variant, &airfoils, mode).unwrap();
        count += compare(case, old, performance_values(&design));
        let old_rows = old.keys().filter(|name| name.starts_with("E@")).count();
        assert_eq!(design.performance.points.len(), old_rows, "{case}");
    }
    assert!(count > 1500, "only {count} values");
}
