//! Mirrors the types of the other crates, so that these need not know UniFFI. The compiler reports a
//! difference. Meaning and units are documented there.

use liftoff_adapters::{full_size_plan, liftoff_file};
use liftoff_use_cases::{
    calculation, model_files, plan, spar_build, suggestions, test_flight, wing_designer,
};

type UnknownFields = liftoff_file::UnknownFields;

type CalculationMode = liftoff_file::CalculationMode;
type Variant = liftoff_file::Variant;
type Wing = liftoff_file::Wing;
type HorizontalTail = liftoff_file::HorizontalTail;
type WingSection = liftoff_file::Section;
type DesignInputs = liftoff_file::Design;
type NeutralPointRange = liftoff_file::NeutralPointRange;
type SparInputs = liftoff_file::Spar;
type SparConstruction = liftoff_file::SparConstruction;
type WingJoinerInputs = liftoff_file::WingJoiner;
type JoinerShape = liftoff_file::JoinerShape;
type SparBuild = liftoff_file::SparBuild;
type RovingCut = liftoff_file::RovingCut;
type LegacyValues = liftoff_file::LegacyValues;
type PanelBreak = liftoff_file::PanelBreak;
type Suggestions = suggestions::Suggestions;
type DesignResult = calculation::DesignResult;
type Overview = calculation::Overview;
type BestGlideRatio = calculation::BestGlideRatio;
type Details = calculation::Details;
type AirfoilFigures = calculation::AirfoilResult;
type VTailFigures = calculation::VTailResult;
type Stability = calculation::Stability;
type StabilityAtLift = calculation::StabilityAtLift;
type CentersOfGravity = calculation::CentersOfGravity;
type Performance = calculation::PerformanceResult;
type PerformancePoint = calculation::PointResult;
type Spar = calculation::SparResult;
type SparStation = calculation::StationResult;
type RovingBuild = spar_build::RovingBuild;
type CapBuild = spar_build::CapBuild;
type WingSparCap = spar_build::WingSparCap;
type JoinerSizes = calculation::JoinerResult;
type JoinerRod = calculation::RodResult;
type Problem = calculation::Problem;
type FlightSettings = test_flight::Settings;
type StartMode = test_flight::StartMode;
type TestFlightResult = test_flight::TestFlightResult;
type Flight = test_flight::FlightResult;
type FittingFlight = test_flight::FittingResult;
type Trim = test_flight::TrimResult;
type FlightPoint = test_flight::PointResult;
type Verdict = test_flight::VerdictResult;
type ImportNote = model_files::Note;
type PlanFormat = plan::PlanFormat;
type PlanLanguage = plan::PlanLanguage;
type Surface = wing_designer::Surface;
type PlanError = full_size_plan::PlanError;

uniffi::custom_type!(UnknownFields, String, {
    remote,
    lower: |fields| serde_json::Value::Object(fields).to_string(),
    try_lift: |text| Ok(serde_json::from_str(&text)?),
});

#[uniffi::remote(Enum)]
pub enum CalculationMode {
    Modern,
    Classic,
}

#[uniffi::remote(Record)]
pub struct Variant {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub wing: Wing,
    pub horizontal_tail: Option<HorizontalTail>,
    pub v_tail_opening_angle_degrees: Option<f64>,
    pub design: DesignInputs,
    pub neutral_point: Option<NeutralPointRange>,
    pub spar: Option<SparInputs>,
    pub wing_joiner: Option<WingJoinerInputs>,
    pub spar_build: Option<SparBuild>,
    pub legacy: Option<LegacyValues>,
    pub unknown: UnknownFields,
}

#[uniffi::remote(Record)]
pub struct Wing {
    pub sections: Vec<WingSection>,
    pub unknown: UnknownFields,
}

#[uniffi::remote(Record)]
pub struct HorizontalTail {
    pub distance_from_wing_mm: f64,
    pub sections: Vec<WingSection>,
    pub unknown: UnknownFields,
}

#[uniffi::remote(Record)]
pub struct WingSection {
    pub position_mm: f64,
    pub chord_mm: f64,
    pub sweep_offset_mm: Option<f64>,
    pub airfoil: Option<String>,
    pub thickness_percent: Option<f64>,
    pub spar_width_mm: Option<f64>,
    pub unknown: UnknownFields,
}

#[uniffi::remote(Record)]
pub struct DesignInputs {
    pub wing_loading_g_per_dm2: Option<f64>,
    pub mass_without_wing_g: Option<f64>,
    pub static_margin_percent: Option<f64>,
    pub lift_coefficient: Option<f64>,
    pub tail_arm_mm: Option<f64>,
    pub center_of_gravity_mm: Option<f64>,
    pub decalage_degrees: Option<f64>,
    pub unknown: UnknownFields,
}

