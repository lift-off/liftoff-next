use std::path::{Path, PathBuf};

use liftoff_adapters::legacy::{
    AirfoilNameMatch, CoordinateOrder, ImportError, ImportNote, ImportedModel, find_airfoil_name,
    import_airfoil, import_model,
};
use liftoff_adapters::liftoff_file::{
    AirfoilFile, AirfoilFormat, FORMAT_VERSION, JoinerShape, LiftoffFile, PanelBreak,
    SparConstruction, read, write_airfoil, write_model,
};

fn model_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/legacy_models")
}

fn files_in(folder: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect()
}

fn import(name: &str) -> Result<ImportedModel, ImportError> {
    let content = std::fs::read(model_folder().join(format!("{name}.mdl"))).unwrap();
    import_model(&content, name, |_| None)
}

fn variant_xml(fields: &str) -> String {
    format!(
        "<modell><description/><varianten><variante name=\"A\" beschreibung=\"\">{fields}\
         </variante></varianten></modell>"
    )
}

const BASIC_FIELDS: &str = "<Spannweite>2000</Spannweite><Wurzeltiefe>200</Wurzeltiefe>\
                            <TiefeRandbogen>100</TiefeRandbogen>";

#[test]
fn quasar_e_is_imported_with_all_values() {
    let ImportedModel { file, notes } = import("Quasar E").unwrap();
    let variant = &file.variants[0];

    assert_eq!(
        (file.name.as_str(), variant.name.as_str()),
        ("Quasar E", "CFK")
    );
    let shape = |s: &liftoff_adapters::liftoff_file::Section| {
        (
            s.position_mm,
            s.chord_mm,
            s.sweep_offset_mm,
            s.thickness_percent,
            s.spar_width_mm,
        )
    };
    let wing: Vec<_> = variant.wing.sections.iter().map(shape).collect();
    assert_eq!(
        wing,
        [
            (0.0, 250.0, None, Some(8.71), Some(16.0)),
            (904.0, 230.0, Some(20.0), Some(8.71), None),
            (1650.0, 160.0, Some(90.0), Some(8.0), Some(6.0)),
        ]
    );
    assert_eq!(variant.wing.sections[0].airfoil.as_deref(), Some("MH 32"));

    let tail = variant.horizontal_tail.as_ref().unwrap();
    assert_eq!(tail.distance_from_wing_mm, 920.0);
    assert_eq!(
        shape(&tail.sections[1]),
        (280.0, 120.0, Some(20.0), None, None)
    );

    assert_eq!(variant.design.wing_loading_g_per_dm2, Some(39.0));
    assert_eq!(variant.design.static_margin_percent, Some(17.7));
    assert_eq!(variant.design.lift_coefficient, Some(0.5));
    assert_eq!(variant.design.tail_arm_mm, Some(906.0));
    assert_eq!(
        variant.neutral_point.as_ref().unwrap().min_lift_coefficient,
        Some(0.4)
    );
    let spar = variant.spar.as_ref().unwrap();
    assert_eq!(spar.construction, Some(SparConstruction::Carbon));
    assert_eq!(spar.max_speed_m_per_s, Some(40.0));
    assert_eq!(
        variant.wing_joiner.as_ref().unwrap().shape,
        Some(JoinerShape::Round)
    );

    let simplified = PanelBreak {
        position_mm: 893.0,
        chord_mm: 230.0,
    };
    assert_eq!(
        variant.legacy.as_ref().unwrap().simplified_panel_break,
        Some(simplified)
    );
    assert_eq!(
        notes,
        [
            ImportNote::PanelBreakConflict {
                variant: "CFK".into(),
                simplified
            },
            ImportNote::AirfoilMissing {
                airfoil: "MH 32".into()
            },
        ]
    );
}

#[test]
fn all_old_models_can_be_imported_and_written() {
    let mut variants = 0;
    let mut empty = Vec::new();
    for path in files_in(&model_folder()) {
        let name = path.file_stem().unwrap().to_str().unwrap();
        match import(name) {
            Ok(ImportedModel { file, .. }) => {
                variants += file.variants.len();
                let text = write_model(&file).unwrap();
                assert_eq!(
                    read(text.as_bytes()).unwrap(),
                    LiftoffFile::Model(Box::new(file))
                );
            }
            Err(ImportError::NoUsableVariant) => empty.push(name.to_owned()),
            Err(e) => panic!("{name}: {e}"),
        }
    }
    empty.sort();
    assert_eq!(empty, ["Pik 20c", "TestMarc"]);
    assert_eq!(variants, 26);
}

