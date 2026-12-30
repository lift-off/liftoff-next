use liftoff_adapters::liftoff_file::Variant;
use liftoff_core::airfoil_characteristics::AirfoilCharacteristicsByName;
use liftoff_core::design::{self, Design};
use liftoff_core::error::{CalculationError, Input};
use liftoff_core::model::{
    CalculationMode, NeutralPointInputs, Variant as DomainVariant, WingJoinerShape,
};
use liftoff_core::neutral_point::{CenterOfGravityAtLift, NeutralPoint, neutral_point};
use liftoff_core::performance::{Performance, PerformancePoint};
use liftoff_core::spar::{JoinerSizes, SparStation, spar};
use liftoff_core::units::{Grams, Millimeters};
use liftoff_core::v_tail::{LEAST_CONFIRMED_OPENING_ANGLE, VTailAreas};
use serde::Serialize;

use crate::spar_build::{RovingBuild, roving_build};
use crate::suggestions::{Suggestions, renew_suggestions};

/// What the editor shows. A part is missing if it cannot be calculated, `problem` tells why.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignResult {
    /// The results already count with these.
    pub suggestions: Suggestions,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overview: Option<Overview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Details>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stability: Option<Stability>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance: Option<PerformanceResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<Problem>,
    /// Needs neither airfoils nor a tail, so it has its own problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spar: Option<SparResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spar_problem: Option<Problem>,
}

/// To compare two calculations of a model.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyFigures {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safe_center_of_gravity_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best_glide_ratio: Option<f64>,
    /// Why a figure is missing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<Problem>,
}

impl DesignResult {
    pub fn key_figures(self) -> KeyFigures {
        let stability = self.stability.as_ref();
        let overview = self.overview.as_ref();
        let best_glide_ratio = overview.and_then(|o| o.best_glide_ratio.as_ref());
        KeyFigures {
            safe_center_of_gravity_mm: stability.map(|s| s.centers_of_gravity_mm.safe),
            best_glide_ratio: best_glide_ratio.map(|g| g.value),
            problem: self.problem,
        }
    }
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mass_g: Option<f64>,
    /// Leaves out the usual mass of such a wing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mass_without_wing_g: Option<f64>,
    /// A rule of thumb for this wing loading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usual_airfoil_thickness_percent: Option<f64>,
    pub area_dm2: f64,
    pub aspect_ratio: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best_glide_ratio: Option<BestGlideRatio>,
}

impl From<design::Overview> for Overview {
    fn from(overview: design::Overview) -> Self {
        let without_wing = |mass: Grams| (mass - overview.usual_wing_mass_g).0.max(0.0);
        Self {
            mass_g: overview.mass_g.map(|mass| mass.0),
            mass_without_wing_g: overview.mass_g.map(without_wing),
            usual_airfoil_thickness_percent: overview.usual_airfoil_thickness_percent.map(|p| p.0),
            area_dm2: overview.wing.area_dm2.0,
            aspect_ratio: overview.wing.aspect_ratio,
            best_glide_ratio: None,
        }
    }
}

/// Only the reports show these. All positions and tail sizes assume a straight quarter-chord line.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    pub root_airfoil: AirfoilResult,
    pub tip_airfoil: AirfoilResult,
    pub mean_chord_mm: f64,
    pub area_bisecting_chord_mm: f64,
    pub area_bisecting_position_mm: f64,
    pub effective_taper_ratio: f64,
    pub zero_lift_moment_coefficient: f64,
    pub fai_wing_loading_g_per_dm2: f64,
    pub neutral_point_mm: f64,
    pub center_of_gravity_mm: f64,
    pub static_margin_mm: f64,
    pub recommended_static_margin_percent: f64,
    pub tail_arm_mm: f64,
    pub tail_area_dm2: f64,
    pub tail_area_percent_of_wing: f64,
    pub tail_wingspan_mm: f64,
    pub tail_mean_chord_mm: f64,
    /// The recommended one, also for a V-tail.
    pub vertical_tail_area_dm2: f64,
    /// The suggested tail, not the entered one. Its sizes above are real.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v_tail: Option<VTailResult>,
    pub horizontal_tail_volume_coefficient: f64,
    pub thies_yaw_stability_factor: f64,
}

