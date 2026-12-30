use std::borrow::Cow;
use std::error::Error;
use std::fmt;

use roxmltree::{Document, Node};

use crate::UTF8_BOM;

#[derive(Debug, PartialEq)]
pub enum ImportError {
    Xml(roxmltree::Error),
    /// The root element is not the one of this file type.
    WrongFileType {
        expected: &'static str,
    },
    InvalidNumber {
        field: String,
        text: String,
    },
    /// No variant has a complete wing.
    NoUsableVariant,
    /// The airfoil has too few points for an upper and a lower side.
    NoOutline,
    /// The file has no polar with at least one point.
    NoPolars,
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Xml(e) => write!(f, "cannot read the file: {e}"),
            Self::WrongFileType { expected } => write!(f, "expected a file with \"{expected}\""),
            Self::InvalidNumber { field, text } => write!(f, "{field}: \"{text}\" is no number"),
            Self::NoUsableVariant => write!(f, "no variant has a complete wing"),
            Self::NoOutline => write!(f, "the airfoil has no upper and lower side"),
            Self::NoPolars => write!(f, "the file has no polars"),
        }
    }
}

impl Error for ImportError {}

/// Files that are not valid UTF-8 are read as Windows-1252, the encoding of old German Windows
/// programs.
pub(crate) fn decode(content: &[u8]) -> Cow<'_, str> {
    let content = content.strip_prefix(UTF8_BOM).unwrap_or(content);
    match std::str::from_utf8(content) {
        Ok(text) => Cow::Borrowed(text),
        Err(_) => Cow::Owned(content.iter().map(|&byte| windows_1252(byte)).collect()),
    }
}

fn windows_1252(byte: u8) -> char {
    const FROM_0X80: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}',
        'ž', 'Ÿ',
    ];
    match byte {
        0x80..=0x9f => FROM_0X80[usize::from(byte - 0x80)],
        _ => char::from(byte),
    }
}

pub(super) fn root<'a, 'input>(
    document: &'a Document<'input>,
    expected: &'static str,
) -> Result<Node<'a, 'input>, ImportError> {
    let root = document.root_element();
    if root.has_tag_name(expected) {
        Ok(root)
    } else {
        Err(ImportError::WrongFileType { expected })
    }
}

pub(super) fn child<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    node.children().find(|n| n.has_tag_name(name))
}

pub(super) fn children<'a, 'input>(
    node: Option<Node<'a, 'input>>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    node.into_iter()
        .flat_map(|n| n.children())
        .filter(move |n| n.has_tag_name(name))
}

pub(super) fn non_empty(text: Option<&str>) -> Option<String> {
    text.filter(|t| !t.trim().is_empty()).map(str::to_owned)
}

/// The old Liftoff writes 0 for "not entered", so 0 and an empty text are both `None`.
pub(super) fn child_number(
    node: Option<Node<'_, '_>>,
    name: &str,
) -> Result<Option<f64>, ImportError> {
    let text = node.and_then(|n| child(n, name)).and_then(|n| n.text());
    Ok(number(name, text)?.filter(|&v| v != 0.0))
}

pub(super) fn attribute_number(node: Node<'_, '_>, name: &str) -> Result<f64, ImportError> {
    let text = node.attribute(name);
    number(name, text)?.ok_or_else(|| ImportError::InvalidNumber {
        field: name.to_owned(),
        text: text.unwrap_or_default().to_owned(),
    })
}

pub(crate) fn number(field: &str, text: Option<&str>) -> Result<Option<f64>, ImportError> {
    let text = text.unwrap_or_default().trim();
    if text.is_empty() {
        return Ok(None);
    }
    match text.replace(',', ".").parse::<f64>() {
        Ok(value) if value.is_finite() => Ok(Some(value)),
        _ => Err(ImportError::InvalidNumber {
            field: field.to_owned(),
            text: text.to_owned(),
        }),
    }
}
