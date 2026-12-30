use liftoff_core::airfoil as core_airfoil;
use liftoff_core::model as core;
use liftoff_core::units::{
    Degrees, Grams, GramsPerSquareDecimeter, MetersPerSecond, Millimeters, Percent,
};

use super::{
    Airfoil, CalculationMode, Design, FORMAT_VERSION, HorizontalTail, JoinerShape, LegacyValues,
    ModelFile, ModelFormat, NeutralPointRange, PanelBreak, Polar, Section, Spar, SparConstruction,
    UnknownFields, Variant, Wing, WingJoiner,
};

impl From<CalculationMode> for core::CalculationMode {
    fn from(mode: CalculationMode) -> Self {
        match mode {
            CalculationMode::Modern => Self::Modern,
            CalculationMode::Classic => Self::Classic,
        }
    }
}

impl ModelFile {
    /// A file without variants. It needs at least one before it can be written.
    pub fn new(id: String, name: String) -> Self {
        Self {
            format: ModelFormat::LiftoffModel,
            format_version: FORMAT_VERSION,
            id,
            name,
            description: None,
            modified_at: None,
            calculation_mode: None,
            airfoil_database_version: None,
            variants: Vec::new(),
            airfoils: Default::default(),
            unknown: UnknownFields::new(),
        }
    }

    pub fn to_domain(&self) -> core::Model {
        core::Model {
            name: self.name.clone(),
            calculation_mode: self.calculation_mode.map(Into::into),
            variants: self.variants.iter().map(Variant::to_domain).collect(),
            airfoils: self
                .airfoils
                .iter()
                .map(|(name, a)| (name.clone(), a.to_domain()))
                .collect(),
        }
    }
}

impl Variant {
    pub fn new(id: String, variant: &core::Variant) -> Self {
        let mut file = Self {
            id,
            name: String::new(),
            description: None,
            wing: Wing {
                sections: Vec::new(),
                unknown: UnknownFields::new(),
            },
            horizontal_tail: None,
            v_tail_opening_angle_degrees: None,
            design: Design::default(),
            neutral_point: None,
            spar: None,
            wing_joiner: None,
            spar_build: None,
            legacy: None,
            unknown: UnknownFields::new(),
        };
        file.update(variant);
        file
    }

    pub fn to_domain(&self) -> core::Variant {
        let neutral_point = self.neutral_point.as_ref();
        let spar = self.spar.as_ref();
        let legacy_break = self.legacy.as_ref().and_then(|l| l.simplified_panel_break);
        core::Variant {
            name: self.name.clone(),
            wing: core::Wing {
                sections: sections_to_domain(&self.wing.sections),
            },
            horizontal_tail: self
                .horizontal_tail
                .as_ref()
                .map(|tail| core::HorizontalTail {
                    distance_from_wing_mm: Millimeters(tail.distance_from_wing_mm),
                    sections: sections_to_domain(&tail.sections),
                }),
            v_tail_opening_angle_degrees: self.v_tail_opening_angle_degrees.map(Degrees),
            design: core::DesignInputs {
                wing_loading_g_per_dm2: self
                    .design
                    .wing_loading_g_per_dm2
                    .map(GramsPerSquareDecimeter),
                mass_without_wing_g: self.design.mass_without_wing_g.map(Grams),
                static_margin_percent: self.design.static_margin_percent.map(Percent),
                lift_coefficient: self.design.lift_coefficient,
                tail_arm_mm: self.design.tail_arm_mm.map(Millimeters),
                center_of_gravity_mm: self.design.center_of_gravity_mm.map(Millimeters),
                decalage_degrees: self.design.decalage_degrees.map(Degrees),
            },
            neutral_point: core::NeutralPointInputs {
                min_lift_coefficient: neutral_point.and_then(|n| n.min_lift_coefficient),
                max_lift_coefficient: neutral_point.and_then(|n| n.max_lift_coefficient),
            },
            spar: core::SparInputs {
                construction: spar.and_then(|s| s.construction).map(|c| match c {
                    SparConstruction::Carbon => core::SparConstruction::Carbon,
                    SparConstruction::Pine => core::SparConstruction::Pine,
                }),
                max_lift_coefficient: spar.and_then(|s| s.max_lift_coefficient),
                max_speed_m_per_s: spar.and_then(|s| s.max_speed_m_per_s).map(MetersPerSecond),
            },
            wing_joiner: self
                .wing_joiner
                .as_ref()
                .and_then(|j| j.shape)
                .map(|shape| match shape {
                    JoinerShape::Rectangular => core::WingJoinerShape::Rectangular,
                    JoinerShape::Round => core::WingJoinerShape::Round,
                }),
            legacy_panel_break: legacy_break.map(|b| core::LegacyPanelBreak {
                position_mm: Millimeters(b.position_mm),
                chord_mm: Millimeters(b.chord_mm),
            }),
        }
    }

