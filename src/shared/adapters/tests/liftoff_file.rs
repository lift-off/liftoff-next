use liftoff_adapters::liftoff_file::{
    HorizontalTail, LiftoffFile, ModelFile, ReadError, UnknownFields, ValidationError, Variant,
    WriteError, read, write_airfoil, write_model,
};
use liftoff_core::model::Section;
use liftoff_core::units::{Degrees, Millimeters};

const MODEL: &str = r#"{
  "format": "liftoff-model",
  "formatVersion": 1,
  "id": "fe1f668a-439e-5f35-9157-1cc9d7f7895c",
  "name": "Möwe",
  "variants": [
    {
      "id": "9dff402b-015f-5b37-ba99-0f1b160d9a72",
      "name": "Standard",
      "wing": {
        "sections": [
          { "positionMm": 0, "chordMm": 185.5, "airfoil": "NACA 0012", "dihedralDegrees": 2 },
          { "positionMm": 900, "chordMm": 120, "sweepOffsetMm": 65 }
        ]
      },
      "design": { "wingLoadingGPerDm2": 23, "tailArmMm": 680 },
      "fuselage": { "lengthMm": 1100 }
    }
  ],
  "airfoils": {
    "NACA 0012": {
      "coordinates": [
        [1, 0], [0.75, 0.0316], [0.5, 0.0529], [0.25, 0.0594], [0.1, 0.0468], [0, 0],
        [0.1, -0.0468], [0.25, -0.0594], [0.5, -0.0529], [0.75, -0.0316], [1, 0]
      ],
      "polars": [
        {
          "reynolds": 100000,
          "points": [
            [0, 0.0123], [0.5, 0.0151]
          ]
        }
      ]
    }
  },
  "color": "red"
}
"#;

fn read_model(text: &str) -> ModelFile {
    match read(text.as_bytes()) {
        Ok(LiftoffFile::Model(file)) => *file,
        other => panic!("expected a model, got {other:?}"),
    }
}

fn read_error(text: &str) -> ReadError {
    read(text.as_bytes()).expect_err("the file should be rejected")
}

#[test]
fn a_model_is_written_back_unchanged() {
    assert_eq!(write_model(&read_model(MODEL)).unwrap(), MODEL);
}

#[test]
fn values_from_the_test_flight_are_kept() {
    let design = r#""design": { "wingLoadingGPerDm2": 23, "tailArmMm": 680"#;
    let with_values = format!(r#"{design}, "centerOfGravityMm": 88.5, "decalageDegrees": -0.5"#);
    let text = MODEL.replace(design, &with_values);
    let mut file = read_model(&text);
    let variant = file.variants[0].to_domain();
    assert_eq!(variant.design.center_of_gravity_mm, Some(Millimeters(88.5)));
    assert_eq!(variant.design.decalage_degrees, Some(Degrees(-0.5)));
    file.variants[0].update(&variant);
    assert_eq!(write_model(&file).unwrap(), text);

    let too_large = text.replace("\"decalageDegrees\": -0.5", "\"decalageDegrees\": 1e999");
    assert!(read(too_large.as_bytes()).is_err());
}

#[test]
fn the_laid_rovings_are_kept() {
    let fuselage = r#""fuselage": { "lengthMm": 1100 }"#;
    let build = r#""sparBuild": {
        "confirmedCuts": [
          { "lengthMm": 900, "count": 2 }
        ],
        "leftUpperLaidMm": [900]
      },
      "#;
    let text = MODEL.replace(fuselage, &format!("{build}{fuselage}"));
    let mut file = read_model(&text);
    assert_eq!(
        file.variants[0]
            .spar_build
            .as_ref()
            .unwrap()
            .left_upper_laid_mm,
        [900.0]
    );
    let variant = file.variants[0].to_domain();
    file.variants[0].update(&variant);
    assert_eq!(read_model(&write_model(&file).unwrap()), file);

    let negative = text.replace("[900]", "[-900]");
    assert!(matches!(read_error(&negative), ReadError::Invalid(_)));
}

#[test]
fn a_byte_order_mark_is_accepted() {
    assert_eq!(read_model(&format!("\u{feff}{MODEL}")), read_model(MODEL));
}