#[uniffi::remote(Record)]
pub struct NeutralPointRange {
    pub min_lift_coefficient: Option<f64>,
    pub max_lift_coefficient: Option<f64>,
    pub unknown: UnknownFields,
}

#[uniffi::remote(Record)]
pub struct SparInputs {
    pub construction: Option<SparConstruction>,
    pub max_lift_coefficient: Option<f64>,
    pub max_speed_m_per_s: Option<f64>,
    pub unknown: UnknownFields,
}

#[uniffi::remote(Enum)]
pub enum SparConstruction {
    Carbon,
    Pine,
}

#[uniffi::remote(Record)]
pub struct WingJoinerInputs {
    pub shape: Option<JoinerShape>,
    pub unknown: UnknownFields,
}

#[uniffi::remote(Enum)]
pub enum JoinerShape {
    Rectangular,
    Round,
}

#[uniffi::remote(Record)]
pub struct SparBuild {
    pub confirmed_cuts: Vec<RovingCut>,
    pub left_upper_laid_mm: Vec<f64>,
    pub left_lower_laid_mm: Vec<f64>,
    pub right_upper_laid_mm: Vec<f64>,
    pub right_lower_laid_mm: Vec<f64>,
    pub unknown: UnknownFields,
}

#[uniffi::remote(Record)]
pub struct RovingCut {
    pub length_mm: f64,
    pub count: u32,
}

#[uniffi::remote(Record)]
pub struct LegacyValues {
    pub simplified_panel_break: Option<PanelBreak>,
    pub unknown: UnknownFields,
}

#[uniffi::remote(Record)]
pub struct PanelBreak {
    pub position_mm: f64,
    pub chord_mm: f64,
}

#[uniffi::remote(Record)]
pub struct Suggestions {
    pub wing_loading_g_per_dm2: Option<f64>,
    pub static_margin_percent: Option<f64>,
    pub horizontal_tail: Option<HorizontalTail>,
}

#[uniffi::remote(Record)]
pub struct DesignResult {
    pub suggestions: Suggestions,
    pub overview: Option<Overview>,
    pub details: Option<Details>,
    pub stability: Option<Stability>,
    pub performance: Option<Performance>,
    pub problem: Option<Problem>,
    pub spar: Option<Spar>,
    pub spar_problem: Option<Problem>,
}

#[uniffi::remote(Record)]
pub struct Overview {
    pub mass_g: Option<f64>,
    pub mass_without_wing_g: Option<f64>,
    pub usual_airfoil_thickness_percent: Option<f64>,
    pub area_dm2: f64,
    pub aspect_ratio: f64,
    pub best_glide_ratio: Option<BestGlideRatio>,
}

#[uniffi::remote(Record)]
pub struct BestGlideRatio {
    pub value: f64,
    pub is_uncertain: bool,
}

#[uniffi::remote(Record)]
pub struct Details {
    pub root_airfoil: AirfoilFigures,
    pub tip_airfoil: AirfoilFigures,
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
    pub vertical_tail_area_dm2: f64,
    pub v_tail: Option<VTailFigures>,
    pub horizontal_tail_volume_coefficient: f64,
    pub thies_yaw_stability_factor: f64,
}

#[uniffi::remote(Record)]
pub struct AirfoilFigures {
    pub name: String,
    pub zero_lift_angle_degrees: f64,
    pub zero_lift_moment_coefficient: f64,
}

#[uniffi::remote(Record)]
pub struct VTailFigures {
    pub opening_angle_degrees: f64,
    pub horizontal_area_dm2: f64,
    pub vertical_area_dm2: f64,
    pub is_too_steep: bool,
}

#[uniffi::remote(Record)]
pub struct Stability {
    pub centers_of_gravity_mm: CentersOfGravity,
    pub neutral_point_mm: f64,
    pub althaus_mm: f64,
    pub perseke_mm: f64,
    pub schenk_mm: f64,
    pub mean_aerodynamic_chord_mm: f64,
    pub tail_arm_mm: f64,
    pub wing_aerodynamic_center_mm: f64,
    pub tail_aerodynamic_center_mm: f64,
    pub tail_area_dm2: f64,
    pub tail_aspect_ratio: f64,
    pub tail_mean_aerodynamic_chord_mm: f64,
    pub v_tail: Option<VTailFigures>,
    pub range: Vec<StabilityAtLift>,
}

#[uniffi::remote(Record)]
pub struct StabilityAtLift {
    pub lift_coefficient: f64,
    pub center_of_pressure_mm: f64,
    pub centers_of_gravity_mm: CentersOfGravity,
    pub decalage_degrees: Option<f64>,
}