    /// Takes over all values from the core. The id, the description and unknown fields stay.
    pub fn update(&mut self, variant: &core::Variant) {
        self.name.clone_from(&variant.name);
        update_sections(&mut self.wing.sections, &variant.wing.sections);

        match &variant.horizontal_tail {
            None => self.horizontal_tail = None,
            Some(tail) => {
                let file = self.horizontal_tail.get_or_insert_with(|| HorizontalTail {
                    distance_from_wing_mm: 0.0,
                    sections: Vec::new(),
                    unknown: UnknownFields::new(),
                });
                file.distance_from_wing_mm = tail.distance_from_wing_mm.0;
                update_sections(&mut file.sections, &tail.sections);
            }
        }

        self.v_tail_opening_angle_degrees = variant.v_tail_opening_angle_degrees.map(|v| v.0);

        let design = &variant.design;
        self.design.wing_loading_g_per_dm2 = design.wing_loading_g_per_dm2.map(|v| v.0);
        self.design.mass_without_wing_g = design.mass_without_wing_g.map(|v| v.0);
        self.design.static_margin_percent = design.static_margin_percent.map(|v| v.0);
        self.design.lift_coefficient = design.lift_coefficient;
        self.design.tail_arm_mm = design.tail_arm_mm.map(|v| v.0);
        self.design.center_of_gravity_mm = design.center_of_gravity_mm.map(|v| v.0);
        self.design.decalage_degrees = design.decalage_degrees.map(|v| v.0);

        let mut neutral_point = self.neutral_point.take().unwrap_or_default();
        neutral_point.min_lift_coefficient = variant.neutral_point.min_lift_coefficient;
        neutral_point.max_lift_coefficient = variant.neutral_point.max_lift_coefficient;
        self.neutral_point = Some(neutral_point).filter(|n| *n != NeutralPointRange::default());

        let mut spar = self.spar.take().unwrap_or_default();
        spar.construction = variant.spar.construction.map(|c| match c {
            core::SparConstruction::Carbon => SparConstruction::Carbon,
            core::SparConstruction::Pine => SparConstruction::Pine,
        });
        spar.max_lift_coefficient = variant.spar.max_lift_coefficient;
        spar.max_speed_m_per_s = variant.spar.max_speed_m_per_s.map(|v| v.0);
        self.spar = Some(spar).filter(|s| *s != Spar::default());

        let mut joiner = self.wing_joiner.take().unwrap_or_default();
        joiner.shape = variant.wing_joiner.map(|shape| match shape {
            core::WingJoinerShape::Rectangular => JoinerShape::Rectangular,
            core::WingJoinerShape::Round => JoinerShape::Round,
        });
        self.wing_joiner = Some(joiner).filter(|j| *j != WingJoiner::default());

        let mut legacy = self.legacy.take().unwrap_or_default();
        legacy.simplified_panel_break = variant.legacy_panel_break.map(|b| PanelBreak {
            position_mm: b.position_mm.0,
            chord_mm: b.chord_mm.0,
        });
        self.legacy = Some(legacy).filter(|l| *l != LegacyValues::default());
    }
}

impl Airfoil {
    pub fn new(airfoil: &core_airfoil::Airfoil) -> Self {
        Self {
            coordinates: airfoil.coordinates.iter().map(|c| [c.x, c.y]).collect(),
            polars: airfoil
                .polars
                .iter()
                .map(|polar| Polar {
                    reynolds: polar.reynolds,
                    method: None,
                    confidence: None,
                    points: polar
                        .points
                        .iter()
                        .map(|p| [p.lift_coefficient, p.drag_coefficient])
                        .collect(),
                    unknown: UnknownFields::new(),
                })
                .collect(),
            ..Self::default()
        }
    }

    pub fn to_domain(&self) -> core_airfoil::Airfoil {
        core_airfoil::Airfoil {
            coordinates: self
                .coordinates
                .iter()
                .map(|&[x, y]| core_airfoil::Coordinate { x, y })
                .collect(),
            polars: self
                .polars
                .iter()
                .map(|polar| core_airfoil::Polar {
                    reynolds: polar.reynolds,
                    points: polar
                        .points
                        .iter()
                        .map(
                            |&[lift_coefficient, drag_coefficient]| core_airfoil::PolarPoint {
                                lift_coefficient,
                                drag_coefficient,
                            },
                        )
                        .collect(),
                })
                .collect(),
        }
    }
}

fn sections_to_domain(sections: &[Section]) -> Vec<core::Section> {
    sections
        .iter()
        .map(|section| core::Section {
            position_mm: Millimeters(section.position_mm),
            chord_mm: Millimeters(section.chord_mm),
            sweep_offset_mm: section.sweep_offset_mm.map(Millimeters),
            airfoil: section.airfoil.clone(),
            thickness_percent: section.thickness_percent.map(Percent),
            spar_width_mm: section.spar_width_mm.map(Millimeters),
        })
        .collect()
}

/// Unknown fields stay with their section. If sections were added or removed, the position tells
/// which one is which.
fn update_sections(file: &mut Vec<Section>, sections: &[core::Section]) {
    let old = std::mem::take(file);
    let is_same_count = old.len() == sections.len();
    *file = sections
        .iter()
        .enumerate()
        .map(|(i, section)| {
            let before = if is_same_count {
                old.get(i)
            } else {
                old.iter().find(|o| o.position_mm == section.position_mm.0)
            };
            Section {
                position_mm: section.position_mm.0,
                chord_mm: section.chord_mm.0,
                sweep_offset_mm: section.sweep_offset_mm.map(|v| v.0),
                airfoil: section.airfoil.clone(),
                thickness_percent: section.thickness_percent.map(|v| v.0),
                spar_width_mm: section.spar_width_mm.map(|v| v.0),
                unknown: before.map(|o| o.unknown.clone()).unwrap_or_default(),
            }
        })
        .collect();
}
