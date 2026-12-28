//! The files with the plan in full size.

use std::collections::BTreeMap;

use liftoff_adapters::full_size_plan::{
    PlanError, PlanInput, PlanLabels, airfoil_templates_pdf, plan_dxf, plan_on_sheets_pdf, plan_pdf,
};
use liftoff_adapters::liftoff_file::Variant;
use serde::Deserialize;

use crate::documents::{FileProblem, airfoil_names};
use crate::sweep::fill_missing_offsets;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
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

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRequest {
    pub format: PlanFormat,
    pub sheeting_mm: f64,
    pub labels: PlanLabels,
    /// Without the extension.
    pub file_name: String,
}

impl PlanRequest {
    /// `find_outline` gives the coordinates of an airfoil with the chord 1.
    pub fn content(
        &self,
        mut variant: Variant,
        find_outline: impl Fn(&str) -> Option<Vec<[f64; 2]>>,
    ) -> Result<Vec<u8>, FileProblem> {
        fill_missing_offsets(&mut variant);
        let mut outlines = BTreeMap::new();
        for name in airfoil_names(std::slice::from_ref(&variant)) {
            if let Some(outline) = find_outline(&name) {
                outlines.insert(name, outline);
            }
        }
        let input = PlanInput {
            variant: &variant,
            outlines: &outlines,
            sheeting_mm: self.sheeting_mm,
            labels: &self.labels,
        };
        Ok(match self.format {
            PlanFormat::Page => plan_pdf(input)?,
            PlanFormat::Sheets => plan_on_sheets_pdf(input),
            PlanFormat::AirfoilTemplates => airfoil_templates_pdf(input)?,
            PlanFormat::Dxf => plan_dxf(input)?,
        })
    }
}

impl From<PlanError> for FileProblem {
    fn from(error: PlanError) -> Self {
        match error {
            PlanError::MissingAirfoil => Self::AirfoilMissing,
            PlanError::SheetingTooThick => Self::SheetingTooThick,
            PlanError::TooLarge => Self::PlanTooLarge,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::tests::test_documents;
    use crate::samples;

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
            labels: PlanLabels::default(),
            file_name: "Plan".to_owned(),
        }
    }

    #[test]
    fn every_sample_has_a_plan_in_every_format() {
        let mut documents = test_documents();
        for file in samples::files() {
            let model = documents.open_unsaved(file);
            for format in FORMATS {
                let find = |name: &str| documents.airfoil(model.id, name).map(|a| a.coordinates);
                let variant = model.variants[0].clone();
                let content = request(format, 1.0).content(variant, find);
                let content = content.unwrap();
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
        assert_eq!(problem(PlanFormat::Dxf), Some(FileProblem::AirfoilMissing));
    }
}
