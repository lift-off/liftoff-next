//! Reads and writes `.liftoff` files.
//!
//! [`ModelFile`] is the document an app keeps while a model is open. It holds what the core does
//! not know, such as ids, descriptions and unknown fields. `to_domain` gives the input for the
//! core, `update` takes over a changed one.

mod airfoil;
mod domain;
mod error;
mod json;
mod model;
mod v_tail;
mod validation;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use self::v_tail::{flatten_v_tail, nest_v_tail};
use self::validation::{validate_airfoil_file, validate_model};
use crate::UTF8_BOM;

pub use airfoil::{Airfoil, AirfoilFile, AirfoilFormat, Polar};
pub use error::{ReadError, WriteError};
pub use model::{
    CalculationMode, Design, HorizontalTail, JoinerShape, LegacyValues, ModelFile, ModelFormat,
    NeutralPointRange, PanelBreak, RovingCut, Section, Spar, SparBuild, SparConstruction, Variant,
    Wing, WingJoiner,
};
pub use validation::ValidationError;

/// Fields this version does not know. They are written back unchanged.
pub type UnknownFields = serde_json::Map<String, serde_json::Value>;

/// The version of files that every Liftoff since 0.9 can read.
pub const FORMAT_VERSION: u32 = 1;
/// Only for models with a V-tail.
const V_TAIL_FORMAT_VERSION: u32 = 2;
/// The newest format version this library can write.
pub const NEWEST_FORMAT_VERSION: u32 = V_TAIL_FORMAT_VERSION;

/// The content of a `.liftoff` file.
#[derive(Debug, Clone, PartialEq)]
pub enum LiftoffFile {
    Model(Box<ModelFile>),
    Airfoil(AirfoilFile),
}

impl LiftoffFile {
    /// True if a newer Liftoff wrote the file. Saving it could lose data.
    pub fn is_read_only(&self) -> bool {
        let version = match self {
            Self::Model(file) => file.format_version,
            Self::Airfoil(file) => file.format_version,
        };
        version > NEWEST_FORMAT_VERSION
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Header {
    format: String,
    format_version: u32,
}

/// Reads and validates the content of a `.liftoff` file.
///
/// An airfoil that a section names but the file does not contain is not an error.
pub fn read(content: &[u8]) -> Result<LiftoffFile, ReadError> {
    let content = content.strip_prefix(UTF8_BOM).unwrap_or(content);
    let header: Header = serde_json::from_slice(content).map_err(ReadError::Json)?;
    let result = match header.format.as_str() {
        "liftoff-model" => parse_model(content, header.format_version).and_then(|file| {
            validate_model(&file).map_err(ReadError::Invalid)?;
            Ok(LiftoffFile::Model(Box::new(file)))
        }),
        "liftoff-airfoil" => parse::<AirfoilFile>(content).and_then(|file| {
            validate_airfoil_file(&file).map_err(ReadError::Invalid)?;
            Ok(LiftoffFile::Airfoil(file))
        }),
        _ => return Err(ReadError::UnknownFormat(header.format)),
    };
    if result.is_err() && header.format_version > NEWEST_FORMAT_VERSION {
        return Err(ReadError::NewerVersion(header.format_version));
    }
    result
}

/// Fails if the file is read-only or breaks a rule of the format.
pub fn write_model(file: &ModelFile) -> Result<String, WriteError> {
    ensure_writable(file.format_version)?;
    validate_model(file).map_err(WriteError::Invalid)?;
    let has_v_tail = |variant: &Variant| variant.v_tail_opening_angle_degrees.is_some();
    let version = match file.variants.iter().any(has_v_tail) {
        true => V_TAIL_FORMAT_VERSION,
        false => FORMAT_VERSION,
    };
    let mut value = to_json(file);
    value["formatVersion"] = version.into();
    variants_of(&mut value).for_each(nest_v_tail);
    Ok(json::format_json(&value))
}

/// Fails if the file is read-only or breaks a rule of the format.
pub fn write_airfoil(file: &AirfoilFile) -> Result<String, WriteError> {
    ensure_writable(file.format_version)?;
    validate_airfoil_file(file).map_err(WriteError::Invalid)?;
    Ok(json::format_json(&to_json(file)))
}

fn parse_model(content: &[u8], version: u32) -> Result<ModelFile, ReadError> {
    if version < V_TAIL_FORMAT_VERSION {
        return parse(content);
    }
    let mut value: Value = parse(content)?;
    variants_of(&mut value).for_each(flatten_v_tail);
    serde_json::from_value(value).map_err(ReadError::Json)
}

fn variants_of(model: &mut Value) -> impl Iterator<Item = &mut Value> {
    let variants = model.get_mut("variants").and_then(Value::as_array_mut);
    variants.into_iter().flatten()
}

fn parse<T: DeserializeOwned>(content: &[u8]) -> Result<T, ReadError> {
    serde_json::from_slice(content).map_err(ReadError::Json)
}

fn ensure_writable(version: u32) -> Result<(), WriteError> {
    if version > NEWEST_FORMAT_VERSION {
        return Err(WriteError::NewerVersion(version));
    }
    Ok(())
}

fn to_json(file: &impl Serialize) -> Value {
    serde_json::to_value(file).expect("file types always map to JSON")
}
