use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

struct TestFolder(PathBuf);

impl TestFolder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("liftoff-cli-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn file(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn old_model(name: &str) -> String {
    format!("{REPOSITORY}/src/shared/adapters/tests/legacy_models/{name}.mdl")
}

fn command(arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_liftoff"));
    let airfoils = Path::new(REPOSITORY).join("data/airfoils");
    command.args(arguments).arg("--airfoils").arg(airfoils);
    command
}

fn run(arguments: &[&str]) -> Output {
    command(arguments).output().unwrap()
}

fn json_of(arguments: &[&str]) -> Value {
    let output = run(arguments);
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

/// Sends the messages in one session and returns the answers.
fn session(messages: &[Value]) -> Vec<Value> {
    let mut server = command(&["mcp", "--airfoils", "not/there"]);
    let server = server.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut server = server.spawn().unwrap();
    let mut input = server.stdin.take().unwrap();
    for message in messages {
        writeln!(input, "{message}").unwrap();
    }
    drop(input);
    let output = server.wait_with_output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    text.lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn call(tool: &str, arguments: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": tool, "method": "tools/call",
        "params": { "name": tool, "arguments": arguments } })
}

/// The JSON that a tool gave. Fails if the tool reports an error.
fn content(answer: &Value) -> Value {
    assert_eq!(answer["result"]["isError"], false, "{answer}");
    let text = answer["result"]["content"][0]["text"].as_str().unwrap();
    serde_json::from_str(text).unwrap()
}

fn safe_center_mm(calculation: &Value) -> f64 {
    let stability = &calculation["variants"][0]["stability"];
    stability["centersOfGravityMm"]["safe"].as_f64().unwrap()
}

#[test]
fn an_old_model_gives_the_same_results_as_in_the_app() {
    let folder = TestFolder::new();
    let path = folder.file("ASK 13.liftoff");
    let imported = json_of(&["models", "import", &old_model("ASK 13"), &path, "--json"]);
    assert_eq!(imported["name"], "ASK 13");
    for (mode, expected) in [("classic", 50.3), ("modern", 45.3)] {
        let result = json_of(&["models", "calculate", &path, "--mode", mode, "--json"]);
        let center = safe_center_mm(&result);
        assert!((center - expected).abs() < 0.1, "{mode}: {center}");
    }
}

