use std::path::Path;
use std::sync::{Arc, LazyLock};

use liftoff_adapters::liftoff_file::CalculationMode;
use liftoff_mobile::{Airfoils, FileError, OpenModel, exported_shape, sample_models};
use liftoff_use_cases::test_flight::{Settings, StartMode};
use liftoff_use_cases::wing_designer::Surface;
use serde_json::{Value, json};

const MODE: CalculationMode = CalculationMode::Modern;

fn airfoils() -> Arc<Airfoils> {
    static AIRFOILS: LazyLock<Arc<Airfoils>> = LazyLock::new(|| {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/airfoils");
        Airfoils::new(
            folder.to_str().unwrap().to_owned(),
            "no own airfoils".to_owned(),
        )
    });
    Arc::clone(&AIRFOILS)
}

#[test]
fn every_sample_has_all_results() {
    for model in sample_models(airfoils()) {
        let variant = model.inputs().variants.swap_remove(0);
        let calculation = model.calculate(variant, MODE);
        assert_eq!(calculation.result.problem, None);
        assert_eq!(calculation.result.spar_problem, None);
        assert!(calculation.result.stability.is_some());
        let sections = &calculation.complete.wing.sections;
        assert!(sections.iter().all(|s| s.sweep_offset_mm.is_some()));
    }
}

#[test]
fn a_written_model_works_without_the_library() {
    let model = OpenModel::new_model("Test".to_owned(), airfoils());
    let content = model.write(model.inputs()).unwrap();
    let again = OpenModel::read(&content, Arc::default()).unwrap();
    assert_eq!(again.inputs(), model.inputs());
    assert!(again.missing_airfoils(again.inputs().variants).is_empty());
    let variant = again.inputs().variants.swap_remove(0);
    assert!(again.calculate(variant, MODE).result.stability.is_some());
}

#[test]
fn unknown_fields_survive_a_change() {
    let model = OpenModel::new_model("Test".to_owned(), airfoils());
    let content = String::from_utf8(model.write(model.inputs()).unwrap()).unwrap();
    let content = content.replacen("\"design\": {", "\"design\": { \"fromTheFuture\": 42,", 1);
    let content = content.replacen('{', "{ \"alsoNew\": true,", 1);
    let model = OpenModel::read(content.as_bytes(), airfoils()).unwrap();
    let mut inputs = model.inputs();
    inputs.variants[0].design.lift_coefficient = Some(0.6);
    let written = String::from_utf8(model.write(inputs).unwrap()).unwrap();
    assert!(written.contains("\"fromTheFuture\": 42"));
    assert!(written.contains("\"alsoNew\": true"));
    assert!(written.contains("\"liftCoefficient\": 0.6"));
}

#[test]
fn a_model_flies_with_the_fitting_decalage() {
    let model = sample_models(airfoils()).swap_remove(0);
    let variant = model.inputs().variants.swap_remove(0);
    let result = model.calculate(variant.clone(), MODE).result;
    let settings = Settings {
        center_of_gravity_mm: result.stability.unwrap().centers_of_gravity_mm.safe,
        decalage_degrees: None,
        mass_g: result.overview.unwrap().mass_g.unwrap(),
        start: StartMode::Glide,
    };
    let flight = model.fly(variant, MODE, settings).flight.unwrap();
    assert!(!flight.is_crash);
    assert!(flight.points.len() > 10);
}

#[test]
fn an_old_model_is_imported() {
    let content = include_bytes!("../../adapters/tests/legacy_models/ASW 15B.mdl");
    let model = OpenModel::import_old(content, "ASW 15B.mdl", airfoils()).unwrap();
    assert_eq!(model.inputs().name, "ASW 15B");
    assert!(!model.is_read_only());
    model.write(model.inputs()).unwrap();
}

#[test]
fn damaged_files_are_reported() {
    let read = |content: &[u8]| OpenModel::read(content, airfoils()).err();
    assert_eq!(read(b"no model"), Some(FileError::Unreadable));
    let import = OpenModel::import_old(b"<a/>", "a.mdl", airfoils());
    assert_eq!(import.err(), Some(FileError::Unreadable));
}

#[test]
fn a_file_of_a_newer_liftoff_is_read_only() {
    let model = OpenModel::new_model("Test".to_owned(), airfoils());
    let content = String::from_utf8(model.write(model.inputs()).unwrap()).unwrap();
    let newer = content.replacen("\"formatVersion\": 1", "\"formatVersion\": 99", 1);
    let model = OpenModel::read(newer.as_bytes(), airfoils()).unwrap();
    assert!(model.is_read_only());
    assert_eq!(model.write(model.inputs()), Err(FileError::NewerVersion));
}

/// Asks like the airfoil page, for the first variant.
fn ask(model: &Arc<OpenModel>, question: Value) -> (Value, Option<Arc<OpenModel>>) {
    let variants = model.inputs().variants;
    let answer = model.answer_airfoil_page(&question.to_string(), variants, MODE);
    (serde_json::from_str(&answer.json).unwrap(), answer.model)
}

