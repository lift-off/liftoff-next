use std::error::Error;
use std::fmt;

use super::{Airfoil, AirfoilFile, ModelFile, Section, Variant};

const MIN_COORDINATES: usize = 10;
/// Catches the angle of one half, which some people measure instead.
const V_TAIL_OPENING_ANGLES: std::ops::RangeInclusive<f64> = 60.0..=180.0;

/// A value that breaks a rule of the file format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    /// Place in the file, such as `variants[0].wing.sections[1].chordMm`.
    pub path: String,
    pub rule: &'static str,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.path, self.rule)
    }
}

impl Error for ValidationError {}

type Validation = Result<(), ValidationError>;

pub(super) fn validate_model(file: &ModelFile) -> Validation {
    ensure(is_uuid(&file.id), "id", "must be a UUID")?;
    ensure(!file.name.is_empty(), "name", "must not be empty")?;
    ensure(!file.variants.is_empty(), "variants", "must not be empty")?;
    for (i, variant) in file.variants.iter().enumerate() {
        validate_variant(variant, &format!("variants[{i}]"))?;
        let is_repeated = file.variants[..i].iter().any(|v| v.id == variant.id);
        ensure(!is_repeated, &format!("variants[{i}].id"), "must be unique")?;
    }
    for (name, airfoil) in &file.airfoils {
        validate_airfoil(airfoil, &format!("airfoils[\"{name}\"]."))?;
    }
    Ok(())
}

pub(super) fn validate_airfoil_file(file: &AirfoilFile) -> Validation {
    ensure(!file.name.is_empty(), "name", "must not be empty")?;
    validate_airfoil(&file.airfoil, "")
}

fn validate_variant(variant: &Variant, path: &str) -> Validation {
    ensure(
        is_uuid(&variant.id),
        &format!("{path}.id"),
        "must be a UUID",
    )?;
    validate_sections(&variant.wing.sections, &format!("{path}.wing.sections"))?;
    if let Some(tail) = &variant.horizontal_tail {
        let path = format!("{path}.horizontalTail");
        finite(
            tail.distance_from_wing_mm,
            &format!("{path}.distanceFromWingMm"),
        )?;
        validate_sections(&tail.sections, &format!("{path}.sections"))?;
    }
    if let Some(angle) = variant.v_tail_opening_angle_degrees {
        ensure(
            V_TAIL_OPENING_ANGLES.contains(&angle),
            &format!("{path}.horizontalTail.vTail.openingAngleDegrees"),
            "must be from 60 to 180",
        )?;
    }

    let design = &variant.design;
    let path_of = |field: &str| format!("{path}.design.{field}");
    optional_positive(
        design.wing_loading_g_per_dm2,
        &path_of("wingLoadingGPerDm2"),
    )?;
    optional_positive(design.mass_without_wing_g, &path_of("massWithoutWingG"))?;
    optional_finite(
        design.static_margin_percent,
        &path_of("staticMarginPercent"),
    )?;
    optional_positive(design.lift_coefficient, &path_of("liftCoefficient"))?;
    optional_positive(design.tail_arm_mm, &path_of("tailArmMm"))?;
    optional_finite(design.center_of_gravity_mm, &path_of("centerOfGravityMm"))?;
    optional_finite(design.decalage_degrees, &path_of("decalageDegrees"))?;

    if let Some(range) = &variant.neutral_point {
        let path_of = |field: &str| format!("{path}.neutralPoint.{field}");
        optional_finite(range.min_lift_coefficient, &path_of("minLiftCoefficient"))?;
        optional_finite(range.max_lift_coefficient, &path_of("maxLiftCoefficient"))?;
    }
    if let Some(spar) = &variant.spar {
        let path_of = |field: &str| format!("{path}.spar.{field}");
        optional_positive(spar.max_lift_coefficient, &path_of("maxLiftCoefficient"))?;
        optional_positive(spar.max_speed_m_per_s, &path_of("maxSpeedMPerS"))?;
    }
    if let Some(build) = &variant.spar_build {
        let path_of = |field: &str| format!("{path}.sparBuild.{field}");
        let lengths = [
            ("leftUpperLaidMm", &build.left_upper_laid_mm),
            ("leftLowerLaidMm", &build.left_lower_laid_mm),
            ("rightUpperLaidMm", &build.right_upper_laid_mm),
            ("rightLowerLaidMm", &build.right_lower_laid_mm),
        ];
        for (field, laid) in lengths {
            for length in laid {
                optional_positive(Some(*length), &path_of(field))?;
            }
        }
        for cut in &build.confirmed_cuts {
            optional_positive(Some(cut.length_mm), &path_of("confirmedCuts"))?;
        }
    }
    if let Some(panel_break) = variant
        .legacy
        .as_ref()
        .and_then(|l| l.simplified_panel_break)
    {
        let path_of = |field: &str| format!("{path}.legacy.simplifiedPanelBreak.{field}");
        finite(panel_break.position_mm, &path_of("positionMm"))?;
        finite(panel_break.chord_mm, &path_of("chordMm"))?;
    }
    Ok(())
}

