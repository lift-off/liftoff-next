use std::collections::{BTreeMap, BTreeSet};

use roxmltree::{Document, Node};

use super::id::derive_id;
use super::xml::{self, ImportError, child, child_number, children, non_empty};
use crate::liftoff_file::{
    Airfoil, Design, HorizontalTail, JoinerShape, LegacyValues, ModelFile, NeutralPointRange,
    PanelBreak, Section, Spar, SparConstruction, UnknownFields, Variant, Wing, WingJoiner,
};

#[derive(Debug, Clone, PartialEq)]
pub struct ImportedModel {
    pub file: ModelFile,
    pub notes: Vec<ImportNote>,
}

/// Something the user should know about an imported model.
#[derive(Debug, Clone, PartialEq)]
pub enum ImportNote {
    /// The variant has no wingspan, root chord or tip chord.
    IncompleteVariantSkipped {
        variant: String,
    },
    /// The old file has two different panel breaks. The wing uses the ones from the wing geometry,
    /// `simplified` is kept for the classic mode.
    PanelBreakConflict {
        variant: String,
        simplified: PanelBreak,
    },
    /// The panel break is only in the basic data, without a sweep offset.
    PanelBreakWithoutSweep {
        variant: String,
    },
    /// The panel break has no chord or no position.
    PanelBreakSkipped {
        variant: String,
        position_mm: f64,
    },
    /// The panel break is not between its neighbors, for example outside the tip. It is kept,
    /// because the old Liftoff calculated with it.
    PanelBreakOutOfOrder {
        variant: String,
        position_mm: f64,
    },
    /// The horizontal tail has no root or tip chord.
    IncompleteTailSkipped {
        variant: String,
    },
    AirfoilMissing {
        airfoil: String,
    },
}

/// Imports a `.mdl` file.
///
/// `name` is the file name without extension, because the old file does not contain a name.
/// `find_airfoil` gets the names from the file as they are, see
/// [`find_airfoil_name`](super::find_airfoil_name).
pub fn import_model(
    content: &[u8],
    name: &str,
    mut find_airfoil: impl FnMut(&str) -> Option<Airfoil>,
) -> Result<ImportedModel, ImportError> {
    let text = xml::decode(content);
    let document = Document::parse(&text).map_err(ImportError::Xml)?;
    let root = xml::root(&document, "modell")?;
    let id = derive_id(&[content]);

    let mut notes = Vec::new();
    let mut variants = Vec::new();
    for (index, node) in children(child(root, "varianten"), "variante").enumerate() {
        variants.extend(import_variant(node, &id, index, &mut notes)?);
    }
    if variants.is_empty() {
        return Err(ImportError::NoUsableVariant);
    }

    let airfoils = collect_airfoils(&variants, &mut find_airfoil, &mut notes);
    let file = ModelFile {
        description: non_empty(child(root, "description").and_then(|n| n.text())),
        variants,
        airfoils,
        ..ModelFile::new(id, name.trim().to_owned())
    };
    Ok(ImportedModel { file, notes })
}

fn collect_airfoils(
    variants: &[Variant],
    find_airfoil: &mut impl FnMut(&str) -> Option<Airfoil>,
    notes: &mut Vec<ImportNote>,
) -> BTreeMap<String, Airfoil> {
    let sections = variants.iter().flat_map(|v| &v.wing.sections);
    let names: BTreeSet<&String> = sections.filter_map(|s| s.airfoil.as_ref()).collect();
    let mut airfoils = BTreeMap::new();
    for name in names {
        match find_airfoil(name) {
            Some(airfoil) => _ = airfoils.insert(name.clone(), airfoil),
            None => notes.push(ImportNote::AirfoilMissing {
                airfoil: name.clone(),
            }),
        }
    }
    airfoils
}

