//! In a file, a V-tail lies in `horizontalTail.vTail`, and the file has format version 2. Liftoff up
//! to 0.12 knows no V-tail. Because fields it needs are missing in `horizontalTail`, it refuses the
//! file instead of calculating a horizontal tail.

use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::Variant;

const TAIL: &str = "horizontalTail";
const V_TAIL: &str = "vTail";
const ANGLE_IN_FILE: &str = "openingAngleDegrees";
const ANGLE: &str = "vTailOpeningAngleDegrees";
/// A tail without both is one that Liftoff suggests.
const SHAPE: [&str; 2] = ["distanceFromWingMm", "sections"];

impl Variant {
    /// As the schema describes it. The serialization of this type is for the apps.
    pub fn to_file_value(&self) -> Value {
        let mut value = serde_json::to_value(self).expect("file types always map to JSON");
        nest_v_tail(&mut value);
        value
    }

    /// Also reads variants without the fields that a file needs for a V-tail.
    pub fn from_file_value(mut value: Value) -> serde_json::Result<Self> {
        flatten_v_tail(&mut value);
        Self::deserialize(value)
    }
}

pub(super) fn nest_v_tail(variant: &mut Value) {
    let Some(variant) = variant.as_object_mut() else {
        return;
    };
    let Some(angle) = variant.shift_remove(ANGLE) else {
        return;
    };
    let mut tail = Map::from_iter([(ANGLE_IN_FILE.to_owned(), angle)]);
    if let Some(Value::Object(shape)) = variant.shift_remove(TAIL) {
        tail.extend(shape);
    }
    variant.insert(TAIL.to_owned(), json!({ V_TAIL: tail }));
}

/// Leaves alone what it does not understand, so that reading reports the problem.
pub(super) fn flatten_v_tail(variant: &mut Value) {
    let Some(variant) = variant.as_object_mut() else {
        return;
    };
    let Some(tail) = variant.get_mut(TAIL).and_then(Value::as_object_mut) else {
        return;
    };
    let Some(v_tail) = tail.get_mut(V_TAIL).and_then(Value::as_object_mut) else {
        return;
    };
    let Some(angle) = v_tail.shift_remove(ANGLE_IN_FILE) else {
        return;
    };
    let shape = std::mem::take(v_tail);
    if SHAPE.iter().any(|field| shape.contains_key(*field)) {
        variant.insert(TAIL.to_owned(), Value::Object(shape));
    } else {
        variant.shift_remove(TAIL);
    }
    variant.insert(ANGLE.to_owned(), angle);
}