/// What a V-tail with its real area does.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VTailResult {
    pub opening_angle_degrees: f64,
    /// Works as a horizontal tail.
    pub horizontal_area_dm2: f64,
    /// Works as a vertical tail.
    pub vertical_area_dm2: f64,
    /// The halves are steeper than the ones that confirmed the formulas in the wind tunnel.
    pub is_too_steep: bool,
}

fn v_tail_result(variant: &DomainVariant, areas: Option<VTailAreas>) -> Option<VTailResult> {
    let (angle, areas) = (variant.v_tail_opening_angle_degrees?, areas?);
    Some(VTailResult {
        opening_angle_degrees: angle.0,
        horizontal_area_dm2: areas.horizontal_dm2.0,
        vertical_area_dm2: areas.vertical_dm2.0,
        is_too_steep: angle.0 < LEAST_CONFIRMED_OPENING_ANGLE.0,
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AirfoilResult {
    pub name: String,
    pub zero_lift_angle_degrees: f64,
    pub zero_lift_moment_coefficient: f64,
}

/// Positions are behind the leading edge of the wing root.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stability {
    /// At the entered lift coefficient.
    pub centers_of_gravity_mm: CentersOfGravity,
    pub neutral_point_mm: f64,
    pub althaus_mm: f64,
    pub perseke_mm: f64,
    pub schenk_mm: f64,
    pub mean_aerodynamic_chord_mm: f64,
    pub tail_arm_mm: f64,
    pub wing_aerodynamic_center_mm: f64,
    /// Behind the leading edge of the tail root.
    pub tail_aerodynamic_center_mm: f64,
    pub tail_area_dm2: f64,
    pub tail_aspect_ratio: f64,
    pub tail_mean_aerodynamic_chord_mm: f64,
    /// Of the tail of the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v_tail: Option<VTailResult>,
    /// For the entered range of lift coefficients.
    pub range: Vec<StabilityAtLift>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StabilityAtLift {
    pub lift_coefficient: f64,
    pub center_of_pressure_mm: f64,
    pub centers_of_gravity_mm: CentersOfGravity,
    /// Known only in steps of 0.1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decalage_degrees: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct CentersOfGravity {
    pub safe: f64,
    pub glide: f64,
    pub speed: f64,
}

impl From<&CenterOfGravityAtLift> for CentersOfGravity {
    fn from(center: &CenterOfGravityAtLift) -> Self {
        Self {
            safe: center.safe_mm.0,
            glide: center.glide_mm.0,
            speed: center.speed_mm.0,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceResult {
    pub points: Vec<PointResult>,
    pub allround_index: f64,
    pub thermal_index: f64,
    pub speed_index: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PointResult {
    pub lift_coefficient: f64,
    pub speed_m_per_s: f64,
    /// At the chord that halves the area.
    pub reynolds: f64,
    pub reynolds_at_root: f64,
    pub reynolds_at_tip: f64,
    pub profile_drag_coefficient: f64,
    pub induced_drag_coefficient: f64,
    /// Fuselage, interference and horizontal tail.
    pub other_drag_coefficient: f64,
    pub drag_coefficient: f64,
    pub glide_ratio: f64,
    pub sink_rate_m_per_s: f64,
    pub decalage_degrees: f64,
    /// Assumes a straight quarter-chord line.
    pub center_of_gravity_mm: f64,
    pub is_uncertain: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SparResult {
    pub max_lift_n: f64,
    pub stations: Vec<StationResult>,
    /// Only for a spar with rovings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roving_build: Option<RovingBuild>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StationResult {
    pub position_mm: f64,
    pub spar_width_mm: f64,
    pub airfoil_thickness_mm: f64,
    pub section_modulus_mm3: f64,
    pub shear_area_mm2: f64,
    pub spar_cap_height_mm: f64,
    pub shear_web_height_mm: f64,
    pub shear_web_thickness_mm: f64,
    pub roving_count: u32,
    pub bending_moment_nm: f64,
    pub shear_force_n: f64,
    pub core_shear_capacity_n: f64,
    pub wing_joiner: JoinerResult,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinerResult {
    pub carbon: RodResult,
    pub glass: RodResult,
    pub steel: RodResult,
    pub max_width_mm: f64,
    pub max_height_mm: f64,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RodResult {
    /// Width or diameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_mm: Option<f64>,
    pub fits: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BestGlideRatio {
    pub value: f64,
    pub is_uncertain: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
pub enum Problem {
    AspectRatioTooLow,
    TailTooClose,
    UnknownAirfoil,
    MissingAirfoil,
    MissingWingLoading,
    MissingLiftCoefficient,
    MissingStaticMargin,
    MissingHorizontalTail,
    MissingAirfoilThickness,
    MissingSparWidth,
    SparTooWeak { position_mm: f64 },
    Other,
}

impl From<CalculationError> for Problem {
    fn from(error: CalculationError) -> Self {
        match error {
            CalculationError::AspectRatioTooLow => Self::AspectRatioTooLow,
            CalculationError::TailTooClose => Self::TailTooClose,
            CalculationError::UnknownAirfoil(_) => Self::UnknownAirfoil,
            CalculationError::MissingInput(input) => match input {
                Input::Airfoil => Self::MissingAirfoil,
                Input::WingLoading => Self::MissingWingLoading,
                Input::LiftCoefficient => Self::MissingLiftCoefficient,
                Input::StaticMargin => Self::MissingStaticMargin,
                Input::HorizontalTail => Self::MissingHorizontalTail,
                Input::AirfoilThickness => Self::MissingAirfoilThickness,
                Input::SparWidth => Self::MissingSparWidth,
            },
            CalculationError::SparTooWeak { position_mm } => Self::SparTooWeak {
                position_mm: position_mm.0,
            },
            _ => Self::Other,
        }
    }
}

pub fn design_model(
    variant: &Variant,
    airfoils: &AirfoilCharacteristicsByName,
    mode: CalculationMode,
) -> DesignResult {
    let mut variant = variant.clone();
    let suggestions = renew_suggestions(&mut variant, airfoils, mode);
    let build = variant.spar_build.take();
    let mut variant = variant.to_domain();
    variant.wing_joiner.get_or_insert(WingJoinerShape::Round);
    let (spar, spar_problem) = match spar(&variant, mode) {
        Ok(spar) => {
            let result = SparResult {
                max_lift_n: spar.max_lift_n.0,
                stations: spar.stations.iter().filter_map(station_result).collect(),
                roving_build: roving_build(&variant, &spar, build.as_ref()),
            };
            (Some(result), None)
        }
        Err(error) => (None, Some(error.into())),
    };
    let result = DesignResult {
        suggestions,
        overview: design::overview(&variant, mode).ok().map(Overview::from),
        spar,
        spar_problem,
        ..DesignResult::default()
    };

    let design = match design::design_model(&variant, airfoils, mode) {
        Ok(design) => design,
        Err(error) => {
            return DesignResult {
                problem: Some(error.into()),
                ..result
            };
        }
    };
    let result = DesignResult {
        overview: result.overview.map(|overview| Overview {
            best_glide_ratio: best_glide_ratio(&design.performance.points),
            ..overview
        }),
        details: details(&variant, airfoils, &design),
        performance: Some(performance_result(&design.performance)),
        ..result
    };

    let margin = design.recommended_static_margin_percent;
    let range = neutral_point(&variant, airfoils, margin, mode);
    variant.neutral_point = NeutralPointInputs {
        min_lift_coefficient: variant.design.lift_coefficient,
        max_lift_coefficient: variant.design.lift_coefficient,
    };
    let entered = neutral_point(&variant, airfoils, margin, mode);
    match range.and_then(|range| Ok((range, entered?))) {
        Ok((range, entered)) => DesignResult {
            stability: stability(&variant, &range, &entered, &design.performance.points),
            ..result
        },
        Err(error) => DesignResult {
            problem: Some(error.into()),
            ..result
        },
    }
}

fn details(
    variant: &DomainVariant,
    airfoils: &AirfoilCharacteristicsByName,
    design: &Design,
) -> Option<Details> {
    let airfoil = |name: Option<&String>| {
        let characteristics = airfoils.get(name?)?;
        Some(AirfoilResult {
            name: name?.clone(),
            zero_lift_angle_degrees: characteristics.zero_lift_angle_degrees.0,
            zero_lift_moment_coefficient: characteristics.zero_lift_moment_coefficient,
        })
    };
    let names = || {
        variant
            .wing
            .sections
            .iter()
            .filter_map(|s| s.airfoil.as_ref())
    };
    let tail = &design.horizontal_tail;
    Some(Details {
        root_airfoil: airfoil(names().next())?,
        tip_airfoil: airfoil(names().next_back())?,
        mean_chord_mm: design.wing.mean_chord_mm.0,
        area_bisecting_chord_mm: design.wing.area_bisecting_chord_mm.0,
        area_bisecting_position_mm: design.wing.area_bisecting_position_mm.0,
        effective_taper_ratio: design.wing.effective_taper_ratio,
        zero_lift_moment_coefficient: design.zero_lift_moment_coefficient,
        fai_wing_loading_g_per_dm2: tail.fai_wing_loading_g_per_dm2.0,
        neutral_point_mm: design.neutral_point_mm.0,
        center_of_gravity_mm: design.center_of_gravity_mm.0,
        static_margin_mm: design.static_margin_mm.0,
        recommended_static_margin_percent: design.recommended_static_margin_percent.0,
        tail_arm_mm: tail.tail_arm_mm.0,
        tail_area_dm2: tail.area_dm2.0,
        tail_area_percent_of_wing: tail.area_percent_of_wing.0,
        tail_wingspan_mm: tail.wingspan_mm.0,
        tail_mean_chord_mm: tail.mean_chord_mm.0,
        vertical_tail_area_dm2: design.vertical_tail_area_dm2.0,
        v_tail: v_tail_result(variant, design.v_tail_areas),
        horizontal_tail_volume_coefficient: tail.horizontal_tail_volume_coefficient,
        thies_yaw_stability_factor: design.thies_yaw_stability_factor,
    })
}

fn stability(
    variant: &DomainVariant,
    range: &NeutralPoint,
    entered: &NeutralPoint,
    points: &[PerformancePoint],
) -> Option<Stability> {
    let decalage = |lift: f64| {
        let same = |p: &&PerformancePoint| (p.lift_coefficient - lift).abs() < 1e-6;
        Some(points.iter().find(same)?.decalage_degrees.0)
    };
    let at_lift = |center: &CenterOfGravityAtLift| StabilityAtLift {
        lift_coefficient: center.lift_coefficient,
        center_of_pressure_mm: center.center_of_pressure_mm.0,
        centers_of_gravity_mm: center.into(),
        decalage_degrees: decalage(center.lift_coefficient),
    };
    Some(Stability {
        centers_of_gravity_mm: entered.centers_of_gravity.first()?.into(),
        neutral_point_mm: entered.neutral_point_mm.0,
        althaus_mm: entered.althaus_mm.0,
        perseke_mm: entered.perseke_mm.0,
        schenk_mm: entered.schenk_mm.0,
        mean_aerodynamic_chord_mm: entered.mean_aerodynamic_chord_mm.0,
        tail_arm_mm: entered.tail_arm_mm.0,
        wing_aerodynamic_center_mm: entered.wing_aerodynamic_center_mm.0,
        tail_aerodynamic_center_mm: entered.tail_aerodynamic_center_mm.0,
        tail_area_dm2: entered.tail_area_dm2.0,
        tail_aspect_ratio: entered.tail_aspect_ratio,
        tail_mean_aerodynamic_chord_mm: entered.tail_mean_aerodynamic_chord_mm.0,
        v_tail: v_tail_result(variant, entered.v_tail_areas),
        range: range.centers_of_gravity.iter().map(at_lift).collect(),
    })
}

fn performance_result(performance: &Performance) -> PerformanceResult {
    let point = |p: &PerformancePoint| PointResult {
        lift_coefficient: p.lift_coefficient,
        speed_m_per_s: p.speed_m_per_s.0,
        reynolds: p.reynolds_at_area_bisector,
        reynolds_at_root: p.reynolds_at_root,
        reynolds_at_tip: p.reynolds_at_tip,
        profile_drag_coefficient: p.profile_drag_coefficient,
        induced_drag_coefficient: p.induced_drag_coefficient,
        other_drag_coefficient: p.fuselage_drag_coefficient + p.horizontal_tail_drag_coefficient,
        drag_coefficient: p.drag_coefficient,
        glide_ratio: p.glide_ratio,
        sink_rate_m_per_s: p.sink_rate_m_per_s.0,
        decalage_degrees: p.decalage_degrees.0,
        center_of_gravity_mm: p.center_of_gravity_mm.0,
        is_uncertain: p.is_outside_polars,
    };
    PerformanceResult {
        points: performance.points.iter().map(point).collect(),
        allround_index: performance.index.allround,
        thermal_index: performance.index.thermal,
        speed_index: performance.index.speed,
    }
}

fn station_result(station: &SparStation) -> Option<StationResult> {
    Some(StationResult {
        position_mm: station.position_mm.0,
        spar_width_mm: station.spar_width_mm.0,
        airfoil_thickness_mm: station.airfoil_thickness_mm.0,
        section_modulus_mm3: station.section_modulus_mm3.0,
        shear_area_mm2: station.shear_area_mm2.0,
        spar_cap_height_mm: station.spar_cap_height_mm.0,
        shear_web_height_mm: station.shear_web_height_mm.0,
        shear_web_thickness_mm: station.shear_web_thickness_mm.0,
        roving_count: station.roving_count,
        bending_moment_nm: station.bending_moment_nmm.0 / 1000.0,
        shear_force_n: station.shear_force_n.0,
        core_shear_capacity_n: station.core_shear_capacity_n.0,
        wing_joiner: joiner_result(station.wing_joiner.as_ref()?),
    })
}

fn joiner_result(sizes: &JoinerSizes) -> JoinerResult {
    let rod = |size: Option<Millimeters>| RodResult {
        size_mm: size.map(|s| s.0),
        fits: size.is_some_and(|s| sizes.fits(s)),
    };
    JoinerResult {
        carbon: rod(sizes.carbon_mm),
        glass: rod(sizes.glass_mm),
        steel: rod(sizes.steel_mm),
        max_width_mm: sizes.max_width_mm.0,
        max_height_mm: sizes.max_height_mm.0,
    }
}

/// Points outside the polars look better than they are. If the best one is such a point, this
/// returns the best covered point and marks it as uncertain.
fn best_glide_ratio(points: &[PerformancePoint]) -> Option<BestGlideRatio> {
    let best = |is_allowed: fn(&PerformancePoint) -> bool| {
        points
            .iter()
            .filter(|p| is_allowed(p))
            .max_by(|a, b| a.glide_ratio.total_cmp(&b.glide_ratio))
    };
    let overall = best(|_| true)?;
    let shown = best(|p| !p.is_outside_polars).unwrap_or(overall);
    Some(BestGlideRatio {
        value: shown.glide_ratio,
        is_uncertain: overall.is_outside_polars,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples;
    use crate::test_support::first_variant;

    const MODE: CalculationMode = CalculationMode::Modern;

    /// The samples with their airfoils.
    fn sample_variants() -> Vec<(Variant, AirfoilCharacteristicsByName)> {
        let files = samples::files().into_iter();
        files.map(|file| first_variant(file, MODE)).collect()
    }

    #[test]
    fn every_sample_is_stable_at_the_safe_level() {
        for (variant, airfoils) in sample_variants() {
            let result = design_model(&variant, &airfoils, MODE);
            assert_eq!(result.problem, None);
            let stability = result.stability.unwrap();
            let centers = &stability.centers_of_gravity_mm;
            assert!(0.0 < centers.safe && centers.safe < centers.glide);
            assert!(centers.safe < stability.neutral_point_mm);
            assert!(result.overview.unwrap().best_glide_ratio.unwrap().value > 10.0);
        }
    }

    #[test]
    fn sweep_moves_the_neutral_point_and_the_center_of_gravity() {
        let (mut variant, airfoils) = sample_variants().swap_remove(0);
        let straight = design_model(&variant, &airfoils, MODE).stability.unwrap();
        let tip = variant.wing.sections.last_mut().unwrap();
        tip.sweep_offset_mm = tip.sweep_offset_mm.map(|offset| offset + 100.0);
        let swept = design_model(&variant, &airfoils, MODE).stability.unwrap();
        assert!(swept.neutral_point_mm > straight.neutral_point_mm);
        assert!(swept.centers_of_gravity_mm.safe > straight.centers_of_gravity_mm.safe);
    }

    #[test]
    fn every_sample_has_a_spar_and_joiner_sizes() {
        for (variant, airfoils) in sample_variants() {
            let result = design_model(&variant, &airfoils, MODE);
            assert_eq!(result.spar_problem, None);
            let stations = result.spar.unwrap().stations;
            assert!(stations[0].bending_moment_nm > stations[1].bending_moment_nm);
            let joiner = &stations[0].wing_joiner;
            assert!(joiner.steel.size_mm < joiner.glass.size_mm);
        }
    }

    #[test]
    fn a_load_that_the_wing_cannot_carry_is_a_problem() {
        let (mut variant, airfoils) = sample_variants().swap_remove(0);
        variant.spar.as_mut().unwrap().max_speed_m_per_s = Some(200.0);
        let result = design_model(&variant, &airfoils, MODE);
        let expected = Problem::SparTooWeak { position_mm: 0.0 };
        assert_eq!(result.spar_problem, Some(expected));
        assert!(result.stability.is_some());
    }

    #[test]
    fn the_table_covers_the_entered_range() {
        let (variant, airfoils) = sample_variants().swap_remove(0);
        let range = design_model(&variant, &airfoils, MODE)
            .stability
            .unwrap()
            .range;
        assert_eq!(range.len(), 5);
        assert!(range.iter().all(|row| row.decalage_degrees.is_some()));
    }

    #[test]
    fn a_tail_too_close_to_the_wing_is_a_problem() {
        let (mut variant, airfoils) = sample_variants().swap_remove(0);
        variant
            .horizontal_tail
            .as_mut()
            .unwrap()
            .distance_from_wing_mm = 100.0;
        let result = design_model(&variant, &airfoils, MODE);
        assert_eq!(result.problem, Some(Problem::TailTooClose));
        assert!(result.overview.is_some());
    }

    #[test]
    fn mass_area_and_aspect_ratio_need_no_airfoil() {
        for (mut variant, airfoils) in sample_variants() {
            let complete = design_model(&variant, &airfoils, MODE).overview.unwrap();
            for section in &mut variant.wing.sections {
                section.airfoil = None;
            }
            let result = design_model(&variant, &airfoils, MODE);
            assert_eq!(result.problem, Some(Problem::MissingAirfoil));
            let expected = Overview {
                best_glide_ratio: None,
                ..complete
            };
            assert_eq!(result.overview, Some(expected));

            variant.design.wing_loading_g_per_dm2 = None;
            let overview = design_model(&variant, &airfoils, MODE).overview.unwrap();
            assert!(overview.mass_g.is_none() && overview.area_dm2 > 0.0);
        }
    }

    #[test]
    fn a_missing_tail_is_suggested_and_gives_a_stable_model() {
        for (mut variant, airfoils) in sample_variants() {
            variant.horizontal_tail = None;
            let result = design_model(&variant, &airfoils, MODE);
            assert!(result.suggestions.horizontal_tail.is_some());
            let stability = result.stability.unwrap();
            assert!(stability.centers_of_gravity_mm.safe < stability.neutral_point_mm);
        }
    }

    #[test]
    fn a_new_model_has_all_flight_results() {
        let (variant, airfoils) = first_variant(samples::new_model("New".to_owned()), MODE);
        let result = design_model(&variant, &airfoils, MODE);
        assert_eq!(result.problem, None);
        let stability = result.stability.unwrap();
        assert!(stability.centers_of_gravity_mm.safe < stability.neutral_point_mm);
        let overview = result.overview.unwrap();
        assert!(overview.best_glide_ratio.is_some());
        // The suggested wing loading is rounded.
        assert!((overview.mass_without_wing_g.unwrap() - 900.0).abs() < 3.0);
    }

    #[test]
    fn a_best_point_outside_the_polars_is_uncertain() {
        let (variant, airfoils) = sample_variants().swap_remove(0);
        let design = design::design_model(&variant.to_domain(), &airfoils, MODE).unwrap();
        let mut points = design.performance.points[..2].to_vec();
        points[0].glide_ratio = 20.0;
        points[0].is_outside_polars = false;
        points[1].glide_ratio = 30.0;
        points[1].is_outside_polars = true;
        let expected = BestGlideRatio {
            value: 20.0,
            is_uncertain: true,
        };
        assert_eq!(best_glide_ratio(&points), Some(expected));
    }

    #[test]
    fn the_classic_mode_gives_other_results() {
        let glide_ratio = |mode| {
            let (variant, airfoils) = first_variant(samples::files().swap_remove(0), mode);
            let result = design_model(&variant, &airfoils, mode);
            assert_eq!(result.problem, None);
            result.overview.unwrap().best_glide_ratio.unwrap().value
        };
        let modern = glide_ratio(CalculationMode::Modern);
        let classic = glide_ratio(CalculationMode::Classic);
        assert!((modern - classic).abs() > 0.01);
        assert!((modern / classic - 1.0).abs() < 0.3);
    }
}
