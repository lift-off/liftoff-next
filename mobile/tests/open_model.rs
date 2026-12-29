use std::path::Path;
use std::sync::{Arc, LazyLock};

use liftoff_adapters::liftoff_file::CalculationMode;
use liftoff_mobile::{Airfoils, FileError, OpenModel, sample_models};
use liftoff_use_cases::test_flight::{Settings, StartMode};

const MODE: CalculationMode = CalculationMode::Modern;

fn airfoils() -> Arc<Airfoils> {
    static AIRFOILS: LazyLock<Arc<Airfoils>> = LazyLock::new(|| {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/airfoils");
        Airfoils::new(folder.to_str().unwrap().to_owned())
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

#[test]
fn the_search_finds_similar_names() {
    let found = airfoils().search("jx gt3 100", 5);
    assert_eq!(found.hits[0].name, "JX-GT3-100");
    assert!(airfoils().outline("JX-GT3-100").unwrap().len() > 20);
    let similar = airfoils().search("S 4089", 5);
    assert!(similar.is_similar && !similar.hits.is_empty());
}
