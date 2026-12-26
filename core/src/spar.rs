use crate::design::design_planform;
use crate::error::{CalculationError, Input};
use crate::model::{CalculationMode, Section, SparConstruction, Variant, WingJoinerShape};
use crate::planform::interpolate;
use crate::units::{CubicMillimeters, Millimeters, NewtonMillimeters, Newtons, SquareMillimeters};

const STATION_DISTANCE_MM: f64 = 100.0;
/// Upper and lower skin together.
const SKIN_THICKNESS_MM: f64 = 1.6;
/// One carbon roving with 24,000 filaments.
const ROVING_AREA_MM2: f64 = 1.4;
const MIN_PLYWOOD_WEB_MM: f64 = 0.8;
/// Room for the sheath of the joiner in the spar.
const JOINER_CLEARANCE_MM: f64 = 3.0;

/// Allowed stress in N/mm².
struct Strength {
    cap_bending: f64,
    web_shear: f64,
    core_shear: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Spar {
    pub max_lift_n: Newtons,
    /// At the wing root.
    pub max_bending_moment_nmm: NewtonMillimeters,
    pub stations: Vec<SparStation>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SparStation {
    pub position_mm: Millimeters,
    pub spar_width_mm: Millimeters,
    pub airfoil_thickness_mm: Millimeters,
    pub bending_moment_nmm: NewtonMillimeters,
    pub shear_force_n: Newtons,
    pub section_modulus_mm3: CubicMillimeters,
    /// Cross-section of the web that the shear force needs.
    pub shear_area_mm2: SquareMillimeters,
    pub shear_web_height_mm: Millimeters,
    pub spar_cap_height_mm: Millimeters,
    pub roving_count: u32,
    pub shear_web_thickness_mm: Millimeters,
    pub core_shear_capacity_n: Newtons,
    pub wing_joiner: Option<JoinerSizes>,
}

/// Smallest width or diameter that carries the bending moment. `None` if the joiner does not fit.
#[derive(Debug, Clone, PartialEq)]
pub struct JoinerSizes {
    pub carbon_mm: Option<Millimeters>,
    pub glass_mm: Option<Millimeters>,
    pub steel_mm: Option<Millimeters>,
    pub max_width_mm: Millimeters,
    pub max_height_mm: Millimeters,
    /// `None` for a round joiner.
    pub height_mm: Option<Millimeters>,
}

impl JoinerSizes {
    /// Whether a joiner with this width or diameter has room between the spar caps.
    pub fn fits(&self, size: Millimeters) -> bool {
        let height = self.height_mm.unwrap_or(size);
        size.0 <= self.max_width_mm.0 && height.0 > 0.0 && height.0 <= self.max_height_mm.0
    }
}

pub fn spar(variant: &Variant, mode: CalculationMode) -> Result<Spar, CalculationError> {
    let planform = design_planform(variant, mode)?;
    let half_span = planform.tip().y;
    let shape = match mode {
        CalculationMode::Modern => SparShape::modern(variant)?,
        CalculationMode::Classic => {
            SparShape::classic(variant, planform.root_chord(), planform.tip().chord)
        }
    };
    let construction = variant
        .spar
        .construction
        .unwrap_or(SparConstruction::Carbon);
    let strength = strength(construction);

    // Half the air density of 1.2 kg/m³. The lift is spread evenly over the span.
    let lift_coefficient = variant.spar.max_lift_coefficient.unwrap_or(1.0);
    let speed = variant.spar.max_speed_m_per_s.map_or(40.0, |v| v.0);
    let max_lift = 0.6 * lift_coefficient * speed.powi(2) * planform.area() / 1e6;
    let load_per_mm = max_lift / 2.0 / half_span;

    let stations = positions(half_span, mode)
        .into_iter()
        .map(|position| {
            let outside = (half_span - position).max(0.0);
            // Outside the tip the old Liftoff takes the smaller moment of the last two stations.
            let moment_arm = if position > half_span {
                (half_span % STATION_DISTANCE_MM).min(position - half_span)
            } else {
                outside
            };
            let bending_moment = load_per_mm * moment_arm.powi(2) / 2.0;
            let shear_force = load_per_mm * outside;
            let width = shape.width_at(position);
            let thickness = shape.thickness_at(position);
            let height = thickness - SKIN_THICKNESS_MM;

            // Rectangle minus the core: W = b (H³ - h³) / (6 H)
            let section_modulus = bending_moment / strength.cap_bending;
            let web_height_cubed = height.powi(3) - 6.0 * height * section_modulus / width;
            if height <= 0.0 || width <= 0.0 || web_height_cubed <= 0.0 {
                return Err(CalculationError::SparTooWeak {
                    position_mm: Millimeters(position),
                });
            }
            let web_height = web_height_cubed.cbrt();
            let cap_height = (height - web_height) / 2.0;
            let shear_area = shear_force / strength.web_shear;
            let web_thickness = shear_area / (2.0 * web_height);
            let min_web_thickness = match construction {
                SparConstruction::Carbon => 0.0,
                SparConstruction::Pine => MIN_PLYWOOD_WEB_MM,
            };
            Ok(SparStation {
                position_mm: Millimeters(position),
                spar_width_mm: Millimeters(width),
                airfoil_thickness_mm: Millimeters(thickness),
                bending_moment_nmm: NewtonMillimeters(bending_moment),
                shear_force_n: Newtons(shear_force),
                section_modulus_mm3: CubicMillimeters(section_modulus),
                shear_area_mm2: SquareMillimeters(shear_area),
                shear_web_height_mm: Millimeters(web_height),
                spar_cap_height_mm: Millimeters(cap_height),
                roving_count: roving_count(cap_height * width),
                shear_web_thickness_mm: Millimeters(web_thickness.max(min_web_thickness)),
                core_shear_capacity_n: Newtons(strength.core_shear * width * web_height),
                wing_joiner: variant
                    .wing_joiner
                    .map(|shape| joiner_sizes(shape, bending_moment, width, web_height)),
            })
        })
        .collect::<Result<_, _>>()?;

    Ok(Spar {
        max_lift_n: Newtons(max_lift),
        max_bending_moment_nmm: NewtonMillimeters(load_per_mm * half_span.powi(2) / 2.0),
        stations,
    })
}

fn strength(construction: SparConstruction) -> Strength {
    match construction {
        SparConstruction::Carbon => Strength {
            cap_bending: 800.0,
            web_shear: 80.0,
            core_shear: 0.8,
        },
        SparConstruction::Pine => Strength {
            cap_bending: 70.0,
            web_shear: 20.0,
            core_shear: 0.1,
        },
    }
}

/// The modern mode ends at the tip. The classic mode goes on for up to 100 mm.
fn positions(half_span: f64, mode: CalculationMode) -> Vec<f64> {
    let full_steps = (half_span / STATION_DISTANCE_MM) as u32;
    let mut positions: Vec<f64> = (0..=full_steps)
        .map(|step| f64::from(step) * STATION_DISTANCE_MM)
        .collect();
    match mode {
        CalculationMode::Classic => positions.push(f64::from(full_steps + 1) * STATION_DISTANCE_MM),
        CalculationMode::Modern if f64::from(full_steps) * STATION_DISTANCE_MM < half_span => {
            positions.push(half_span);
        }
        CalculationMode::Modern => {}
    }
    positions
}

fn roving_count(cap_area_mm2: f64) -> u32 {
    (cap_area_mm2 / ROVING_AREA_MM2).round() as u32
}

fn joiner_sizes(
    shape: WingJoinerShape,
    bending_moment: f64,
    spar_width: f64,
    web_height: f64,
) -> JoinerSizes {
    let height = web_height - JOINER_CLEARANCE_MM;
    let size = |allowed_stress: f64| {
        let section_modulus = bending_moment / allowed_stress;
        match shape {
            // W = b h² / 6
            WingJoinerShape::Rectangular if height <= 0.0 => None,
            WingJoinerShape::Rectangular => Some(6.0 * section_modulus / height.powi(2)),
            // W = π d³ / 32, rounded to 0.1 d³
            WingJoinerShape::Round => Some((section_modulus / 0.1).cbrt()),
        }
        .map(Millimeters)
    };
    JoinerSizes {
        carbon_mm: size(800.0),
        glass_mm: size(750.0),
        steel_mm: size(1200.0),
        max_width_mm: Millimeters(spar_width - JOINER_CLEARANCE_MM),
        max_height_mm: Millimeters(height),
        height_mm: match shape {
            WingJoinerShape::Rectangular => Some(Millimeters(height)),
            WingJoinerShape::Round => None,
        },
    }
}

/// Values along the half span. Chord in mm, thickness in percent of the chord.
struct SparShape {
    width: Vec<(f64, f64)>,
    chord: Vec<(f64, f64)>,
    thickness_percent: Vec<(f64, f64)>,
    continues_outside_tip: bool,
}

impl SparShape {
    fn modern(variant: &Variant) -> Result<Self, CalculationError> {
        let sections = &variant.wing.sections;
        let entered = |value: fn(&Section) -> Option<f64>, input: Input| {
            let points: Vec<_> = sections
                .iter()
                .filter_map(|s| Some((s.position_mm.0, value(s)?)))
                .collect();
            if points.is_empty() {
                Err(CalculationError::MissingInput(input))
            } else {
                Ok(points)
            }
        };
        Ok(Self {
            width: entered(|s| s.spar_width_mm.map(|w| w.0), Input::SparWidth)?,
            chord: sections
                .iter()
                .map(|s| (s.position_mm.0, s.chord_mm.0))
                .collect(),
            thickness_percent: entered(
                |s| s.thickness_percent.map(|t| t.0),
                Input::AirfoilThickness,
            )?,
            continues_outside_tip: false,
        })
    }

    /// The old Liftoff adds up the positions of the panel breaks, although each one is measured
    /// from the center line (varianten.pas, GetInterpolierteDatenAt).
    fn classic(variant: &Variant, root_chord: f64, tip_chord: f64) -> Self {
        let sections = &variant.wing.sections;
        let (root, tip) = (&sections[0], &sections[sections.len() - 1]);
        let half_span = tip.position_mm.0;
        let width = |s: &Section| s.spar_width_mm.map_or(0.0, |w| w.0);
        let thickness = |s: &Section| s.thickness_percent.map_or(0.0, |t| t.0);

        let mut chord = vec![(0.0, root_chord)];
        let mut thickness_percent = vec![(0.0, thickness(root))];
        let mut position = 0.0;
        for section in &sections[1..sections.len() - 1] {
            if section.sweep_offset_mm.is_none() {
                continue;
            }
            position += section.position_mm.0;
            chord.push((position, section.chord_mm.0));
            thickness_percent.push((position, thickness(section)));
        }
        let end = half_span.max(position);
        chord.push((end, tip_chord));
        thickness_percent.push((end, thickness(tip)));
        Self {
            width: vec![(0.0, width(root)), (half_span, width(tip))],
            chord,
            thickness_percent,
            continues_outside_tip: true,
        }
    }

    fn width_at(&self, position: f64) -> f64 {
        self.value_at(&self.width, position)
    }

    fn thickness_at(&self, position: f64) -> f64 {
        self.value_at(&self.chord, position) * self.value_at(&self.thickness_percent, position)
            / 100.0
    }

    fn value_at(&self, points: &[(f64, f64)], position: f64) -> f64 {
        if let (true, [.., from, to]) = (self.continues_outside_tip, points)
            && position > to.0
            && to.0 > from.0
        {
            return from.1 + (to.1 - from.1) * (position - from.0) / (to.0 - from.0);
        }
        interpolate(points, position)
    }
}