fn validate_sections(sections: &[Section], path: &str) -> Validation {
    ensure(
        sections.len() >= 2,
        path,
        "must have at least a root and a tip",
    )?;
    ensure(
        sections[0].position_mm == 0.0,
        &format!("{path}[0].positionMm"),
        "must be 0",
    )?;
    for (i, section) in sections.iter().enumerate() {
        let path_of = |field: &str| format!("{path}[{i}].{field}");
        finite(section.position_mm, &path_of("positionMm"))?;
        ensure(
            section.position_mm >= 0.0,
            &path_of("positionMm"),
            "must not be negative",
        )?;
        optional_positive(Some(section.chord_mm), &path_of("chordMm"))?;
        optional_finite(section.sweep_offset_mm, &path_of("sweepOffsetMm"))?;
        optional_positive(section.thickness_percent, &path_of("thicknessPercent"))?;
        optional_positive(section.spar_width_mm, &path_of("sparWidthMm"))?;
    }
    Ok(())
}

fn validate_airfoil(airfoil: &Airfoil, prefix: &str) -> Validation {
    let coordinates = &airfoil.coordinates;
    let path = format!("{prefix}coordinates");
    ensure(
        coordinates.len() >= MIN_COORDINATES,
        &path,
        "must have at least 10 points",
    )?;
    ensure(all_finite(coordinates), &path, "must be finite numbers")?;
    for (i, polar) in airfoil.polars.iter().enumerate() {
        let path = format!("{prefix}polars[{i}]");
        optional_positive(Some(polar.reynolds), &format!("{path}.reynolds"))?;
        ensure(
            all_finite(&polar.points),
            &format!("{path}.points"),
            "must be finite numbers",
        )?;
    }
    Ok(())
}

fn ensure(is_valid: bool, path: &str, rule: &'static str) -> Validation {
    if is_valid {
        Ok(())
    } else {
        Err(ValidationError {
            path: path.to_owned(),
            rule,
        })
    }
}

fn finite(value: f64, path: &str) -> Validation {
    ensure(value.is_finite(), path, "must be a finite number")
}

fn optional_finite(value: Option<f64>, path: &str) -> Validation {
    value.map_or(Ok(()), |v| finite(v, path))
}

fn optional_positive(value: Option<f64>, path: &str) -> Validation {
    let is_valid = value.is_none_or(|v| v.is_finite() && v > 0.0);
    ensure(is_valid, path, "must be greater than 0")
}

fn all_finite(points: &[[f64; 2]]) -> bool {
    points.iter().flatten().all(|v| v.is_finite())
}

fn is_uuid(text: &str) -> bool {
    text.len() == 36
        && text.char_indices().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        })
}
