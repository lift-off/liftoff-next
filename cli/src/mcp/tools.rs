//! Each tool only maps its arguments to the same functions that the command line uses.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use liftoff_adapters::airfoil_library::AirfoilLibrary;
use liftoff_adapters::liftoff_file::CalculationMode;
use liftoff_use_cases::model_files::stem;
use liftoff_use_cases::plan::{PlanFormat, PlanLanguage};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::airfoils;
use crate::models::{Model, ModelInput, PlanOptions, Result};

const MODEL_SCHEMA: &str = include_str!("../../../docs/file-format/liftoff-model.schema.json");
/// The library has thousands of airfoils.
const MAX_AIRFOILS: usize = 50;

pub fn list() -> Value {
    let path = json!({
        "type": "string",
        "description": "Absolute path of a .liftoff file or of an old .mdl file.",
    });
    let target = json!({ "type": "string", "description": "Absolute path of the .liftoff file." });
    let overwrite = json!({
        "type": "boolean",
        "description": "Replaces a file that exists already. Ask the user first.",
    });
    let variant = json!({
        "type": "string",
        "description": "Name of the variant, or its number starting at 1.",
    });
    let mut tools = json!([
        {
            "name": "create_model",
            "title": "Create a model",
            "description": "Gives a usual glider with a wingspan of 2.5 m as a start for a new model. Saves nothing.",
            "inputSchema": schema(json!({ "name": { "type": "string" } }), &["name"]),
        },
        {
            "name": "read_model",
            "title": "Read a model",
            "description": "Reads the inputs of a model with all variants. Leaves out the data of the airfoils.",
            "inputSchema": schema(json!({ "path": path }), &["path"]),
        },
        {
            "name": "import_model",
            "title": "Import an old model",
            "description": "Converts a .mdl file of the old Liftoff to a new .liftoff file. The old file stays as it is.",
            "inputSchema": schema(
                json!({
                    "oldPath": { "type": "string", "description": "Absolute path of the .mdl file." },
                    "path": target,
                    "overwrite": overwrite,
                }),
                &["oldPath", "path"],
            ),
        },
        {
            "name": "calculate_model",
            "title": "Calculate a model",
            "description": "Calculates center of gravity, stability, performance, spar and wing joiner. Give a path, a model, or both: then the model replaces the variants of the file for this calculation, and the airfoils of the file are known. Saves nothing.",
            "inputSchema": model_schema(
                json!({
                    "path": path,
                    "model": { "$ref": "#/$defs/model" },
                    "variant": { "type": "string", "description": "Name of one variant, or its number starting at 1. Missing means all." },
                    "calculationMode": { "enum": ["modern", "classic"], "description": "Missing means: the one of the model, otherwise modern. Classic gives the results of the old Liftoff, including its errors." },
                }),
                &[],
            ),
        },
        {
            "name": "save_model",
            "title": "Save a model",
            "description": "Saves a model as a .liftoff file, with all airfoils it uses. If the file exists and overwrite is set, its id, its airfoils and a missing name or description stay.",
            "inputSchema": model_schema(
                json!({ "path": target, "model": { "$ref": "#/$defs/model" }, "overwrite": overwrite }),
                &["path", "model"],
            ),
        },
        {
            "name": "save_plan",
            "title": "Save the plan in full size",
            "description": "Saves the right half of wing and horizontal tail in full size, as PDF or DXF. The model must be a file.",
            "inputSchema": schema(
                json!({
                    "path": path,
                    "target": { "type": "string", "description": "Absolute path of the new .pdf or .dxf file." },
                    "format": {
                        "enum": ["page", "sheets", "airfoilTemplates", "dxf"],
                        "description": "One large page, A4 sheets to glue together, a template for each rib, or a drawing for CAD. Missing means: page or dxf, as the name of the file says.",
                    },
                    "variant": variant,
                    "sheetingMm": { "type": "number", "minimum": 0, "maximum": 20, "description": "Makes the ribs smaller by this on all sides." },
                    "language": { "enum": ["de", "en"], "description": "Of the texts in the plan. Missing means English." },
                    "overwrite": overwrite,
                }),
                &["path", "target"],
            ),
        },
        {
            "name": "search_airfoils",
            "title": "Search airfoils",
            "description": "Finds airfoils by words in their name or description. Without a match it gives similar names.",
            "inputSchema": schema(
                json!({
                    "text": { "type": "string" },
                    "minThicknessPercent": { "type": "number" },
                    "maxThicknessPercent": { "type": "number" },
                }),
                &["text"],
            ),
        },
    ]);
    for tool in tools.as_array_mut().into_iter().flatten() {
        let name = tool["name"].as_str().unwrap_or_default();
        let writes = ["import_model", "save_model", "save_plan"].contains(&name);
        tool["annotations"] = json!({
            "readOnlyHint": !writes,
            "destructiveHint": writes,
            "openWorldHint": false,
        });
    }
    tools
}

