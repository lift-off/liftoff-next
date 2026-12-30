//! The files with the plan in full size.

use std::collections::BTreeMap;

use liftoff_adapters::full_size_plan::{
    PlanError, PlanInput, PlanLabels, airfoil_templates_pdf, plan_dxf, plan_on_sheets_pdf, plan_pdf,
};
use liftoff_adapters::liftoff_file::{Section, Variant};
use serde::Deserialize;

use crate::model_files::airfoil_names;
use crate::sweep::fill_missing_offsets;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlanFormat {
    /// One large page.
    Page,
    /// A4 sheets to glue together.
    Sheets,
    AirfoilTemplates,
    Dxf,
}

impl PlanFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Page | Self::Sheets | Self::AirfoilTemplates => "pdf",
            Self::Dxf => "dxf",
        }
    }
}

/// The language of the texts in the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlanLanguage {
    #[serde(rename = "de")]
    German,
    #[serde(rename = "en")]
    English,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRequest {
    pub format: PlanFormat,
    /// The ribs get smaller by this on all sides.
    pub sheeting_mm: f64,
    pub language: PlanLanguage,
    pub model_name: String,
}

impl PlanRequest {
    /// `find_outline` gives the coordinates of an airfoil with the chord 1.
    pub fn content(
        &self,
        mut variant: Variant,
        find_outline: impl Fn(&str) -> Option<Vec<[f64; 2]>>,
    ) -> Result<Vec<u8>, PlanError> {
        fill_missing_offsets(&mut variant);
        let mut outlines = BTreeMap::new();
        for name in airfoil_names(std::slice::from_ref(&variant)) {
            if let Some(outline) = find_outline(&name) {
                outlines.insert(name, outline);
            }
        }
        let labels = labels(self.language, &self.model_name, &variant);
        let input = PlanInput {
            variant: &variant,
            outlines: &outlines,
            sheeting_mm: self.sheeting_mm,
            labels: &labels,
        };
        match self.format {
            PlanFormat::Page => plan_pdf(input),
            PlanFormat::Sheets => Ok(plan_on_sheets_pdf(input)),
            PlanFormat::AirfoilTemplates => airfoil_templates_pdf(input),
            PlanFormat::Dxf => plan_dxf(input),
        }
    }
}

fn labels(language: PlanLanguage, model_name: &str, variant: &Variant) -> PlanLabels {
    let names = [model_name, &variant.name].map(str::trim);
    let names: Vec<&str> = names.into_iter().filter(|name| !name.is_empty()).collect();
    let subject = names.join(", ");
    let wing = &variant.wing.sections;
    let tail = variant.horizontal_tail.as_ref();
    let tail = tail.map_or(&[][..], |tail| &tail.sections);
    let opening_angle = variant.v_tail_opening_angle_degrees;
    match language {
        PlanLanguage::German => PlanLabels {
            title: format!("{subject} · rechte Hälfte"),
            wing: "Tragflügel".to_owned(),
            horizontal_tail: opening_angle.map_or("Höhenleitwerk".to_owned(), |angle| {
                format!(
                    "V-Leitwerk, wahre Grösse, Öffnungswinkel {}°",
                    angle.to_string().replace('.', ",")
                )
            }),
            wing_sections: section_names(wing, ["Wurzel", "Knick", "Randbogen"]),
            tail_sections: section_names(tail, ["Wurzel", "Knick", "Randbogen"]),
            from_center: "ab Mitte".to_owned(),
            chord: "Tiefe".to_owned(),
            spar: "Holm, Vorschlag: an der dicksten Stelle des Profils".to_owned(),
            missing_spar: "Ohne Holm: Holmbreite oder Profil fehlt".to_owned(),
            blended_airfoil: "Übergang".to_owned(),
            sheeting: "abgezogene Beplankung".to_owned(),
            sheet: "Blatt".to_owned(),
            overview: "Übersicht der Blätter".to_owned(),
            print_hint: "Mit 100 % drucken und die Linie nachmessen: genau 100 mm.".to_owned(),
            glue_hint: "Links und oben an der gepunkteten Linie schneiden. Dann die Kreuze aufeinanderlegen und kleben.".to_owned(),
            decimal_separator: ",".to_owned(),
        },
        PlanLanguage::English => PlanLabels {
            title: format!("{subject} · right half"),
            wing: "Wing".to_owned(),
            horizontal_tail: opening_angle.map_or("Horizontal tail".to_owned(), |angle| {
                format!("V-tail, true size, opening angle {angle}°")
            }),
            wing_sections: section_names(wing, ["Root", "Panel break", "Tip"]),
            tail_sections: section_names(tail, ["Root", "Panel break", "Tip"]),
            from_center: "from the center".to_owned(),
            chord: "Chord".to_owned(),
            spar: "Spar, suggested: at the thickest place of the airfoil".to_owned(),
            missing_spar: "No spar: spar width or airfoil is missing".to_owned(),
            blended_airfoil: "Blended".to_owned(),
            sheeting: "subtracted sheeting".to_owned(),
            sheet: "Sheet".to_owned(),
            overview: "Overview of the sheets".to_owned(),
            print_hint: "Print at 100 % and measure the line: exactly 100 mm.".to_owned(),
            glue_hint: "Cut along the dotted line on the left and at the top. Then put the crosses on each other and glue.".to_owned(),
            decimal_separator: ".".to_owned(),
        },
    }
}

