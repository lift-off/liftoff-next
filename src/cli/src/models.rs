//! What the command line and MCP do with models. Every result maps to JSON.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use liftoff_adapters::airfoil_library::AirfoilLibrary;
use liftoff_adapters::liftoff_file::{
    self, CalculationMode, LiftoffFile, ModelFile, UnknownFields, Variant,
};
use liftoff_use_cases::calculation::{DesignResult, Problem, design_model};
use liftoff_use_cases::model_files::{
    MODEL_EXTENSION, Note, OLD_MODEL_EXTENSION, OldAirfoils, add_used_library_airfoils,
    characteristics, find_airfoil, has_extension, missing_airfoils, read_old_model, stem,
    unclear_outline, usual_airfoil_folders, write_file,
};
use liftoff_use_cases::plan::{PlanFormat, PlanLanguage, PlanRequest};
use liftoff_use_cases::samples;
use liftoff_use_cases::sweep::fill_missing_offsets;
use liftoff_use_cases::wind_tunnel;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::airfoils::OutlineInput;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The same limit as in the app.
const MAX_SHEETING_MM: f64 = 20.0;

pub struct Model {
    pub file: ModelFile,
    /// Only after an import.
    pub notes: Vec<Note>,
}

/// A model without the data of its airfoils, which are long and never entered by hand.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelView<'a> {
    pub name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculation_mode: Option<CalculationMode>,
    /// As in a file.
    pub variants: Vec<Value>,
    pub missing_airfoils: Vec<String>,
    pub notes: &'a [Note],
}