#[test]
fn a_panel_break_outside_the_tip_is_kept_and_reported() {
    let ImportedModel { file, notes } = import("Nimbus4_neu").unwrap();
    assert_eq!(file.variants[0].wing.sections[5].position_mm, 3001.0);
    assert!(notes.contains(&ImportNote::PanelBreakOutOfOrder {
        variant: "Nimbus4_neu_V1".into(),
        position_mm: 3001.0,
    }));
}

#[test]
fn ids_depend_only_on_the_content() {
    let first = import("Smash").unwrap().file;
    let second = import("Smash").unwrap().file;
    let other = import("Quasar").unwrap().file;
    assert_eq!(first.id, second.id);
    assert_eq!(first.variants[0].id, second.variants[0].id);
    assert_ne!(first.id, other.id);
}

#[test]
fn without_a_simplified_break_the_classic_mode_gets_the_old_replacement() {
    let xml = variant_xml(&format!(
        "{BASIC_FIELDS}<Details><Flaeche><Knicke><Knick><Abstand>600</Abstand>\
         <Fluegeltiefe>180</Fluegeltiefe></Knick></Knicke></Flaeche></Details>"
    ));
    let file = import_model(xml.as_bytes(), "A", |_| None).unwrap().file;
    let legacy = file.variants[0].legacy.as_ref().unwrap();
    let expected = PanelBreak {
        position_mm: 500.0,
        chord_mm: 150.0,
    };
    assert_eq!(legacy.simplified_panel_break, Some(expected));
}

#[test]
fn a_break_from_the_basic_data_has_no_sweep() {
    let fields = "<LageTrapezstoss>600</LageTrapezstoss><TiefeTrapezstoss>180</TiefeTrapezstoss>";
    let xml = variant_xml(&format!("{BASIC_FIELDS}{fields}"));
    let ImportedModel { file, notes } = import_model(xml.as_bytes(), "A", |_| None).unwrap();
    let sections = &file.variants[0].wing.sections;
    assert_eq!(sections.len(), 3);
    assert!(sections.iter().all(|s| s.sweep_offset_mm.is_none()));
    assert_eq!(file.variants[0].legacy, None);
    assert_eq!(notes, []);
}

#[test]
fn files_in_windows_1252_keep_their_umlauts() {
    let xml = variant_xml(BASIC_FIELDS).replace("name=\"A\"", "name=\"Fl\u{fc}gel\"");
    let content: Vec<u8> = xml
        .chars()
        .map(|c| u8::try_from(u32::from(c)).unwrap())
        .collect();
    let file = import_model(&content, "A", |_| None).unwrap().file;
    assert_eq!(file.variants[0].name, "Flügel");
}

#[test]
fn wrong_files_and_numbers_are_rejected() {
    let import = |xml: &str| import_model(xml.as_bytes(), "A", |_| None).unwrap_err();
    assert!(matches!(import("no xml"), ImportError::Xml(_)));
    assert_eq!(
        import("<airfoil/>"),
        ImportError::WrongFileType { expected: "modell" }
    );
    let xml = variant_xml(BASIC_FIELDS).replace("2000", "zwei");
    let expected = ImportError::InvalidNumber {
        field: "Spannweite".into(),
        text: "zwei".into(),
    };
    assert_eq!(import(&xml), expected);
}

/// A thin airfoil in percent, both sides from the leading to the trailing edge.
const SIDES: [[(f64, f64); 6]; 2] = [
    [
        (0.0, 0.0),
        (10.0, 4.7),
        (30.0, 6.0),
        (50.0, 5.3),
        (75.0, 3.2),
        (100.0, 0.0),
    ],
    [
        (0.0, 0.0),
        (10.0, -4.7),
        (30.0, -6.0),
        (50.0, -5.3),
        (75.0, -3.2),
        (100.0, 0.0),
    ],
];

