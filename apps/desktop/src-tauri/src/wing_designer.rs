//! Takes the shape of a wing or a tail from a file of the STEP-FOUR Wing Designer.

use liftoff_adapters::liftoff_file::{HorizontalTail, Section, UnknownFields, Variant};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Surface {
    Wing,
    HorizontalTail,
}

pub fn sections(variant: &Variant, surface: Surface) -> Option<&[Section]> {
    match surface {
        Surface::Wing => Some(&variant.wing.sections),
        Surface::HorizontalTail => variant.horizontal_tail.as_ref().map(|t| &*t.sections),
    }
}

/// Replaces the shape. What the file does not have stays: the spar, the distance of the tail, and at
/// the root and the tip the thickness and the airfoil.
///
/// Returns the names of the airfoils that it did not take over, because `is_known` is false.
pub fn replace(
    variant: &mut Variant,
    surface: Surface,
    mut sections: Vec<Section>,
    is_known: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut unknown_airfoils = Vec::new();
    match surface {
        Surface::Wing => {
            for section in &mut sections {
                let unknown = section.airfoil.take_if(|name| !is_known(name));
                unknown_airfoils.extend(unknown.filter(|name| !unknown_airfoils.contains(name)));
            }
            let before = &variant.wing.sections;
            if let ([root, .., tip], [old_root, .., old_tip]) = (&mut sections[..], &before[..]) {
                // The old Liftoff also uses the airfoil of the root for the whole wing.
                let tip_airfoil = root.airfoil.as_ref().or(old_tip.airfoil.as_ref());
                tip.airfoil = tip.airfoil.take().or(tip_airfoil.cloned());
                for (new, old) in [(root, old_root), (tip, old_tip)] {
                    new.airfoil = new.airfoil.take().or_else(|| old.airfoil.clone());
                    new.thickness_percent = new.thickness_percent.or(old.thickness_percent);
                    new.spar_width_mm = old.spar_width_mm;
                }
            }
            variant.wing.sections = sections;
            if let Some(legacy) = &mut variant.legacy {
                legacy.simplified_panel_break = None;
            }
        }
        Surface::HorizontalTail => {
            for section in &mut sections {
                section.airfoil = None;
                section.thickness_percent = None;
            }
            let before = variant.horizontal_tail.as_ref();
            // Without the unknown fields, because one of them marks a suggested tail.
            variant.horizontal_tail = Some(HorizontalTail {
                distance_from_wing_mm: before.map_or(0.0, |tail| tail.distance_from_wing_mm),
                sections,
                unknown: UnknownFields::new(),
            });
        }
    }
    unknown_airfoils
}

#[cfg(test)]
mod tests {
    use liftoff_use_cases::samples;

    use super::*;

    fn section(position_mm: f64, airfoil: Option<&str>) -> Section {
        Section {
            position_mm,
            chord_mm: 200.0,
            sweep_offset_mm: Some(0.0),
            airfoil: airfoil.map(str::to_owned),
            ..Section::default()
        }
    }

    #[test]
    fn a_wing_keeps_what_the_file_does_not_have() {
        let mut variant = samples::new_variant("Test".to_owned(), None);
        variant.wing.sections[0].spar_width_mm = Some(15.0);
        let before = variant.clone();
        let new = vec![
            section(0.0, Some("Unknown")),
            section(400.0, None),
            section(900.0, Some("Known")),
        ];
        let unknown = replace(&mut variant, Surface::Wing, new, |name| name == "Known");
        assert_eq!(unknown, ["Unknown"]);

        let [root, inner, tip] = &variant.wing.sections[..] else {
            panic!("three sections expected");
        };
        assert_eq!(root.airfoil, before.wing.sections[0].airfoil);
        assert_eq!(root.spar_width_mm, Some(15.0));
        assert_eq!(root.thickness_percent, Some(10.0));
        assert_eq!((inner.position_mm, &inner.airfoil), (400.0, &None));
        assert_eq!(tip.airfoil.as_deref(), Some("Known"));
        assert_eq!(variant.horizontal_tail, before.horizontal_tail);
    }

    #[test]
    fn an_imported_tail_is_no_suggestion_and_keeps_its_distance() {
        let mut variant = samples::new_variant("Test".to_owned(), None);
        let mut unknown = UnknownFields::new();
        unknown.insert("isSuggested".to_owned(), true.into());
        variant.horizontal_tail = Some(HorizontalTail {
            distance_from_wing_mm: 800.0,
            sections: vec![section(0.0, None), section(200.0, None)],
            unknown,
        });
        let new = vec![section(0.0, Some("Flat")), section(300.0, None)];
        replace(&mut variant, Surface::HorizontalTail, new, |_| true);

        let tail = variant.horizontal_tail.unwrap();
        assert_eq!(tail.distance_from_wing_mm, 800.0);
        assert!(tail.unknown.is_empty());
        assert_eq!(tail.sections, [section(0.0, None), section(300.0, None)]);
    }
}
