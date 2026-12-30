//! The files of the STEP-FOUR Wing Designer, a program for hot wire cutters. One `.s4w` file has one
//! wing or one horizontal tail.
//!
//! There is no description of the format. This follows the old Liftoff, but not two of its errors: it
//! counted an inch as 6.452 mm, and it ignored the value of a trailing edge sweep in millimeters.

use crate::ini::{IniSection, ini_sections};
use crate::legacy::{ImportError, decode, number};
use crate::liftoff_file::Section;

const FORMAT_VERSION: &str = "1.3";
const ROOT: &str = "WURZELPROFIL";
const MM_PER_INCH: f64 = 25.4;

/// Reads the sections from the root to the tip. All have a sweep offset. Values that the file does not
/// have are missing, and `airfoil` is the name of an airfoil file without its folder and extension.
pub fn import_wing_designer(content: &[u8]) -> Result<Vec<Section>, ImportError> {
    let text = decode(content);
    let ini = ini_sections(&text);
    let find = |name: &str| ini.iter().find(|s| s.name.eq_ignore_ascii_case(name));
    let expected = |expected| move || ImportError::WrongFileType { expected };

    let root = find(ROOT).ok_or_else(expected(ROOT))?;
    let mut sections = vec![Section {
        chord_mm: positive_length(root, "TI")?,
        sweep_offset_mm: Some(0.0),
        thickness_percent: thickness(root)?,
        airfoil: airfoil_name(root),
        ..Section::default()
    }];
    for segment in (1..).map_while(|i| find(&format!("SEGMENT{i}"))) {
        let inner = &sections[sections.len() - 1];
        let width_mm = positive_length(segment, "SL")?;
        let chord_mm = positive_length(segment, "TI")?;
        let inner_offset_mm = inner.sweep_offset_mm.unwrap_or_default();
        let to_trailing_edge_mm = inner.chord_mm - chord_mm;
        let sweep_mm = match (
            sweep(segment, "PN", width_mm)?,
            sweep(segment, "PE", width_mm)?,
        ) {
            (Some(leading_edge), _) => leading_edge,
            (None, trailing_edge) => to_trailing_edge_mm + trailing_edge.unwrap_or(0.0),
        };
        sections.push(Section {
            position_mm: tidy(inner.position_mm + width_mm),
            chord_mm,
            sweep_offset_mm: Some(tidy(inner_offset_mm + sweep_mm)),
            thickness_percent: thickness(segment)?,
            airfoil: airfoil_name(segment),
            ..Section::default()
        });
    }
    if sections.len() < 2 {
        return Err(expected("SEGMENT1")());
    }
    Ok(sections)
}

/// Writes the sections of one side, from the root to the tip. All need a sweep offset.
///
/// The file names the airfoils like the old Liftoff, but without a folder. Wing Designer needs their
/// coordinates as files of their own.
pub fn export_wing_designer(name: &str, sections: &[Section]) -> Vec<u8> {
    let mut text = format!("[GENERAL]\r\nFV={FORMAT_VERSION}\r\nBZ={name}\r\n");
    let mut inner: Option<&Section> = None;
    for (i, section) in sections.iter().enumerate() {
        let title = match i {
            0 => ROOT.to_owned(),
            _ => format!("SEGMENT{i}"),
        };
        text += &format!("[{title}]\r\n");
        if let Some(airfoil) = &section.airfoil {
            text += &format!("NA={airfoil}.airfoil\r\n");
        }
        if let Some(inner) = inner {
            let width_mm = tidy(section.position_mm - inner.position_mm);
            text += &format!("SL={width_mm} mm\r\n");
        }
        text += &format!("TI={} mm\r\n", tidy(section.chord_mm));
        if let Some(thickness_percent) = section.thickness_percent {
            text += &format!("DI={} %\r\n", tidy(thickness_percent));
        }
        if let Some(inner) = inner {
            let offset_mm = |section: &Section| section.sweep_offset_mm.unwrap_or_default();
            let sweep_mm = tidy(offset_mm(section) - offset_mm(inner));
            text += &format!("PN={sweep_mm} mm\r\n");
        }
        inner = Some(section);
    }
    // Windows-1252 has the same codes as Unicode here.
    let encode = |letter: char| u8::try_from(letter).unwrap_or(b'?');
    text.chars().map(encode).collect()
}

enum Quantity {
    Millimeters(f64),
    Percent(f64),
    Degrees(f64),
}

/// `None` if the file has no such value.
fn quantity(section: &IniSection, key: &str) -> Result<Option<Quantity>, ImportError> {
    let Some(text) = section.value(key).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    let mut parts = text.split_whitespace();
    let value = number(key, parts.next())?;
    let unit = parts.next().unwrap_or_default().to_lowercase();
    match (value, unit.as_str()) {
        (Some(value), "mm") => Ok(Some(Quantity::Millimeters(value))),
        (Some(value), "inch") => Ok(Some(Quantity::Millimeters(value * MM_PER_INCH))),
        (Some(value), "%") => Ok(Some(Quantity::Percent(value))),
        (Some(value), "°") => Ok(Some(Quantity::Degrees(value))),
        _ => Err(invalid(section, key)),
    }
}

fn positive_length(section: &IniSection, key: &str) -> Result<f64, ImportError> {
    match quantity(section, key)? {
        Some(Quantity::Millimeters(length)) if length > 0.0 => Ok(tidy(length)),
        _ => Err(invalid(section, key)),
    }
}

/// The old Liftoff writes 0 for "not entered".
fn thickness(section: &IniSection) -> Result<Option<f64>, ImportError> {
    match quantity(section, "DI")? {
        Some(Quantity::Percent(percent)) if percent >= 0.0 => {
            Ok(Some(percent).filter(|&p| p > 0.0))
        }
        None => Ok(None),
        _ => Err(invalid(section, "DI")),
    }
}

/// How far an edge moves back over the segment.
fn sweep(section: &IniSection, key: &str, width_mm: f64) -> Result<Option<f64>, ImportError> {
    match quantity(section, key)? {
        Some(Quantity::Millimeters(length)) => Ok(Some(length)),
        Some(Quantity::Degrees(angle)) if angle.abs() < 90.0 => {
            Ok(Some(width_mm * angle.to_radians().tan()))
        }
        None => Ok(None),
        _ => Err(invalid(section, key)),
    }
}

fn airfoil_name(section: &IniSection) -> Option<String> {
    let file_name = section.value("NA")?.rsplit(['\\', '/']).next()?;
    let name = file_name
        .rsplit_once('.')
        .map_or(file_name, |(name, _)| name);
    Some(name.trim().to_owned()).filter(|name| !name.is_empty())
}

fn invalid(section: &IniSection, key: &str) -> ImportError {
    ImportError::InvalidNumber {
        field: format!("{} {key}", section.name),
        text: section.value(key).unwrap_or_default().to_owned(),
    }
}

fn tidy(value: f64) -> f64 {
    // Adding 0 turns -0 into 0.
    (value * 1e3).round() / 1e3 + 0.0
}