fn airfoil_xml(points: impl Iterator<Item = (f64, f64)>) -> String {
    let points: String = points
        .map(|(x, y)| format!("<point x=\"{x}\" y=\"{y}\"/>"))
        .collect();
    format!(
        "<airfoil version=\"1.0\" description=\"Test\"><coordinates>{points}</coordinates><polar>\
         <calculation name=\"default\"><re_set value=\"100000\"><value cl=\"0.5\" cd=\"0.0151\"/>\
         </re_set></calculation></polar></airfoil>"
    )
}

#[test]
fn an_airfoil_becomes_one_line_around_the_leading_edge() {
    let [upper, lower] = SIDES;
    let xml = airfoil_xml(upper.into_iter().chain(lower));
    let imported = import_airfoil(xml.as_bytes()).unwrap();

    assert_eq!(imported.order, CoordinateOrder::Usual);
    let coordinates = &imported.airfoil.coordinates;
    assert_eq!(coordinates.len(), 11);
    assert_eq!(coordinates[..2], [[1.0, 0.0], [0.75, 0.032]]);
    assert_eq!(coordinates[5..7], [[0.0, 0.0], [0.1, -0.047]]);
    assert_eq!(imported.airfoil.polars[0].reynolds, 100_000.0);
    assert_eq!(imported.airfoil.polars[0].points, [[0.5, 0.0151]]);
}

#[test]
fn other_point_orders_give_the_same_outline() {
    let [upper, lower] = SIDES;
    let usual = import_airfoil(airfoil_xml(upper.into_iter().chain(lower)).as_bytes()).unwrap();
    let one_line = airfoil_xml(upper.into_iter().rev().chain(lower.into_iter().skip(1)));
    let lower_first = airfoil_xml(lower.into_iter().chain(upper));
    for xml in [one_line, lower_first] {
        let imported = import_airfoil(xml.as_bytes()).unwrap();
        assert_eq!(imported.order, CoordinateOrder::Sorted);
        assert_eq!(imported.airfoil.coordinates, usual.airfoil.coordinates);
    }
}

#[test]
fn an_airfoil_without_a_nose_is_unclear() {
    let [upper, lower] = SIDES;
    let xml = airfoil_xml(upper.into_iter().skip(1).chain(lower.into_iter().skip(1)));
    assert_eq!(
        import_airfoil(xml.as_bytes()).unwrap().order,
        CoordinateOrder::Unclear
    );
}

#[test]
fn airfoil_names_are_found_or_suggested() {
    let available = ["S3021-095-84", "S3021", "S4083 (8%)", "RG 15", "MH 32"];
    let find = |name| find_airfoil_name(name, &available);
    assert_eq!(find("mh 32"), AirfoilNameMatch::Found("MH 32"));
    assert_eq!(
        find("S 3021"),
        AirfoilNameMatch::Similar(vec!["S3021", "S3021-095-84"])
    );
    assert_eq!(
        find("S 4083"),
        AirfoilNameMatch::Similar(vec!["S4083 (8%)"])
    );
    assert_eq!(find("S 302"), AirfoilNameMatch::Similar(vec![]));
}

/// The old airfoils are not in this repository, because many have no clear license.
#[test]
#[ignore = "needs LIFTOFF_LEGACY_AIRFOILS, the folder src/airfoils of lift-off/liftoff"]
fn all_old_airfoils_can_be_imported_and_written() {
    let folder = std::env::var("LIFTOFF_LEGACY_AIRFOILS").expect("LIFTOFF_LEGACY_AIRFOILS is set");
    let mut orders = [0; 3];
    for path in files_in(Path::new(&folder)) {
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        let imported = import_airfoil(&std::fs::read(&path).unwrap()).unwrap();
        orders[imported.order as usize] += 1;
        let file = AirfoilFile {
            format: AirfoilFormat::LiftoffAirfoil,
            format_version: FORMAT_VERSION,
            name,
            airfoil: imported.airfoil,
        };
        let text = write_airfoil(&file).unwrap();
        assert_eq!(read(text.as_bytes()).unwrap(), LiftoffFile::Airfoil(file));
    }
    assert_eq!(orders, [2191, 13, 38], "usual, sorted, unclear");
}
