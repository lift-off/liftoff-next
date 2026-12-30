use std::error::Error;
use std::fmt;

use super::ValidationError;

#[derive(Debug)]
pub enum ReadError {
    /// Not JSON, or a field is missing or has the wrong type.
    Json(serde_json::Error),
    /// JSON, but not a Liftoff file.
    UnknownFormat(String),
    /// Written by a newer Liftoff, in a way this version cannot read.
    NewerVersion(u32),
    Invalid(ValidationError),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(e) => write!(f, "cannot read the file: {e}"),
            Self::UnknownFormat(format) => write!(f, "unknown format \"{format}\""),
            Self::NewerVersion(version) => write!(f, "format version {version} is too new"),
            Self::Invalid(e) => e.fmt(f),
        }
    }
}

impl Error for ReadError {}

#[derive(Debug, PartialEq)]
pub enum WriteError {
    /// The file comes from a newer Liftoff and is read-only.
    NewerVersion(u32),
    Invalid(ValidationError),
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NewerVersion(version) => {
                write!(
                    f,
                    "format version {version} is newer, the file is read-only"
                )
            }
            Self::Invalid(e) => e.fmt(f),
        }
    }
}

impl Error for WriteError {}