#[test]
fn the_airfoil_page_finds_similar_names() {
    let model = sample_models(airfoils()).swap_remove(0);
    let search = |text: &str| {
        let question = json!({ "command": "search_airfoils", "text": text, "thickness": {} });
        ask(&model, question).0["value"].take()
    };
    assert_eq!(search("jx gt3 100")["hits"][0]["name"], "JX-GT3-100");
    assert_eq!(search("S 4089")["isSimilar"], true);
    let question = json!({ "command": "airfoil_details", "name": "MH 32", "chordMm": 200 });
    let (details, _) = ask(&model, question);
    assert!(!details["value"]["polars"].as_array().unwrap().is_empty());
    let file = model.airfoil_file("MH 32", "dat").unwrap();
    assert!(file.starts_with(b"MH 32"));
}

#[test]
fn a_model_keeps_an_airfoil_that_the_user_deletes() {
    let own = std::env::temp_dir().join(format!("liftoff-mobile-{}", std::process::id()));
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/airfoils/none");
    let text = |path: &Path| path.to_str().unwrap().to_owned();
    let airfoils = Airfoils::new(text(&shipped), text(&own));
    let mut model = OpenModel::new_model("Test".to_owned(), Arc::clone(&airfoils));
    let content = {
        let mut inputs = model.inputs();
        for section in &mut inputs.variants[0].wing.sections {
            section.airfoil = section.airfoil.take().map(|_| "Mine".to_owned());
        }
        model.write(inputs).unwrap()
    };
    model = OpenModel::read(&content, airfoils).unwrap();
    let variants = model.inputs().variants;
    assert_eq!(model.missing_airfoils(variants.clone()), ["Mine"]);

    let airfoil = ask(&model, json!({ "command": "new_airfoil" })).0["value"].take();
    let save = |is_new: bool| json!({ "command": "save_airfoil", "name": "Mine", "airfoil": airfoil, "isNew": is_new });
    let (saved, changed) = ask(&model, save(true));
    assert_eq!(saved["value"], false);
    assert!(
        changed
            .unwrap()
            .missing_airfoils(variants.clone())
            .is_empty()
    );
    assert_eq!(ask(&model, save(true)).0["problem"], "nameTaken");

    let (computed, changed) = ask(
        &model,
        json!({ "command": "compute_polars", "name": "Mine" }),
    );
    assert_eq!(computed["value"], true);
    let result = changed.unwrap().calculate(variants[0].clone(), MODE).result;
    assert!(result.performance.is_some());

    let delete = json!({ "command": "delete_airfoil", "name": "Mine" });
    let (_, changed) = ask(&model, delete.clone());
    assert!(changed.unwrap().write(model.inputs()).is_ok());
    let details = r#"{ "command": "airfoil_details", "name": "Mine", "chordMm": 200 }"#;
    let answer = |variants| model.answer_airfoil_page(details, variants, MODE).json;
    assert_eq!(answer(Vec::new()), r#"{"value":null}"#);
    assert_ne!(answer(variants.clone()), r#"{"value":null}"#);
    // Another window still has the model as it was before.
    let written = model.write(model.inputs()).unwrap();
    let again = OpenModel::read(&written, Arc::default()).unwrap();
    assert!(again.missing_airfoils(variants).is_empty());
    assert_eq!(ask(&model, delete).0["problem"], "inaccessible");

    let (undone, _) = ask(&model, json!({ "command": "undo_delete" }));
    assert_eq!(undone, json!({ "value": null }));
    assert_eq!(std::fs::read_dir(&own).unwrap().count(), 1);
    std::fs::remove_dir_all(own).unwrap();
}

#[test]
fn a_shape_survives_the_wing_designer() {
    let model = sample_models(airfoils()).swap_remove(0);
    let variant = model.inputs().variants.swap_remove(0);
    let file = exported_shape(&variant, Surface::Wing).unwrap();
    let shape = model.import_shape(variant.clone(), Surface::Wing, &file);
    let sections = shape.unwrap().variant.wing.sections;
    assert_eq!(sections.len(), variant.wing.sections.len());
    assert_eq!(sections[0].chord_mm, variant.wing.sections[0].chord_mm);
    let damaged = model.import_shape(variant, Surface::Wing, b"nothing");
    assert_eq!(damaged.err(), Some(FileError::Unreadable));
}

#[test]
fn a_duplicate_is_a_model_of_its_own() {
    let model = OpenModel::new_model("Glider".to_owned(), airfoils());
    let content = |model: &OpenModel| {
        let content = model.write(model.inputs()).unwrap();
        serde_json::from_slice::<serde_json::Value>(&content).unwrap()
    };
    let (original, copy) = (content(&model), content(&model.duplicate()));
    assert_ne!(original["id"], copy["id"]);
    assert_eq!(original["variants"], copy["variants"]);
}
