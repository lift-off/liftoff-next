//! The text files of the first Liftoff versions, from before `.airfoil`: `.koo` with the
//! coordinates, `.plr` and `.pef` with polars.

use super::airfoil::{CoordinateOrder, outline, percent_to_fraction};
use super::xml::{self, ImportError, non_empty};
use crate::liftoff_file::{Airfoil, Polar, UnknownFields};

/// The lift coefficient grows by this from line to line of a `.plr` file.
const PLR_LIFT_STEP: f64 = 0.1;
/// Letters of names in the encoding of DOS (code page 850).
const DOS_LETTERS: [(u8, char); 10] = [
    (0x81, 'ü'),
    (0x82, 'é'),
    (0x84, 'ä'),
    (0x85, 'à'),
    (0x8a, 'è'),
    (0x8e, 'Ä'),
    (0x94, 'ö'),
    (0x99, 'Ö'),
    (0x9a, 'Ü'),
    (0xe1, 'ß'),
];

#[derive(Debug, Clone, PartialEq)]
pub struct KooAirfoil {
    /// From the first line.
    pub name: Option<String>,
    pub airfoil: Airfoil,
}

/// Imports a `.koo` file. Its first line is `name,number of points`, then follows one point per
/// line in percent of the chord.
pub fn import_koo(content: &[u8]) -> Result<KooAirfoil, ImportError> {
    let text = decode_dos(content);
    let mut lines = text.lines().map(str::trim);
    let header = lines.next().unwrap_or_default();
    let (name, count) = header.rsplit_once(',').unwrap_or((header, ""));
    let count = count.trim().parse().unwrap_or(usize::MAX);
    let points = lines.filter(|line| !line.is_empty()).take(count);
    let points = points.map(koo_point).collect::<Result<Vec<_>, _>>()?;
    let (points, order) = outline(&points)?;
    Ok(KooAirfoil {
        name: non_empty(Some(name.trim())),
        airfoil: Airfoil {
            outline_unclear: order == CoordinateOrder::Unclear,
            coordinates: points.iter().map(|p| p.map(percent_to_fraction)).collect(),
            ..Airfoil::default()
        },
    })
}

/// Writes the outline like the old Liftoff: upper side, then lower side, both from the leading edge.
/// With four decimals instead of two.
pub fn export_koo(name: &str, coordinates: &[[f64; 2]]) -> Vec<u8> {
    let nose = (0..coordinates.len())
        .min_by(|&a, &b| coordinates[a][0].total_cmp(&coordinates[b][0]))
        .unwrap_or(0);
    let upper = coordinates.iter().take(nose + 1).rev();
    let points: Vec<_> = upper.chain(coordinates.iter().skip(nose)).collect();
    let mut text = format!("{},{}\r\n", name.replace(',', " "), points.len());
    for [x, y] in points {
        text += &format!("{:.4},{:.4}\r\n", x * 100.0, y * 100.0);
    }
    encode_dos(&text)
}

/// Imports a `.plr` file. The first line has the lowest and the highest lift coefficient, the second
/// one the Reynolds numbers. Then follows one line of drag coefficients per lift coefficient.
pub fn import_plr(content: &[u8]) -> Result<Vec<Polar>, ImportError> {
    let text = xml::decode(content);
    let is_comment = |line: &&str| line.is_empty() || line.starts_with([';', '#']);
    let mut lines = text.lines().map(str::trim).filter(|line| !is_comment(line));
    let lift_range = numbers("lift coefficient", lines.next().unwrap_or_default())?;
    let reynolds = numbers("Reynolds number", lines.next().unwrap_or_default())?;
    let (&[lowest, _], false) = (lift_range.as_slice(), reynolds.is_empty()) else {
        return Err(ImportError::NoPolars);
    };
    let mut polars: Vec<Polar> = reynolds.into_iter().map(empty_polar).collect();
    for (i, line) in lines.enumerate() {
        let lift = round(lowest + i as f64 * PLR_LIFT_STEP);
        let drags = numbers("drag coefficient", line)?;
        for (polar, drag) in polars.iter_mut().zip(drags) {
            add_point(polar, lift, drag);
        }
    }
    with_points(polars)
}

/// The description and the polars of a `.pef` file, which looks like an INI file. Reads the first
/// calculation in it, like the old Liftoff.
pub fn import_pef(content: &[u8]) -> Result<(Option<String>, Vec<Polar>), ImportError> {
    let text = decode_dos(content);
    let sections = ini_sections(&text);
    let calculation = sections
        .iter()
        .find(|section| section.value("Origin").is_some_and(|v| !v.is_empty()))
        .ok_or(ImportError::NoPolars)?;
    let descriptions = (1..).map_while(|i| calculation.value(&format!("Description{i}")));
    let description = descriptions.collect::<Vec<_>>().join(" ");
    let polar_names = (1..).map(|i| format!("{}-Polar{i}", calculation.name));
    let polar_sections = polar_names.map_while(|name| {
        let is_wanted = |section: &&IniSection| section.name.eq_ignore_ascii_case(&name);
        sections.iter().find(is_wanted)
    });
    let polars = polar_sections.map(pef_polar).collect::<Result<_, _>>()?;
    Ok((non_empty(Some(&description)), with_points(polars)?))
}