/// `None` if the variant is incomplete.
fn import_variant(
    node: Node<'_, '_>,
    model_id: &str,
    index: usize,
    notes: &mut Vec<ImportNote>,
) -> Result<Option<Variant>, ImportError> {
    let number = |name| child_number(Some(node), name);
    let positive = |name| Ok(number(name)?.filter(|&v| v > 0.0));
    let name = node.attribute("name").unwrap_or_default().to_owned();

    let Some((wing, legacy)) = import_wing(node, &name, notes)? else {
        notes.push(ImportNote::IncompleteVariantSkipped { variant: name });
        return Ok(None);
    };

    // The defaults are those of the old Liftoff (varianten.pas, TModellVariante.Load).
    Ok(Some(Variant {
        id: derive_id(&[model_id.as_bytes(), &index.to_be_bytes(), name.as_bytes()]),
        description: non_empty(node.attribute("beschreibung")),
        wing,
        horizontal_tail: import_horizontal_tail(node, &name, notes)?,
        v_tail_opening_angle_degrees: None,
        design: Design {
            wing_loading_g_per_dm2: positive("Flaechenbelastung")?,
            static_margin_percent: number("Stabilitaetsmass")?,
            lift_coefficient: positive("Schwerpunkt")?,
            tail_arm_mm: positive("Leitwerkshebel")?.map(decimeters_to_millimeters),
            ..Design::default()
        },
        neutral_point: Some(NeutralPointRange {
            min_lift_coefficient: Some(number("ParamFromCa")?.unwrap_or(0.1)),
            max_lift_coefficient: Some(number("ParamToCa")?.unwrap_or(1.1)),
            ..NeutralPointRange::default()
        }),
        spar: Some(Spar {
            construction: Some(match number("ParamHolmart")? {
                Some(1.0) => SparConstruction::Pine,
                _ => SparConstruction::Carbon,
            }),
            max_lift_coefficient: Some(positive("ParamMaxCa")?.unwrap_or(1.0)),
            max_speed_m_per_s: Some(positive("ParamMaxV")?.unwrap_or(40.0)),
            ..Spar::default()
        }),
        wing_joiner: Some(WingJoiner {
            shape: Some(match number("ParamArtSteckverbindung")? {
                Some(1.0) => JoinerShape::Round,
                _ => JoinerShape::Rectangular,
            }),
            ..WingJoiner::default()
        }),
        spar_build: None,
        legacy,
        name,
        unknown: UnknownFields::new(),
    }))
}

/// `None` if wingspan, root chord or tip chord is missing.
fn import_wing(
    node: Node<'_, '_>,
    variant: &str,
    notes: &mut Vec<ImportNote>,
) -> Result<Option<(Wing, Option<LegacyValues>)>, ImportError> {
    let positive = |name| Ok(child_number(Some(node), name)?.filter(|&v| v > 0.0));
    let (Some(wingspan_mm), Some(root_chord_mm), Some(tip_chord_mm)) = (
        positive("Spannweite")?,
        positive("Wurzeltiefe")?,
        positive("TiefeRandbogen")?,
    ) else {
        return Ok(None);
    };
    let half_span_mm = wingspan_mm / 2.0;

    let geometry = child(node, "Details").and_then(|n| child(n, "Flaeche"));
    let tail = child(node, "Details").and_then(|n| child(n, "Hlw"));
    let tip_sweep_offset_mm = child_number(geometry, "Randbogen")?;
    let mut breaks = import_panel_breaks(geometry, variant, notes)?;
    let is_geometry_entered = !breaks.is_empty()
        || tip_sweep_offset_mm.is_some()
        || child_number(tail, "Spannweite")?.is_some();

    let simplified = positive("LageTrapezstoss")?
        .zip(positive("TiefeTrapezstoss")?)
        .map(|(position_mm, chord_mm)| PanelBreak {
            position_mm,
            chord_mm,
        });
    let mut legacy = None;
    if let Some(first) = breaks.first() {
        // Without an entry the old Liftoff takes the middle of a single straight panel
        // (varianten.pas, RealeLageTrapezstoss).
        let used = simplified.unwrap_or(PanelBreak {
            position_mm: half_span_mm / 2.0,
            chord_mm: (root_chord_mm + tip_chord_mm) / 2.0,
        });
        if (used.position_mm, used.chord_mm) != (first.position_mm, first.chord_mm) {
            legacy = Some(LegacyValues {
                simplified_panel_break: Some(used),
                ..LegacyValues::default()
            });
            notes.push(ImportNote::PanelBreakConflict {
                variant: variant.to_owned(),
                simplified: used,
            });
        }
    } else if let Some(PanelBreak {
        position_mm,
        chord_mm,
    }) = simplified
    {
        breaks.push(Section {
            position_mm,
            chord_mm,
            ..Section::default()
        });
        if is_geometry_entered {
            let variant = variant.to_owned();
            notes.push(ImportNote::PanelBreakWithoutSweep { variant });
        }
    }
    note_breaks_out_of_order(&breaks, half_span_mm, variant, notes);

    let root = Section {
        chord_mm: root_chord_mm,
        airfoil: non_empty(child(node, "ProfilInnen").and_then(|n| n.text())),
        thickness_percent: child_number(geometry, "ProfildickeWurzel")?.filter(|&v| v > 0.0),
        spar_width_mm: child_number(geometry, "HolmbreiteWurzel")?.filter(|&v| v > 0.0),
        ..Section::default()
    };
    let tip = Section {
        position_mm: half_span_mm,
        chord_mm: tip_chord_mm,
        sweep_offset_mm: is_geometry_entered.then_some(tip_sweep_offset_mm.unwrap_or(0.0)),
        airfoil: non_empty(child(node, "ProfilAussen").and_then(|n| n.text())),
        thickness_percent: child_number(geometry, "ProfildickeRandbogen")?.filter(|&v| v > 0.0),
        spar_width_mm: child_number(geometry, "HolmbreiteRandbogen")?.filter(|&v| v > 0.0),
        ..Section::default()
    };
    let sections = [vec![root], breaks, vec![tip]].concat();
    Ok(Some((
        Wing {
            sections,
            unknown: UnknownFields::new(),
        },
        legacy,
    )))
}