/// The part of a model that a caller can write. Other airfoils come from the library or from the file.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ModelInput {
    name: Option<String>,
    description: Option<String>,
    calculation_mode: Option<CalculationMode>,
    /// Own airfoils by name. The wind tunnel gives them polars.
    #[serde(default)]
    pub airfoils: BTreeMap<String, OutlineInput>,
    variants: Vec<Value>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub name: String,
    pub is_ok: bool,
    pub missing_airfoils: Vec<String>,
    /// Liftoff ignores these fields. Often a name is misspelled.
    pub unknown_fields: Vec<String>,
    pub notes: Vec<Note>,
    pub variants: Vec<VariantCheck>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantCheck {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<Problem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spar_problem: Option<Problem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Calculation {
    pub name: String,
    pub calculation_mode: CalculationMode,
    pub missing_airfoils: Vec<String>,
    /// See [`Check::unknown_fields`].
    pub unknown_fields: Vec<String>,
    pub variants: Vec<VariantResult>,
}

#[derive(Debug, Serialize)]
pub struct VariantResult {
    pub name: String,
    #[serde(flatten)]
    pub result: DesignResult,
}

impl Model {
    pub fn new(name: &str) -> Self {
        Self {
            file: samples::new_model(name.to_owned()),
            notes: Vec::new(),
        }
    }

    /// Reads a `.liftoff` or a `.mdl` file.
    pub fn read(path: &Path, library: &AirfoilLibrary) -> Result<Self> {
        let content = fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
        if has_extension(path, OLD_MODEL_EXTENSION) {
            let airfoils = OldAirfoils::new(&usual_airfoil_folders(path));
            let old = read_old_model(path, &content, &airfoils, library)?;
            return Ok(Self {
                file: old.file,
                notes: old.notes,
            });
        }
        match liftoff_file::read(&content)? {
            LiftoffFile::Model(file) => Ok(Self {
                notes: file.airfoils.iter().filter_map(unclear_outline).collect(),
                file: *file,
            }),
            LiftoffFile::Airfoil(_) => {
                Err(format!("{} is an airfoil, not a model", path.display()).into())
            }
        }
    }

    /// Takes over what the input has. Id, other airfoils and unknown fields of the model stay.
    pub fn change(&mut self, input: ModelInput) -> Result<()> {
        if let Some(name) = input.name {
            self.file.name = name;
        }
        self.file.description = input.description.or(self.file.description.take());
        self.file.calculation_mode = input.calculation_mode.or(self.file.calculation_mode);
        let variants = input.variants.into_iter().enumerate();
        self.file.variants = variants
            .map(|(index, variant)| {
                variant_of(variant).map_err(|error| format!("variants[{index}]: {error}").into())
            })
            .collect::<Result<_>>()?;
        for (name, outline) in input.airfoils {
            let mut airfoil = outline.read().map_err(|e| format!("{name}: {e}"))?;
            if airfoil.polars.is_empty() {
                airfoil.polars = wind_tunnel::polars(&airfoil.coordinates);
            }
            if airfoil.polars.is_empty() {
                return Err(format!("{name}: the outline gives no useful polars").into());
            }
            self.file.airfoils.insert(name, airfoil);
        }
        // Writing checks the rules of the format.
        liftoff_file::write_model(&self.file)?;
        Ok(())
    }

    pub fn view(&self, library: &AirfoilLibrary) -> ModelView<'_> {
        ModelView {
            name: &self.file.name,
            description: self.file.description.as_deref(),
            calculation_mode: self.file.calculation_mode,
            variants: self
                .file
                .variants
                .iter()
                .map(Variant::to_file_value)
                .collect(),
            missing_airfoils: missing_airfoils(&self.file, library),
            notes: &self.notes,
        }
    }

    /// The file gets all airfoils it uses, so that it works on its own.
    pub fn save(&mut self, path: &Path, library: &AirfoilLibrary, overwrite: bool) -> Result<()> {
        ensure_extension(path, MODEL_EXTENSION)?;
        add_used_library_airfoils(&mut self.file, library);
        let content = liftoff_file::write_model(&self.file)?;
        write(path, content.as_bytes(), overwrite)
    }

    pub fn check(self, library: &AirfoilLibrary) -> Check {
        let mode = self.file.calculation_mode.unwrap_or_default();
        let calculation = self.results(&self.file.variants, library, mode);
        let variants: Vec<_> = calculation
            .variants
            .into_iter()
            .map(|variant| VariantCheck {
                name: variant.name,
                problem: variant.result.problem,
                spar_problem: variant.result.spar_problem,
            })
            .collect();
        let can_fly = |v: &VariantCheck| v.problem.is_none();
        // A model without a spar is not finished, but fine.
        let can_carry =
            |v: &VariantCheck| !matches!(v.spar_problem, Some(Problem::SparTooWeak { .. }));
        Check {
            is_ok: calculation.missing_airfoils.is_empty()
                && variants.iter().all(|v| can_fly(v) && can_carry(v)),
            name: calculation.name,
            missing_airfoils: calculation.missing_airfoils,
            unknown_fields: calculation.unknown_fields,
            notes: self.notes,
            variants,
        }
    }

    /// Calculates one variant or all of them. Without a mode, the one of the model counts.
    pub fn calculate(
        &self,
        library: &AirfoilLibrary,
        variant: Option<&str>,
        mode: Option<CalculationMode>,
    ) -> Result<Calculation> {
        let mode = mode.or(self.file.calculation_mode).unwrap_or_default();
        let variants = match variant {
            Some(wanted) => std::slice::from_ref(self.variant(wanted)?),
            None => &self.file.variants[..],
        };
        Ok(self.results(variants, library, mode))
    }

    fn results(
        &self,
        variants: &[Variant],
        library: &AirfoilLibrary,
        mode: CalculationMode,
    ) -> Calculation {
        let results = variants.iter().map(|variant| {
            let airfoils = characteristics(&self.file, variant, library, mode.into());
            let mut complete = variant.clone();
            fill_missing_offsets(&mut complete);
            VariantResult {
                name: variant.name.clone(),
                result: design_model(&complete, &airfoils, mode.into()),
            }
        });
        Calculation {
            name: self.file.name.clone(),
            calculation_mode: mode,
            missing_airfoils: missing_airfoils(&self.file, library),
            unknown_fields: unknown_fields(&self.file.variants),
            variants: results.collect(),
        }
    }

    pub fn save_plan(
        &self,
        library: &AirfoilLibrary,
        path: &Path,
        plan: &PlanOptions,
        overwrite: bool,
    ) -> Result<()> {
        let is_dxf = has_extension(path, PlanFormat::Dxf.extension());
        let format = plan.format.unwrap_or(match is_dxf {
            true => PlanFormat::Dxf,
            false => PlanFormat::Page,
        });
        ensure_extension(path, format.extension())?;
        if !(0.0..=MAX_SHEETING_MM).contains(&plan.sheeting_mm) {
            return Err(format!("The sheeting must be from 0 to {MAX_SHEETING_MM} mm").into());
        }
        let variant = match (&plan.variant, &self.file.variants[..]) {
            (Some(wanted), _) => self.variant(wanted)?,
            (None, [only]) => only,
            (None, _) => return Err(self.choose_variant("Which variant?").into()),
        };
        let request = PlanRequest {
            format,
            sheeting_mm: plan.sheeting_mm,
            language: plan.language,
            model_name: self.file.name.clone(),
        };
        let find = |name: &str| Some(find_airfoil(&self.file, library, name)?.coordinates);
        write(path, &request.content(variant.clone(), find)?, overwrite)
    }

    /// By name or by position, starting at 1.
    fn variant(&self, wanted: &str) -> Result<&Variant> {
        let variants = &self.file.variants;
        let by_name = variants.iter().find(|v| v.name == wanted);
        let position = || wanted.parse::<usize>().ok()?.checked_sub(1);
        let found = by_name.or_else(|| variants.get(position()?));
        let problem = || self.choose_variant(&format!("There is no variant \"{wanted}\"."));
        Ok(found.ok_or_else(problem)?)
    }

    fn choose_variant(&self, problem: &str) -> String {
        let variants = self.file.variants.iter().enumerate();
        let names: Vec<_> = variants
            .map(|(index, v)| format!("{} \"{}\"", index + 1, v.name))
            .collect();
        format!("{problem} The model has: {}", names.join(", "))
    }
}

