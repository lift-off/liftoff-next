use std::collections::BTreeMap;
use std::sync::Arc;

use liftoff_adapters::liftoff_file::Variant;
use liftoff_core::airfoil_characteristics::AirfoilCharacteristicsByName;
use liftoff_core::error::CalculationError;
use liftoff_core::model::CalculationMode;
use liftoff_core::test_flight::{
    CoefficientTable, FlightPoint, Start, TestFlight, TestFlightSettings, TestGlider, Verdict,
};
use liftoff_core::units::{Degrees, Grams, Millimeters};
use serde::{Deserialize, Serialize};

use crate::calculation::Problem;
use crate::suggestions::renew_suggestions;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub center_of_gravity_mm: f64,
    /// `None` takes the fitting one.
    pub decalage_degrees: Option<f64>,
    pub mass_g: f64,
    pub start: StartMode,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StartMode {
    Glide,
    NoseDown,
}

/// `problem` tells why a flight is missing.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestFlightResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flight: Option<FlightResult>,
    /// The same center of gravity with the fitting decalage. Missing if there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fitting: Option<FittingResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<Problem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlightResult {
    pub decalage_degrees: f64,
    pub verdict: VerdictResult,
    pub is_crash: bool,
    pub static_margin_percent: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trim: Option<TrimResult>,
    pub points: Vec<PointResult>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FittingResult {
    pub decalage_degrees: f64,
    pub points: Vec<PointResult>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrimResult {
    pub lift_coefficient: f64,
    pub speed_m_per_s: f64,
    pub glide_ratio: f64,
    pub sink_rate_m_per_s: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PointResult {
    pub time_s: f64,
    pub distance_m: f64,
    pub height_m: f64,
    pub pitch_degrees: f64,
    pub is_stalled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum VerdictResult {
    Unstable,
    DivesIn,
    Stalls,
    NoEquilibrium,
    BarelyStable,
    TooFast,
    TooSlow,
    Calm,
    Recovers,
}

impl From<Verdict> for VerdictResult {
    fn from(verdict: Verdict) -> Self {
        match verdict {
            Verdict::Unstable => Self::Unstable,
            Verdict::DivesIn => Self::DivesIn,
            Verdict::Stalls => Self::Stalls,
            Verdict::NoEquilibrium => Self::NoEquilibrium,
            Verdict::BarelyStable => Self::BarelyStable,
            Verdict::TooFast => Self::TooFast,
            Verdict::TooSlow => Self::TooSlow,
            Verdict::Calm => Self::Calm,
            Verdict::Recovers => Self::Recovers,
        }
    }
}

/// Suggestions count like entered values, as in the other results.
pub fn fly(
    variant: &Variant,
    airfoils: &AirfoilCharacteristicsByName,
    tables: &BTreeMap<String, Arc<CoefficientTable>>,
    mode: CalculationMode,
    settings: Settings,
) -> TestFlightResult {
    try_to_fly(variant, airfoils, tables, mode, settings).unwrap_or_else(|error| TestFlightResult {
        problem: Some(error.into()),
        ..TestFlightResult::default()
    })
}

fn try_to_fly(
    variant: &Variant,
    airfoils: &AirfoilCharacteristicsByName,
    tables: &BTreeMap<String, Arc<CoefficientTable>>,
    mode: CalculationMode,
    settings: Settings,
) -> Result<TestFlightResult, CalculationError> {
    let mut variant = variant.clone();
    renew_suggestions(&mut variant, airfoils, mode);
    let tables = tables
        .iter()
        .map(|(name, t)| (name.clone(), &**t))
        .collect();
    let glider = TestGlider::new(&variant.to_domain(), airfoils, &tables, mode)?;

    let center_of_gravity_mm = Millimeters(settings.center_of_gravity_mm);
    let mass_g = Grams(settings.mass_g);
    let start = match settings.start {
        StartMode::Glide => Start::Glide,
        StartMode::NoseDown => Start::NoseDown,
    };
    let fly = |decalage: f64| {
        glider.fly(&TestFlightSettings {
            center_of_gravity_mm,
            decalage_degrees: Degrees(decalage),
            mass_g,
            start,
        })
    };
    let fitting = glider
        .fitting_decalage(center_of_gravity_mm, mass_g)
        .map(|decalage| round_to_tenth(decalage.0));
    let decalage = settings.decalage_degrees.or(fitting).unwrap_or(0.0);
    let fitting = match fitting {
        Some(decalage_degrees) => Some(FittingResult {
            decalage_degrees,
            points: points(&fly(decalage_degrees)?.points),
        }),
        None => None,
    };
    Ok(TestFlightResult {
        flight: Some(flight_result(decalage, &fly(decalage)?)),
        fitting,
        problem: None,
    })
}

/// Nobody can build it more exactly.
fn round_to_tenth(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn flight_result(decalage_degrees: f64, flight: &TestFlight) -> FlightResult {
    FlightResult {
        decalage_degrees,
        verdict: flight.verdict.into(),
        is_crash: flight.ground_contact.is_some_and(|c| c.is_crash),
        static_margin_percent: flight.static_margin_percent.0,
        trim: flight.trim.map(|trim| TrimResult {
            lift_coefficient: trim.lift_coefficient,
            speed_m_per_s: trim.speed_m_per_s.0,
            glide_ratio: trim.glide_ratio,
            sink_rate_m_per_s: trim.sink_rate_m_per_s.0,
        }),
        points: points(&flight.points),
    }
}

fn points(points: &[FlightPoint]) -> Vec<PointResult> {
    let point = |p: &FlightPoint| PointResult {
        time_s: p.time_s.0,
        distance_m: p.distance_m.0,
        height_m: p.height_m.0,
        pitch_degrees: p.pitch_degrees.0,
        is_stalled: p.is_stalled,
    };
    points.iter().map(point).collect()
}

#[cfg(test)]
mod tests {
    use super::fly as fly_variant;
    use super::*;
    use liftoff_adapters::liftoff_file::ModelFile;
    use liftoff_core::airfoil_characteristics::AirfoilCharacteristics;

    use crate::model_files::file_characteristics;
    use crate::test_support::library;
    use crate::{samples, wind_tunnel};

    const MODE: CalculationMode = CalculationMode::Modern;

    struct Sample {
        name: String,
        glider: TestGlider,
        safe_mm: f64,
        mass_g: f64,
        design_lift: f64,
        glide_ratio: f64,
    }

    fn samples() -> Vec<Sample> {
        let mut files = samples::files();
        files.push(samples::new_model("New".to_owned()));
        files.iter().map(sample).collect()
    }

    fn sample(file: &ModelFile) -> Sample {
        let mut variant = file.variants[0].clone();
        let mut airfoils = file_characteristics(file, &variant, MODE);
        let mut tables = BTreeMap::new();
        for section in &variant.wing.sections {
            let Some(name) = &section.airfoil else {
                continue;
            };
            let airfoil = match file.airfoils.get(name) {
                Some(airfoil) => airfoil.to_domain(),
                None => library().load(name).unwrap().to_domain(),
            };
            airfoils
                .entry(name.clone())
                .or_insert_with(|| AirfoilCharacteristics::new(&airfoil, MODE).unwrap());
            tables.insert(
                name.clone(),
                wind_tunnel::coefficient_table(&airfoil).unwrap(),
            );
        }
        renew_suggestions(&mut variant, &airfoils, MODE);
        let result = crate::calculation::design_model(&variant, &airfoils, MODE);
        let result = serde_json::to_value(&result).unwrap();
        let design_lift = variant.design.lift_coefficient.unwrap();
        let points = result["performance"]["points"].as_array().unwrap();
        let at_design_lift = points
            .iter()
            .find(|p| (p["liftCoefficient"].as_f64().unwrap() - design_lift).abs() < 0.05)
            .unwrap();
        let tables = tables.iter().map(|(name, t)| (name.clone(), t)).collect();
        let domain = variant.to_domain();
        Sample {
            name: file.name.clone(),
            glider: TestGlider::new(&domain, &airfoils, &tables, MODE).unwrap(),
            safe_mm: result["stability"]["centersOfGravityMm"]["safe"]
                .as_f64()
                .unwrap(),
            mass_g: result["overview"]["massG"].as_f64().unwrap(),
            design_lift,
            glide_ratio: at_design_lift["glideRatio"].as_f64().unwrap(),
        }
    }

    fn fly(sample: &Sample, center_mm: f64, decalage: f64, start: Start) -> TestFlight {
        let settings = TestFlightSettings {
            center_of_gravity_mm: Millimeters(center_mm),
            decalage_degrees: Degrees(decalage),
            mass_g: Grams(sample.mass_g),
            start,
        };
        sample.glider.fly(&settings).unwrap()
    }

    fn fitting(sample: &Sample, center_mm: f64) -> f64 {
        let decalage = (sample.glider)
            .fitting_decalage(Millimeters(center_mm), Grams(sample.mass_g))
            .unwrap();
        round_to_tenth(decalage.0)
    }

    #[test]
    fn every_sample_glides_calmly_with_the_fitting_decalage() {
        for sample in samples() {
            let decalage = fitting(&sample, sample.safe_mm);
            let flight = fly(&sample, sample.safe_mm, decalage, Start::Glide);
            let trim = flight.trim.unwrap();
            assert_eq!(flight.verdict, Verdict::Calm, "{}", sample.name);
            assert!(flight.ground_contact.is_none());
            assert!((trim.lift_coefficient - sample.design_lift).abs() < 0.03);
        }
    }

    #[test]
    fn the_glide_ratio_agrees_with_the_performance() {
        for sample in samples() {
            let decalage = fitting(&sample, sample.safe_mm);
            let flight = fly(&sample, sample.safe_mm, decalage, Start::Glide);
            let ratio = flight.trim.unwrap().glide_ratio / sample.glide_ratio;
            assert!((0.97..1.03).contains(&ratio), "{}: {ratio}", sample.name);
        }
    }

    /// Compared with an independent calculation in Python, that used one chord for the whole wing.
    #[test]
    fn the_quasar_agrees_with_the_reference_calculation() {
        let quasar = &samples()[0];
        for (decalage, speed, lift) in [(3.5, 11.1, 0.50), (2.49, 12.9, 0.38), (1.5, 15.8, 0.25)] {
            let trim = fly(quasar, 88.5, decalage, Start::Glide).trim.unwrap();
            assert!((trim.speed_m_per_s.0 - speed).abs() < 0.15, "{trim:?}");
            assert!((trim.lift_coefficient - lift).abs() < 0.01, "{trim:?}");
        }
        for (center_mm, decalage) in [(80.0, 4.4), (100.0, 2.3), (110.0, 1.2)] {
            assert!((fitting(quasar, center_mm) - decalage).abs() < 0.15);
        }
    }

    #[test]
    fn wrong_settings_of_the_quasar_get_the_right_verdict() {
        let quasar = &samples()[0];
        let cases = [
            (88.5, 2.5, Start::Glide, Verdict::TooFast),
            (88.5, 4.4, Start::Glide, Verdict::TooSlow),
            (88.5, 0.0, Start::Glide, Verdict::DivesIn),
            (106.0, 3.5, Start::Glide, Verdict::Stalls),
            (117.0, 0.5, Start::Glide, Verdict::BarelyStable),
            (127.0, -0.5, Start::NoseDown, Verdict::Unstable),
            (88.5, 3.5, Start::NoseDown, Verdict::Recovers),
        ];
        for (center_mm, decalage, start, verdict) in cases {
            let flight = fly(quasar, center_mm, decalage, start);
            assert_eq!(flight.verdict, verdict, "{center_mm} {decalage} {start:?}");
        }
        let dive = fly(quasar, 127.0, -0.5, Start::NoseDown);
        assert!(dive.ground_contact.unwrap().is_crash);
        let distance = dive.points.last().unwrap().distance_m.0;
        assert!((70.0..95.0).contains(&distance), "{distance}");
    }

    #[test]
    fn a_missing_airfoil_is_reported() {
        let settings = Settings {
            center_of_gravity_mm: 80.0,
            decalage_degrees: None,
            mass_g: 2000.0,
            start: StartMode::Glide,
        };
        let variant = &samples::files()[0].variants[0];
        let result = fly_variant(variant, &BTreeMap::new(), &BTreeMap::new(), MODE, settings);
        assert!(result.flight.is_none());
        assert!(matches!(result.problem, Some(Problem::UnknownAirfoil)));
    }
}