fn schema(properties: Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

/// Takes the description of a variant from the schema of the file format.
fn model_schema(properties: Value, required: &[&str]) -> Value {
    let format: Value = serde_json::from_str(MODEL_SCHEMA).expect("the schema is valid JSON");
    let mut definitions = format["$defs"].clone();
    if let Some(definitions) = definitions.as_object_mut() {
        definitions.remove("airfoil");
    }
    definitions["variant"]["required"] = json!(["wing"]);
    definitions["variant"]["properties"]["id"]["description"] =
        "Keep it when you change a variant. A new variant needs none.".into();
    definitions["section"]["properties"]["airfoil"]["description"] =
        "Name from search_airfoils. Missing means: blended between the neighbours.".into();
    definitions["model"] = json!({
        "type": "object",
        "properties": {
            "name": { "type": "string" },
            "description": { "type": "string" },
            "calculationMode": format["properties"]["calculationMode"],
            "variants": format["properties"]["variants"],
        },
        "required": ["variants"],
        "additionalProperties": false,
    });
    let mut schema = schema(properties, required);
    schema["$defs"] = definitions;
    schema
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Create {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Read {
    path: PathBuf,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Import {
    old_path: PathBuf,
    path: PathBuf,
    #[serde(default)]
    overwrite: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Calculate {
    path: Option<PathBuf>,
    model: Option<ModelInput>,
    variant: Option<String>,
    calculation_mode: Option<CalculationMode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Save {
    path: PathBuf,
    model: ModelInput,
    #[serde(default)]
    overwrite: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SavePlan {
    path: PathBuf,
    target: PathBuf,
    format: Option<PlanFormat>,
    variant: Option<String>,
    #[serde(default)]
    sheeting_mm: f64,
    language: Option<PlanLanguage>,
    #[serde(default)]
    overwrite: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Search {
    text: String,
    min_thickness_percent: Option<f64>,
    max_thickness_percent: Option<f64>,
}

/// `None` if there is no such tool.
pub fn call(name: &str, arguments: &Value, library: &AirfoilLibrary) -> Option<Result<Value>> {
    let tool = match name {
        "create_model" => create,
        "read_model" => read,
        "import_model" => import,
        "calculate_model" => calculate,
        "save_model" => save,
        "save_plan" => save_plan,
        "search_airfoils" => search,
        _ => return None,
    };
    // One strange model must not end the server.
    let result = catch_unwind(AssertUnwindSafe(|| tool(arguments, library)));
    Some(result.unwrap_or_else(|_| Err("Liftoff cannot handle this input".into())))
}

fn create(arguments: &Value, library: &AirfoilLibrary) -> Result<Value> {
    let Create { name } = parse(arguments)?;
    Ok(serde_json::to_value(Model::new(&name).view(library))?)
}

fn read(arguments: &Value, library: &AirfoilLibrary) -> Result<Value> {
    let Read { path } = parse(arguments)?;
    let model = Model::read(absolute(&path)?, library)?;
    Ok(serde_json::to_value(model.view(library))?)
}

fn import(arguments: &Value, library: &AirfoilLibrary) -> Result<Value> {
    let input: Import = parse(arguments)?;
    let path = absolute(&input.path)?;
    let mut model = Model::read(absolute(&input.old_path)?, library)?;
    model.save(path, library, input.overwrite)?;
    Ok(serde_json::to_value(model.view(library))?)
}

fn calculate(arguments: &Value, library: &AirfoilLibrary) -> Result<Value> {
    let input: Calculate = parse(arguments)?;
    let mut model = match (&input.path, &input.model) {
        (Some(path), _) => Model::read(absolute(path)?, library)?,
        (None, Some(_)) => Model::new("Model"),
        (None, None) => return Err("Give a path or a model".into()),
    };
    if let Some(change) = input.model {
        model.change(change)?;
    }
    let variant = input.variant.as_deref();
    let result = model.calculate(library, variant, input.calculation_mode)?;
    let mut result = serde_json::to_value(result)?;
    round_numbers(&mut result);
    Ok(result)
}

/// The assistant reads and pays for every digit.
fn round_numbers(value: &mut Value) {
    match value {
        Value::Number(number) if number.is_f64() => {
            let rounded = number.as_f64().map(|v| (v * 1e4).round() / 1e4);
            *value = rounded.into();
        }
        Value::Array(values) => values.iter_mut().for_each(round_numbers),
        Value::Object(fields) => fields.values_mut().for_each(round_numbers),
        _ => {}
    }
}

fn save(arguments: &Value, library: &AirfoilLibrary) -> Result<Value> {
    let input: Save = parse(arguments)?;
    let path = absolute(&input.path)?;
    let mut model = if input.overwrite && path.exists() {
        Model::read(path, library)?
    } else {
        Model::new(&stem(path))
    };
    model.change(input.model)?;
    model.save(path, library, input.overwrite)?;
    Ok(serde_json::to_value(model.check(library))?)
}

fn save_plan(arguments: &Value, library: &AirfoilLibrary) -> Result<Value> {
    let input: SavePlan = parse(arguments)?;
    let target = absolute(&input.target)?;
    let options = PlanOptions {
        format: input.format,
        sheeting_mm: input.sheeting_mm,
        language: input.language.unwrap_or(PlanLanguage::English),
        variant: input.variant,
    };
    let model = Model::read(absolute(&input.path)?, library)?;
    model.save_plan(library, target, &options, input.overwrite)?;
    Ok(json!({ "path": target }))
}

fn search(arguments: &Value, library: &AirfoilLibrary) -> Result<Value> {
    let input: Search = parse(arguments)?;
    let (min, max) = (input.min_thickness_percent, input.max_thickness_percent);
    let mut found = airfoils::search(library, &input.text);
    let has_match = !found.is_empty();
    if !has_match {
        let similar = library.similar(&input.text);
        found = airfoils::describe(similar);
    }
    if min.is_some() || max.is_some() {
        let range = min.unwrap_or(0.0)..=max.unwrap_or(100.0);
        found.retain(|a| a.thickness_percent.is_some_and(|t| range.contains(&t)));
    }
    let count = found.len();
    found.truncate(MAX_AIRFOILS);
    Ok(json!({ "hasMatch": has_match, "count": count, "airfoils": found }))
}

fn parse<T: DeserializeOwned>(arguments: &Value) -> Result<T> {
    Ok(T::deserialize(arguments)?)
}

/// The server runs in a folder that the user does not know.
fn absolute(path: &Path) -> Result<&Path> {
    if path.is_absolute() {
        return Ok(path);
    }
    Err(format!("{} must be an absolute path", path.display()).into())
}