#[test]
fn a_change_in_the_core_keeps_id_and_unknown_fields() {
    let mut file = read_model(MODEL);
    let mut variant = file.variants[0].to_domain();
    variant.wing.sections[0].chord_mm = Millimeters(200.0);
    variant.wing.sections.insert(
        1,
        Section {
            position_mm: Millimeters(450.0),
            chord_mm: Millimeters(170.0),
            ..Section::default()
        },
    );
    file.variants[0].update(&variant);

    let text = write_model(&file).unwrap();
    assert!(text.contains(
        r#"{ "positionMm": 0, "chordMm": 200, "airfoil": "NACA 0012", "dihedralDegrees": 2 }"#
    ));
    assert!(text.contains(r#""fuselage": { "lengthMm": 1100 }"#));
    assert!(text.contains("9dff402b-015f-5b37-ba99-0f1b160d9a72"));
    assert_eq!(read_model(&text).to_domain().variants[0], variant);
}

#[test]
fn a_new_model_can_be_written_and_read() {
    let source = read_model(MODEL).to_domain();
    let mut file = ModelFile::new("fe1f668a-439e-5f35-9157-1cc9d7f7895c".into(), "Neu".into());
    assert!(matches!(write_model(&file), Err(WriteError::Invalid(_))));

    let id = "9dff402b-015f-5b37-ba99-0f1b160d9a72";
    file.variants
        .push(Variant::new(id.into(), &source.variants[0]));
    let text = write_model(&file).unwrap();
    assert_eq!(read_model(&text).to_domain().variants, source.variants);
}

#[test]
fn a_newer_version_is_read_only() {
    let text = MODEL.replace("\"formatVersion\": 1", "\"formatVersion\": 3");
    let file = read(text.as_bytes()).unwrap();
    assert!(file.is_read_only());
    assert_eq!(
        write_model(&read_model(&text)),
        Err(WriteError::NewerVersion(3))
    );
}

#[test]
fn a_newer_version_that_cannot_be_read_says_so() {
    let text = MODEL
        .replace("\"formatVersion\": 1", "\"formatVersion\": 3")
        .replace("\"sections\"", "\"stations\"");
    assert!(matches!(read_error(&text), ReadError::NewerVersion(3)));
}

/// The fields of a horizontal tail that Liftoff 0.9 to 0.12 needs. Without them it refuses the file.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
struct OldTail {
    distance_from_wing_mm: f64,
    sections: Vec<serde_json::Value>,
}

#[test]
fn a_v_tail_needs_a_newer_liftoff() {
    let mut file = read_model(MODEL);
    let before = write_model(&file).unwrap();
    assert!(before.contains("\"formatVersion\": 1"));
    for has_shape in [true, false] {
        file.variants[0].v_tail_opening_angle_degrees = Some(110.0);
        file.variants[0].horizontal_tail = has_shape.then(|| HorizontalTail {
            distance_from_wing_mm: 700.0,
            sections: file.variants[0].wing.sections.clone(),
            unknown: UnknownFields::from_iter([("color".to_owned(), "red".into())]),
        });
        let text = write_model(&file).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["formatVersion"], 2);
        let tail = &value["variants"][0]["horizontalTail"];
        assert_eq!(tail["vTail"]["openingAngleDegrees"], 110);
        assert!(serde_json::from_value::<OldTail>(tail.clone()).is_err());

        let again = read_model(&text);
        assert_eq!(again.variants, file.variants);
        assert!(!read(text.as_bytes()).unwrap().is_read_only());
        assert_eq!(write_model(&again).unwrap(), text);
    }
    file.variants[0].v_tail_opening_angle_degrees = None;
    file.variants[0].horizontal_tail = read_model(MODEL).variants[0].horizontal_tail.clone();
    assert_eq!(write_model(&file).unwrap(), before);

    file.variants[0].v_tail_opening_angle_degrees = Some(35.0);
    assert!(matches!(write_model(&file), Err(WriteError::Invalid(_))));
}

#[test]
fn an_invalid_value_is_reported_with_its_place() {
    let cases = [
        (
            "\"chordMm\": 120",
            "\"chordMm\": 0",
            "variants[0].wing.sections[1].chordMm",
        ),
        (
            "\"positionMm\": 900",
            "\"positionMm\": -5",
            "variants[0].wing.sections[1].positionMm",
        ),
        (
            "\"tailArmMm\": 680",
            "\"tailArmMm\": -1",
            "variants[0].design.tailArmMm",
        ),
        (
            "\"reynolds\": 100000",
            "\"reynolds\": 0",
            "airfoils[\"NACA 0012\"].polars[0].reynolds",
        ),
        ("fe1f668a-", "fe1f668a+", "id"),
    ];
    for (from, to, expected) in cases {
        match read_error(&MODEL.replace(from, to)) {
            ReadError::Invalid(ValidationError { path, .. }) => assert_eq!(path, expected),
            other => panic!("{to}: {other}"),
        }
    }
}

#[test]
fn damaged_and_foreign_files_are_rejected() {
    for length in 0..MODEL.trim_end().len() {
        assert!(
            read(&MODEL.as_bytes()[..length]).is_err(),
            "cut at {length}"
        );
    }
    let foreign = r#"{ "format": "other", "formatVersion": 1 }"#;
    assert!(matches!(read_error(foreign), ReadError::UnknownFormat(_)));
    assert!(matches!(
        read_error(&"[".repeat(100_000)),
        ReadError::Json(_)
    ));
}

#[test]
fn airfoils_of_the_library_are_written_back_with_the_same_values() {
    let library = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../data/airfoils/jx");
    let mut count = 0;
    for family in std::fs::read_dir(library)
        .unwrap()
        .map(|e| e.unwrap().path())
    {
        if !family.is_dir() {
            continue;
        }
        for path in std::fs::read_dir(family)
            .unwrap()
            .map(|e| e.unwrap().path())
        {
            let Ok(LiftoffFile::Airfoil(file)) = read(&std::fs::read(&path).unwrap()) else {
                panic!("{} is not an airfoil", path.display());
            };
            let text = write_airfoil(&file).unwrap();
            assert_eq!(read(text.as_bytes()).unwrap(), LiftoffFile::Airfoil(file));
            count += 1;
        }
    }
    assert_eq!(count, 62);
}