#[derive(Debug)]
pub struct PlanOptions {
    /// `None` follows from the name of the file.
    pub format: Option<PlanFormat>,
    pub sheeting_mm: f64,
    pub language: PlanLanguage,
    /// Only a model with one variant needs none.
    pub variant: Option<String>,
}

/// Reads one of the names that the files use, such as `airfoilTemplates`.
pub fn choice<T: for<'a> Deserialize<'a>>(name: &str) -> Result<T> {
    Ok(serde_json::from_value(json!(name))?)
}

/// A caller need not invent an id.
fn variant_of(mut value: Value) -> serde_json::Result<Variant> {
    if let Some(fields) = value.as_object_mut() {
        fields
            .entry("id")
            .or_insert_with(|| uuid::Uuid::new_v4().to_string().into());
        fields.entry("name").or_insert_with(|| "".into());
        fields.entry("design").or_insert_with(|| json!({}));
    }
    Variant::from_file_value(value)
}

fn ensure_extension(path: &Path, extension: &str) -> Result<()> {
    if has_extension(path, extension) && !stem(path).is_empty() {
        return Ok(());
    }
    Err(format!("The name of the file must end with .{extension}").into())
}

fn write(path: &Path, content: &[u8], overwrite: bool) -> Result<()> {
    if path.exists() && !overwrite {
        return Err(format!("{} exists already", path.display()).into());
    }
    let result = write_file(path, content);
    result.map_err(|e| format!("Cannot write {}: {e}", path.display()).into())
}

fn unknown_fields(variants: &[Variant]) -> Vec<String> {
    let mut found = Vec::new();
    for (index, variant) in variants.iter().enumerate() {
        let path = format!("variants[{index}]");
        let mut add = |part: &str, unknown: &UnknownFields| {
            found.extend(unknown.keys().map(|key| format!("{path}{part}.{key}")));
        };
        add("", &variant.unknown);
        add(".wing", &variant.wing.unknown);
        for (i, section) in variant.wing.sections.iter().enumerate() {
            add(&format!(".wing.sections[{i}]"), &section.unknown);
        }
        if let Some(tail) = &variant.horizontal_tail {
            add(".horizontalTail", &tail.unknown);
            for (i, section) in tail.sections.iter().enumerate() {
                add(&format!(".horizontalTail.sections[{i}]"), &section.unknown);
            }
        }
        add(".design", &variant.design.unknown);
        if let Some(range) = &variant.neutral_point {
            add(".neutralPoint", &range.unknown);
        }
        if let Some(spar) = &variant.spar {
            add(".spar", &spar.unknown);
        }
        if let Some(joiner) = &variant.wing_joiner {
            add(".wingJoiner", &joiner.unknown);
        }
    }
    found
}