fn section_names(sections: &[Section], [root, panel_break, tip]: [&str; 3]) -> Vec<String> {
    let name = |index| match index {
        0 => root.to_owned(),
        _ if index == sections.len() - 1 => tip.to_owned(),
        _ => format!("{panel_break} {index}"),
    };
    (0..sections.len()).map(name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_files::find_airfoil;
    use crate::samples;
    use crate::test_support::library;

    const FORMATS: [PlanFormat; 4] = [
        PlanFormat::Page,
        PlanFormat::Sheets,
        PlanFormat::AirfoilTemplates,
        PlanFormat::Dxf,
    ];

    fn request(format: PlanFormat, sheeting_mm: f64) -> PlanRequest {
        PlanRequest {
            format,
            sheeting_mm,
            language: PlanLanguage::German,
            model_name: "Test".to_owned(),
        }
    }

    #[test]
    fn every_sample_has_a_plan_in_every_format() {
        for file in samples::files() {
            for format in FORMATS {
                let find = |name: &str| Some(find_airfoil(&file, library(), name)?.coordinates);
                let variant = file.variants[0].clone();
                let content = request(format, 1.0).content(variant, find).unwrap();
                let is_pdf = content.starts_with(b"%PDF-");
                assert_eq!(is_pdf, format != PlanFormat::Dxf);
            }
        }
    }

    #[test]
    fn a_missing_airfoil_is_a_problem_only_where_it_is_drawn() {
        let variant = samples::new_variant("Test".to_owned(), None);
        let problem = |format: PlanFormat| {
            let content = request(format, 0.0).content(variant.clone(), |_| None);
            content.err()
        };
        assert_eq!(problem(PlanFormat::Page), None);
        assert_eq!(problem(PlanFormat::Dxf), Some(PlanError::MissingAirfoil));
    }

    #[test]
    fn the_labels_name_the_model_and_every_section() {
        let mut variant = samples::new_variant(String::new(), None);
        let german = labels(PlanLanguage::German, "Möwe", &variant);
        assert_eq!(german.title, "Möwe · rechte Hälfte");
        assert_eq!(german.wing_sections, ["Wurzel", "Knick 1", "Randbogen"]);
        assert!(german.tail_sections.is_empty());
        variant.name = "Light".to_owned();
        let english = labels(PlanLanguage::English, "Möwe", &variant);
        assert_eq!(english.title, "Möwe, Light · right half");
        assert_eq!(english.wing_sections, ["Root", "Panel break 1", "Tip"]);
    }
}