#[test]
fn an_existing_file_is_replaced_only_on_request() {
    let folder = TestFolder::new();
    let path = folder.file("New.liftoff");
    assert!(run(&["models", "create", "First", &path]).status.success());
    let before = fs::read(&path).unwrap();
    assert_eq!(
        run(&["models", "create", "Second", &path]).status.code(),
        Some(1)
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    let output = run(&["models", "create", "Second", &path, "--overwrite"]);
    assert!(output.status.success());
    assert_ne!(fs::read(&path).unwrap(), before);
}

#[test]
fn a_check_names_problems_and_fails() {
    let output = run(&["models", "check", &old_model("Quasar_backup"), "--json"]);
    assert_eq!(output.status.code(), Some(1));
    let check: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(check["missingAirfoils"], json!(["rg 15"]));
    assert_eq!(check["variants"][0]["problem"]["kind"], "unknownAirfoil");
    assert!(
        run(&["models", "check", &old_model("ASK 13")])
            .status
            .success()
    );
}

#[test]
fn the_name_of_the_file_decides_about_pdf_or_dxf() {
    let folder = TestFolder::new();
    let model = old_model("ASW 15B");
    for (name, start) in [("Plan.pdf", "%PDF-"), ("Plan.dxf", "")] {
        let path = folder.file(name);
        // With two variants, the user has to choose.
        assert_eq!(
            run(&["models", "plan", &model, &path]).status.code(),
            Some(1)
        );
        let output = run(&["models", "plan", &model, &path, "--variant", "1"]);
        assert!(output.status.success(), "{output:?}");
        assert!(fs::read(&path).unwrap().starts_with(start.as_bytes()));
    }
    let path = folder.file("Wrong.pdf");
    let output = run(&[
        "models",
        "plan",
        &model,
        &path,
        "--variant",
        "1",
        "--format",
        "dxf",
    ]);
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_wrong_command_shows_the_usage() {
    let output = run(&["models", "fly"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8(output.stderr).unwrap().contains("Usage:"));
}

#[test]
fn a_command_explains_its_options() {
    let output = run(&["models", "plan", "--help"]);
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("--sheeting-mm") && !help.contains("--reynolds"));
    let wrong = run(&["models", "plan", "a.liftoff", "a.pdf", "--mode", "modern"]);
    assert_eq!(wrong.status.code(), Some(2));
    let error = String::from_utf8(wrong.stderr).unwrap();
    assert!(error.contains("has no option --mode") && error.contains("--sheeting-mm"));
}

#[test]
fn an_assistant_with_the_handshake_designs_and_saves_a_model() {
    let folder = TestFolder::new();
    let path = folder.file("Glider.liftoff");
    let model = |chord: f64| {
        json!({ "name": "Glider", "variants": [{
            "wing": { "sections": [
                { "positionMm": 0, "chordMm": chord, "airfoil": "JX-GT3-100" },
                { "positionMm": 1000, "chordMm": 120, "airfoil": "JX-GT3-100" } ] },
            "design": { "massWithoutWingG": 800, "liftCoefficient": 0.5, "wingLoading": 30 } }] })
    };
    let answers = session(&[
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {} } }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
        call("calculate_model", json!({ "model": model(200.0) })),
        call("save_model", json!({ "path": path, "model": model(200.0) })),
        call("save_model", json!({ "path": path, "model": model(210.0) })),
        call(
            "save_model",
            json!({ "path": path, "model": model(210.0), "overwrite": true }),
        ),
        call("read_model", json!({ "path": path })),
        call("read_model", json!({ "path": "Glider.liftoff" })),
        call("fly_model", json!({})),
    ]);
    assert_eq!(answers.len(), 9);
    assert_eq!(answers[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(answers[1]["result"]["tools"].as_array().unwrap().len(), 8);
    let calculation = content(&answers[2]);
    assert!(safe_center_mm(&calculation) > 0.0);
    assert_eq!(
        calculation["unknownFields"],
        json!(["variants[0].design.wingLoading"])
    );
    assert_eq!(content(&answers[3])["isOk"], true);
    assert_eq!(answers[4]["result"]["isError"], true);
    assert_eq!(content(&answers[5])["isOk"], true);
    let saved = content(&answers[6]);
    assert_eq!(
        saved["variants"][0]["wing"]["sections"][0]["chordMm"],
        210.0
    );
    assert_eq!(answers[7]["result"]["isError"], true);
    assert_eq!(answers[8]["error"]["code"], -32602);
}

#[test]
fn the_wind_tunnel_compares_airfoils() {
    let folder = TestFolder::new();
    let file = folder.file("Own.dat");
    let naca =
        "Own\n1 0\n0.7 0.06\n0.3 0.1\n0.05 0.05\n0 0\n0.05 -0.03\n0.3 -0.04\n0.7 -0.02\n1 0\n";
    fs::write(&file, naca).unwrap();
    let analyze = ["airfoils", "analyze", "MH 32", &file, "--json"];
    let result = json_of(&[&analyze[..], &["--reynolds", "100000,300000"]].concat());
    let airfoils = result["airfoils"].as_array().unwrap();
    assert_eq!(airfoils[1]["name"], "Own");
    let polars = airfoils[0]["polars"].as_array().unwrap();
    let best = |polar: &Value| polar["bestGlide"]["glideRatio"].as_f64().unwrap();
    assert_eq!(polars[1]["reynolds"], 300_000.0);
    assert!(best(&polars[1]) > best(&polars[0]));
    assert!(polars[0]["points"].as_array().unwrap().len() > 10);
    for wrong in [
        ["--reynolds", "0"],
        ["--ncrit", "-1"],
        ["--forced-transition-upper", "60"],
    ] {
        let output = run(&[&analyze[..], &wrong].concat());
        assert_eq!(output.status.code(), Some(1), "{wrong:?}");
    }
    assert_eq!(run(&["airfoils", "analyze"]).status.code(), Some(2));
}

#[test]
fn an_assistant_designs_an_airfoil_and_uses_it_in_a_model() {
    let folder = TestFolder::new();
    let path = folder.file("Own airfoil.liftoff");
    let shipped =
        fs::read(Path::new(REPOSITORY).join("data/airfoils/old-liftoff/MH/MH 32.liftoff")).unwrap();
    let shipped: Value = serde_json::from_slice(&shipped).unwrap();
    let points = shipped["coordinates"].as_array().unwrap().iter();
    let thinner: Vec<Value> = points
        .map(|p| json!([p[0], p[1].as_f64().unwrap() * 0.9]))
        .collect();
    let section =
        |position: f64| json!({ "positionMm": position, "chordMm": 200, "airfoil": "Thin" });
    let model = json!({ "airfoils": { "Thin": { "coordinates": thinner } }, "variants": [{
        "wing": { "sections": [section(0.0), section(1000.0)] },
        "design": { "massWithoutWingG": 800, "liftCoefficient": 0.5 } }] });
    let answers = session(&[
        call(
            "analyze_airfoils",
            json!({ "airfoils": [{ "name": "MH 32" }, { "name": "Thin", "coordinates": thinner }] }),
        ),
        call("save_model", json!({ "path": path, "model": model })),
        call(
            "analyze_airfoils",
            json!({ "airfoils": [{ "name": "A", "path": "A.dat" }] }),
        ),
        call(
            "analyze_airfoils",
            json!({ "airfoils": [{ "name": "No such airfoil" }] }),
        ),
    ]);
    let analysis = content(&answers[0]);
    let thickness = |i: usize| {
        analysis["airfoils"][i]["thicknessPercent"]
            .as_f64()
            .unwrap()
    };
    assert!((thickness(1) / thickness(0) - 0.9).abs() < 0.01);
    assert_eq!(analysis["airfoils"][0]["polars"][0].get("points"), None);
    assert_eq!(content(&answers[1])["isOk"], true);
    let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(
        !saved["airfoils"]["Thin"]["polars"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(answers[2]["result"]["isError"], true);
    assert_eq!(answers[3]["result"]["isError"], true);
}

#[test]
fn an_assistant_without_the_handshake_names_the_version_in_each_request() {
    let request = |id: &str, method: &str, version: &str| {
        json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": { "_meta": {
            "io.modelcontextprotocol/protocolVersion": version,
            "io.modelcontextprotocol/clientCapabilities": {} } } })
    };
    let answers = session(&[
        request("a", "server/discover", "2026-07-28"),
        request("b", "tools/list", "2026-07-28"),
        request("c", "server/discover", "2030-01-01"),
        json!({ "jsonrpc": "2.0", "id": "d", "method": "server/discover" }),
        json!({ "jsonrpc": "2.0", "id": "e", "method": "resources/list" }),
    ]);
    assert_eq!(
        answers[0]["result"]["supportedVersions"],
        json!(["2026-07-28"])
    );
    for answer in &answers[..2] {
        assert_eq!(answer["result"]["resultType"], "complete");
        assert_eq!(answer["result"]["cacheScope"], "public");
    }
    let codes = answers[2..].iter().map(|a| a["error"]["code"].as_i64());
    assert!(codes.eq([-32022, -32602, -32601].map(Some)));
}

