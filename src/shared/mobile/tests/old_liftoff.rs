use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use liftoff_adapters::liftoff_file::CalculationMode;
use liftoff_mobile::{Airfoils, OldLiftoffImport, OpenModel};
use serde_json::{Value, json};

/// No shipped airfoil has this outline.
const CHANGED_AIRFOIL: &str = r#"<airfoil><coordinates>
    <point x="100" y="0"/><point x="80" y="2.5"/><point x="60" y="5"/><point x="30" y="7"/><point x="10" y="5"/>
    <point x="0" y="0"/><point x="10" y="-2"/><point x="30" y="-2"/><point x="60" y="-1"/>
    <point x="80" y="-0.5"/>
    <point x="100" y="0"/>
</coordinates></airfoil>"#;

struct TestFolder(PathBuf);

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn ask(import: &OldLiftoffImport, question: Value) -> Value {
    let answer: Value = serde_json::from_str(&import.answer(&question.to_string())).unwrap();
    answer.get("value").expect("no problem").clone()
}

#[test]
fn the_welcome_page_copies_models_with_changed_airfoils() {
    let folder =
        TestFolder(std::env::temp_dir().join(format!("liftoff-old-{}", std::process::id())));
    let old = folder.0.join("old");
    fs::create_dir_all(old.join("airfoils")).unwrap();
    fs::write(old.join("airfoils/MH 32.airfoil"), CHANGED_AIRFOIL).unwrap();
    fs::write(old.join("broken.mdl"), "no xml").unwrap();
    let model = r#"<modell><varianten><variante name="V1">
        <ProfilInnen>MH 32</ProfilInnen><ProfilAussen>MH 32</ProfilAussen><Spannweite>1500</Spannweite>
        <Flaechenbelastung>40</Flaechenbelastung><Wurzeltiefe>200</Wurzeltiefe>
        <TiefeRandbogen>120</TiefeRandbogen>
        <Stabilitaetsmass>8</Stabilitaetsmass><Schwerpunkt>0.7</Schwerpunkt>
    </variante></varianten></modell>"#;
    fs::write(old.join("Draft.mdl"), model).unwrap();

    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/airfoils");
    let text = |path: &Path| path.to_str().unwrap().to_owned();
    let airfoils = Airfoils::new(text(&shipped), text(&folder.0.join("own")));
    let target = folder.0.join("new");
    let import = OldLiftoffImport::new(Arc::clone(&airfoils), text(&target));

    let found = ask(
        &import,
        json!({ "command": "choose_old_liftoff", "paths": [old] }),
    );
    assert_eq!(found["models"][0]["name"], "Draft");
    assert_eq!(found["failed"], json!([{ "fileName": "broken.mdl" }]));
    let question = json!({ "command": "find_old_airfoils", "ownVersion": "own version" });
    assert_eq!(
        ask(&import, question),
        json!([{ "name": "MH 32", "isChanged": true }])
    );
    let copy = json!({ "command": "copy_old_liftoff", "models": [0], "withAirfoils": true, "ownVersion": "own version" });
    assert_eq!(ask(&import, copy)["failedModels"], json!([]));
    ask(
        &import,
        json!({ "command": "set_mode_of_copies", "mode": "classic" }),
    );

    let content = fs::read(target.join("Draft.liftoff")).unwrap();
    let inputs = OpenModel::read(&content, airfoils).unwrap().inputs();
    assert_eq!(inputs.calculation_mode, Some(CalculationMode::Classic));
    let airfoil = inputs.variants[0].wing.sections[0].airfoil.as_deref();
    assert_eq!(airfoil, Some("MH 32 (own version)"));
}

#[test]
fn the_airfoil_page_works_without_a_model() {
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/airfoils");
    let airfoils = Airfoils::new(shipped.to_str().unwrap().to_owned(), "none".to_owned());
    let answer = |question: Value| {
        let json =
            Arc::clone(&airfoils).answer_page(&question.to_string(), CalculationMode::Modern);
        serde_json::from_str::<Value>(&json).unwrap()["value"].clone()
    };
    let details = answer(json!({ "command": "airfoil_details", "name": "MH 32", "chordMm": 200 }));
    assert_eq!(details["name"], "MH 32");
    let search = json!({ "command": "search_airfoils", "text": "", "thickness": {} });
    assert!(answer(search)["total"].as_u64().unwrap() > 2000);
}
