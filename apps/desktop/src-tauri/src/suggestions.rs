//! A missing input means that Liftoff suggests a value. The UI shows suggestions inside the variant
//! and marks them, so that they follow the other inputs and never reach a file.

use liftoff_adapters::liftoff_file::{HorizontalTail, Section, UnknownFields, Variant};
use liftoff_core::airfoil_characteristics::AirfoilCharacteristicsByName;
use liftoff_core::model::{CalculationMode, HorizontalTail as DomainTail};
use liftoff_core::suggestion::suggest;
use serde::Serialize;

const WING_LOADING_MARK: &str = "isWingLoadingSuggested";
const STATIC_MARGIN_MARK: &str = "isStaticMarginSuggested";
const TAIL_MARK: &str = "isSuggested";

/// Without the marks, the UI adds them.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wing_loading_g_per_dm2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_margin_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horizontal_tail: Option<HorizontalTail>,
}

/// Leaves only what the user decided.
pub fn remove_suggestions(variant: &mut Variant) {
    let design = &mut variant.design;
    if design.unknown.shift_remove(WING_LOADING_MARK).is_some() {
        design.wing_loading_g_per_dm2 = None;
    }
    if design.unknown.shift_remove(STATIC_MARGIN_MARK).is_some() {
        design.static_margin_percent = None;
    }
    let is_suggested = |tail: &mut HorizontalTail| tail.unknown.contains_key(TAIL_MARK);
    variant.horizontal_tail.take_if(is_suggested);
}

/// Fills in the missing inputs and replaces older suggestions. Returns what it filled in.
pub fn renew_suggestions(
    variant: &mut Variant,
    airfoils: &AirfoilCharacteristicsByName,
    mode: CalculationMode,
) -> Suggestions {
    remove_suggestions(variant);
    let found = suggest(&variant.to_domain(), airfoils, mode);
    let suggestions = Suggestions {
        wing_loading_g_per_dm2: found.wing_loading_g_per_dm2.map(|v| v.0),
        static_margin_percent: found.static_margin_percent.map(|v| v.0),
        horizontal_tail: found.horizontal_tail.as_ref().map(tail_of_file),
    };
    let design = &mut variant.design;
    let (loading, margin) = (
        suggestions.wing_loading_g_per_dm2,
        suggestions.static_margin_percent,
    );
    design.wing_loading_g_per_dm2 = design.wing_loading_g_per_dm2.or(loading);
    design.static_margin_percent = design.static_margin_percent.or(margin);
    if variant.horizontal_tail.is_none() {
        variant.horizontal_tail = suggestions.horizontal_tail.clone();
    }
    suggestions
}

fn tail_of_file(tail: &DomainTail) -> HorizontalTail {
    let sections = tail.sections.iter().map(|s| Section {
        position_mm: s.position_mm.0,
        chord_mm: s.chord_mm.0,
        sweep_offset_mm: s.sweep_offset_mm.map(|v| v.0),
        ..Section::default()
    });
    HorizontalTail {
        distance_from_wing_mm: tail.distance_from_wing_mm.0,
        sections: sections.collect(),
        unknown: UnknownFields::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::tests::test_documents;
    use crate::samples;

    /// As the UI does it.
    fn mark(variant: &mut Variant, suggestions: &Suggestions) {
        let unknown = &mut variant.design.unknown;
        if suggestions.wing_loading_g_per_dm2.is_some() {
            unknown.insert(WING_LOADING_MARK.to_owned(), true.into());
        }
        if suggestions.static_margin_percent.is_some() {
            unknown.insert(STATIC_MARGIN_MARK.to_owned(), true.into());
        }
        if suggestions.horizontal_tail.is_some() {
            let tail = variant.horizontal_tail.as_mut().unwrap();
            tail.unknown.insert(TAIL_MARK.to_owned(), true.into());
        }
    }

    #[test]
    fn suggestions_follow_the_inputs_and_never_reach_a_file() {
        let mut documents = test_documents();
        let model = documents.open_unsaved(samples::new_model("New".to_owned()));
        let entered = &model.variants[0];
        let airfoils = documents.characteristics(model.id, entered).unwrap();
        let mut variant = entered.clone();
        let renew = |variant: &mut Variant| {
            let suggestions = renew_suggestions(variant, airfoils, CalculationMode::Modern);
            mark(variant, &suggestions);
            suggestions
        };
        let light = renew(&mut variant);
        assert_eq!(light, renew(&mut variant));

        variant.design.mass_without_wing_g = Some(2000.0);
        let heavy = renew(&mut variant);
        assert!(heavy.wing_loading_g_per_dm2 > light.wing_loading_g_per_dm2);
        assert_eq!(heavy.static_margin_percent, light.static_margin_percent);

        variant.design.mass_without_wing_g = entered.design.mass_without_wing_g;
        remove_suggestions(&mut variant);
        assert_eq!(&variant, entered);
    }

    #[test]
    fn entered_values_stay() {
        let mut documents = test_documents();
        let model = documents.open_unsaved(samples::files().swap_remove(0));
        let entered = &model.variants[0];
        let airfoils = documents.characteristics(model.id, entered).unwrap();
        let mut variant = entered.clone();
        let suggestions = renew_suggestions(&mut variant, airfoils, CalculationMode::Modern);
        assert_eq!(suggestions, Suggestions::default());
        assert_eq!(&variant, entered);
    }
}