fn import_horizontal_tail(
    node: Node<'_, '_>,
    variant: &str,
    notes: &mut Vec<ImportNote>,
) -> Result<Option<HorizontalTail>, ImportError> {
    let tail = child(node, "Details").and_then(|n| child(n, "Hlw"));
    let positive = |name| Ok(child_number(tail, name)?.filter(|&v| v > 0.0));
    let Some(span_mm) = positive("Spannweite")? else {
        return Ok(None);
    };
    let (Some(root_chord_mm), Some(tip_chord_mm)) =
        (positive("Wurzeltiefe")?, positive("Aussentiefe")?)
    else {
        notes.push(ImportNote::IncompleteTailSkipped {
            variant: variant.to_owned(),
        });
        return Ok(None);
    };
    let half_span_mm = span_mm / 2.0;

    let root = Section {
        chord_mm: root_chord_mm,
        ..Section::default()
    };
    let tip = Section {
        position_mm: half_span_mm,
        chord_mm: tip_chord_mm,
        sweep_offset_mm: Some(child_number(tail, "Pfeilung")?.unwrap_or(0.0)),
        ..Section::default()
    };
    let breaks = import_panel_breaks(tail, variant, notes)?;
    note_breaks_out_of_order(&breaks, half_span_mm, variant, notes);
    Ok(Some(HorizontalTail {
        distance_from_wing_mm: child_number(tail, "AbstandFluegelHlw")?.unwrap_or(0.0),
        sections: [vec![root], breaks, vec![tip]].concat(),
        unknown: UnknownFields::new(),
    }))
}

fn import_panel_breaks(
    surface: Option<Node<'_, '_>>,
    variant: &str,
    notes: &mut Vec<ImportNote>,
) -> Result<Vec<Section>, ImportError> {
    let mut breaks: Vec<Section> = Vec::new();
    for node in children(surface.and_then(|n| child(n, "Knicke")), "Knick") {
        let number = |name| child_number(Some(node), name);
        let position_mm = number("Abstand")?.unwrap_or(0.0);
        let chord_mm = number("Fluegeltiefe")?.unwrap_or(0.0);
        if position_mm <= 0.0 || chord_mm <= 0.0 {
            let variant = variant.to_owned();
            notes.push(ImportNote::PanelBreakSkipped {
                variant,
                position_mm,
            });
            continue;
        }
        breaks.push(Section {
            position_mm,
            chord_mm,
            sweep_offset_mm: Some(number("Pfeilung")?.unwrap_or(0.0)),
            thickness_percent: number("Profildicke")?.filter(|&v| v > 0.0),
            ..Section::default()
        });
    }
    Ok(breaks)
}

fn note_breaks_out_of_order(
    breaks: &[Section],
    half_span_mm: f64,
    variant: &str,
    notes: &mut Vec<ImportNote>,
) {
    let next_positions = breaks
        .iter()
        .skip(1)
        .map(|b| b.position_mm)
        .chain([half_span_mm]);
    for (section, next_mm) in breaks.iter().zip(next_positions) {
        if section.position_mm >= next_mm {
            notes.push(ImportNote::PanelBreakOutOfOrder {
                variant: variant.to_owned(),
                position_mm: section.position_mm,
            });
        }
    }
}

/// Rounds to the four decimals of the old number type, so that 9.06 dm gives 906 mm.
fn decimeters_to_millimeters(value: f64) -> f64 {
    (value * 1_000_000.0).round() / 10_000.0
}