#[test]
fn an_assistant_designs_a_v_tail() {
    let folder = TestFolder::new();
    let path = folder.file("V.liftoff");
    let model = |tail: Value| {
        json!({ "model": { "name": "V", "variants": [{
            "wing": { "sections": [
                { "positionMm": 0, "chordMm": 200, "airfoil": "JX-GT3-100" },
                { "positionMm": 1000, "chordMm": 120, "airfoil": "JX-GT3-100" } ] },
            "horizontalTail": { "vTail": tail },
            "design": { "massWithoutWingG": 800, "liftCoefficient": 0.5 } }] } })
    };
    let calculate = |tail| {
        let answers = session(&[call("calculate_model", model(tail))]);
        content(&answers[0])
    };
    let first = calculate(json!({ "openingAngleDegrees": 110 }));
    assert_eq!(first["unknownFields"], json!([]));
    let mut tail = first["variants"][0]["suggestions"]["horizontalTail"].clone();
    tail["openingAngleDegrees"] = json!(110);

    let second = calculate(tail.clone());
    assert!((safe_center_mm(&second) - safe_center_mm(&first)).abs() < 0.1);
    let v_tail = &second["variants"][0]["stability"]["vTail"];
    let area = |name: &str| v_tail[name].as_f64().unwrap();
    let share = area("verticalAreaDm2") / (area("verticalAreaDm2") + area("horizontalAreaDm2"));
    assert!((share - 0.329).abs() < 0.001);

    let mut arguments = model(tail.clone());
    arguments["path"] = json!(path);
    let answers = session(&[
        call("save_model", arguments),
        call("read_model", json!({ "path": path })),
    ]);
    assert_eq!(content(&answers[0])["isOk"], true);
    let saved = &content(&answers[1])["variants"][0]["horizontalTail"]["vTail"];
    assert_eq!(saved["openingAngleDegrees"], 110.0);
    assert_eq!(saved["sections"], tail["sections"]);

    let output = run(&["models", "calculate", &path]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("110°, works as"), "{text}");
    assert!(text.contains("not yet confirmed"), "{text}");
}