fn pef_polar(section: &IniSection) -> Result<Polar, ImportError> {
    let field = "Re-Nr";
    let mut polar = empty_polar(number(field, section.value(field).unwrap_or("0"))?);
    for value in (1..).map_while(|i| section.value(&format!("Value{i:02}"))) {
        // Four numbers are angle of attack, lift, drag and moment.
        match numbers("Value", value)?.as_slice() {
            &[lift, drag] | &[_, lift, drag, _] => add_point(&mut polar, lift, drag),
            _ => {
                return Err(ImportError::InvalidNumber {
                    field: "Value".to_owned(),
                    text: value.to_owned(),
                });
            }
        }
    }
    Ok(polar)
}

struct IniSection<'a> {
    name: &'a str,
    values: Vec<(&'a str, &'a str)>,
}

impl<'a> IniSection<'a> {
    fn value(&self, key: &str) -> Option<&'a str> {
        let mut values = self.values.iter();
        let found = values.find(|(name, _)| name.eq_ignore_ascii_case(key));
        found.map(|(_, value)| *value)
    }
}

fn ini_sections(text: &str) -> Vec<IniSection<'_>> {
    let mut sections: Vec<IniSection> = Vec::new();
    for line in text.lines().map(str::trim) {
        let title = line.strip_prefix('[').and_then(|l| l.strip_suffix(']'));
        if let Some(name) = title {
            sections.push(IniSection {
                name,
                values: Vec::new(),
            });
        } else if let (Some(section), Some((key, value))) =
            (sections.last_mut(), line.split_once('='))
        {
            section.values.push((key.trim(), value.trim()));
        }
    }
    sections
}

fn empty_polar(reynolds: f64) -> Polar {
    Polar {
        reynolds,
        method: None,
        confidence: None,
        points: Vec::new(),
        unknown: UnknownFields::new(),
    }
}

/// The old files write 0 where they have no drag coefficient.
fn add_point(polar: &mut Polar, lift: f64, drag: f64) {
    if drag > 0.0 {
        polar.points.push([lift, drag]);
    }
}

fn with_points(mut polars: Vec<Polar>) -> Result<Vec<Polar>, ImportError> {
    polars.retain(|polar| polar.reynolds > 0.0 && !polar.points.is_empty());
    if polars.is_empty() {
        return Err(ImportError::NoPolars);
    }
    Ok(polars)
}

/// Separated by a comma or by spaces.
fn koo_point(line: &str) -> Result<[f64; 2], ImportError> {
    let is_comma_separator = line.matches(',').count() == 1 && !line.contains([' ', '\t']);
    let parts: Vec<&str> = if is_comma_separator {
        line.split(',').collect()
    } else {
        let parts = line.split_whitespace();
        parts.map(|part| part.trim_end_matches(',')).collect()
    };
    match parts.as_slice() {
        [x, y] => Ok([number("x", x)?, number("y", y)?]),
        _ => Err(ImportError::InvalidNumber {
            field: "point".to_owned(),
            text: line.to_owned(),
        }),
    }
}

fn numbers(field: &str, line: &str) -> Result<Vec<f64>, ImportError> {
    let parts = line.split_whitespace();
    parts.map(|part| number(field, part)).collect()
}

fn number(field: &str, text: &str) -> Result<f64, ImportError> {
    xml::number(field, Some(text))?.ok_or_else(|| ImportError::InvalidNumber {
        field: field.to_owned(),
        text: text.to_owned(),
    })
}

fn round(value: f64) -> f64 {
    (value * 1e4).round() / 1e4
}

fn decode_dos(content: &[u8]) -> String {
    let decode = |&byte: &u8| {
        let known = DOS_LETTERS.iter().find(|(code, _)| *code == byte);
        known.map_or(
            if byte.is_ascii() {
                char::from(byte)
            } else {
                char::REPLACEMENT_CHARACTER
            },
            |(_, letter)| *letter,
        )
    };
    match std::str::from_utf8(content) {
        Ok(text) => text.to_owned(),
        Err(_) => content.iter().map(decode).collect(),
    }
}

fn encode_dos(text: &str) -> Vec<u8> {
    let encode = |letter: char| {
        let known = DOS_LETTERS.iter().find(|(_, l)| *l == letter);
        let ascii = u8::try_from(letter).ok().filter(u8::is_ascii);
        known.map_or(ascii.unwrap_or(b'?'), |(code, _)| *code)
    };
    text.chars().map(encode).collect()
}