#[uniffi::remote(Record)]
pub struct CentersOfGravity {
    pub safe: f64,
    pub glide: f64,
    pub speed: f64,
}

#[uniffi::remote(Record)]
pub struct Performance {
    pub points: Vec<PerformancePoint>,
    pub allround_index: f64,
    pub thermal_index: f64,
    pub speed_index: f64,
}

#[uniffi::remote(Record)]
pub struct PerformancePoint {
    pub lift_coefficient: f64,
    pub speed_m_per_s: f64,
    pub reynolds: f64,
    pub reynolds_at_root: f64,
    pub reynolds_at_tip: f64,
    pub profile_drag_coefficient: f64,
    pub induced_drag_coefficient: f64,
    pub other_drag_coefficient: f64,
    pub drag_coefficient: f64,
    pub glide_ratio: f64,
    pub sink_rate_m_per_s: f64,
    pub decalage_degrees: f64,
    pub center_of_gravity_mm: f64,
    pub is_uncertain: bool,
}

#[uniffi::remote(Record)]
pub struct Spar {
    pub max_lift_n: f64,
    pub stations: Vec<SparStation>,
    pub roving_build: Option<RovingBuild>,
}

#[uniffi::remote(Record)]
pub struct RovingBuild {
    pub cuts: Vec<RovingCut>,
    pub count_per_cap: u32,
    pub caps: Vec<CapBuild>,
    pub is_changed: bool,
}

#[uniffi::remote(Record)]
pub struct CapBuild {
    pub cap: WingSparCap,
    pub laid_mm: Vec<Vec<f64>>,
    pub laid_count: u32,
    pub unused_mm: Vec<f64>,
    pub laid_at_stations: Vec<u32>,
}

#[uniffi::remote(Enum)]
pub enum WingSparCap {
    LeftUpper,
    LeftLower,
    RightUpper,
    RightLower,
}

#[uniffi::remote(Record)]
pub struct SparStation {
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
    pub wing_joiner: JoinerSizes,
}

#[uniffi::remote(Record)]
pub struct JoinerSizes {
    pub carbon: JoinerRod,
    pub glass: JoinerRod,
    pub steel: JoinerRod,
    pub max_width_mm: f64,
    pub max_height_mm: f64,
}

#[uniffi::remote(Record)]
pub struct JoinerRod {
    pub size_mm: Option<f64>,
    pub fits: bool,
}

#[uniffi::remote(Enum)]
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

#[uniffi::remote(Record)]
pub struct FlightSettings {
    pub center_of_gravity_mm: f64,
    pub decalage_degrees: Option<f64>,
    pub mass_g: f64,
    pub start: StartMode,
}

#[uniffi::remote(Enum)]
pub enum StartMode {
    Glide,
    NoseDown,
}

#[uniffi::remote(Record)]
pub struct TestFlightResult {
    pub flight: Option<Flight>,
    pub fitting: Option<FittingFlight>,
    pub problem: Option<Problem>,
}

#[uniffi::remote(Record)]
pub struct Flight {
    pub decalage_degrees: f64,
    pub verdict: Verdict,
    pub is_crash: bool,
    pub static_margin_percent: f64,
    pub trim: Option<Trim>,
    pub points: Vec<FlightPoint>,
}

#[uniffi::remote(Record)]
pub struct FittingFlight {
    pub decalage_degrees: f64,
    pub points: Vec<FlightPoint>,
}

#[uniffi::remote(Record)]
pub struct Trim {
    pub lift_coefficient: f64,
    pub speed_m_per_s: f64,
    pub glide_ratio: f64,
    pub sink_rate_m_per_s: f64,
}

#[uniffi::remote(Record)]
pub struct FlightPoint {
    pub time_s: f64,
    pub distance_m: f64,
    pub height_m: f64,
    pub pitch_degrees: f64,
    pub is_stalled: bool,
}

#[uniffi::remote(Enum)]
pub enum Verdict {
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

#[uniffi::remote(Enum)]
pub enum ImportNote {
    VariantSkipped { variant: String },
    PanelBreakConflict { variant: String },
    PanelBreakWithoutSweep { variant: String },
    PanelBreakSkipped { variant: String },
    PanelBreakOutOfOrder { variant: String },
    TailSkipped { variant: String },
    AirfoilUnclear { airfoil: String },
}

#[uniffi::remote(Enum)]
pub enum PlanFormat {
    Page,
    Sheets,
    AirfoilTemplates,
    Dxf,
}

#[uniffi::remote(Enum)]
pub enum PlanLanguage {
    German,
    English,
}

#[uniffi::remote(Error)]
pub enum PlanError {
    MissingAirfoil,
    SheetingTooThick,
    TooLarge,
}

#[uniffi::remote(Enum)]
pub enum Surface {
    Wing,
    HorizontalTail,
}
