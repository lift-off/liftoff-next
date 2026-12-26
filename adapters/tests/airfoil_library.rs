use std::fs;
use std::path::{Path, PathBuf};

use liftoff_adapters::airfoil_library::{AirfoilLibrary, LoadError, import_legacy_folder};
use liftoff_adapters::legacy::{AirfoilNameMatch, ImportNote, import_model};
use liftoff_core::airfoil_characteristics::AirfoilCharacteristics;
use liftoff_core::model::CalculationMode;

fn shipped_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/airfoils")
}

fn shipped() -> AirfoilLibrary {
    AirfoilLibrary::open(&[&shipped_folder()]).unwrap()
}

/// An empty folder that no other test uses.
fn empty_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn old_airfoil(top_percent: f64) -> String {
    let side = |y: f64| {
        [
            (0, 0.0),
            (10, 0.7),
            (30, 1.0),
            (50, 0.9),
            (75, 0.5),
            (100, 0.0),
        ]
        .map(|(x, part)| format!("<point x=\"{x}\" y=\"{}\"/>", part * y))
        .concat()
    };
    format!(
        "<airfoil description=\"Own\"><coordinates>{}{}</coordinates></airfoil>",
        side(top_percent),
        side(-4.0)
    )
}

#[test]
fn all_shipped_airfoils_can_be_read() {
    let library = shipped();
    assert!(library.unreadable().is_empty());
    assert_eq!(library.entries().len(), 62 + 2242);
    let unclear = library.entries().iter().filter(|e| e.outline_unclear);
    assert_eq!(unclear.count(), 38);
    let mut unusable = Vec::new();
    for entry in library.entries() {
        let airfoil = library.load(&entry.name).unwrap();
        for mode in [CalculationMode::Classic, CalculationMode::Modern] {
            if let Err(e) = AirfoilCharacteristics::new(&airfoil.to_domain(), mode) {
                assert!(entry.outline_unclear, "{}: {e:?}", entry.name);
                unusable.push(entry.name.as_str());
            }
        }
    }
    unusable.dedup();
    assert_eq!(unusable, ["Rs001t", "Rs004at"]);
}

#[test]
fn old_models_find_their_airfoils_or_get_suggestions() {
    let library = shipped();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/legacy_models");
    let mut missing = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let content = fs::read(entry.unwrap().path()).unwrap();
        let Ok(model) = import_model(&content, "A", |name| library.load(name).ok()) else {
            continue;
        };
        missing.extend(model.notes.into_iter().filter_map(|note| match note {
            ImportNote::AirfoilMissing { airfoil } => Some(airfoil),
            _ => None,
        }));
    }
    missing.sort();
    missing.dedup();
    assert_eq!(
        missing,
        ["E 193", "E 203", "S 3021", "S 4083", "SD 7037", "rg 15"]
    );
    for name in &missing {
        match library.find(name) {
            AirfoilNameMatch::Similar(names) => assert!(!names.is_empty(), "{name}"),
            AirfoilNameMatch::Found(_) => panic!("{name} is not missing"),
        }
    }
}

#[test]
fn search_ignores_spaces_and_punctuation() {
    let library = shipped();
    let names = |text| -> Vec<&str> {
        let found = library.search(text);
        found.iter().map(|e| e.name.as_str()).collect()
    };
    assert_eq!(names("hq w 2.5 12"), ["HQ-W-2.5-12"]);
    assert_eq!(names("sd7037"), ["SD7037"]);
    assert_eq!(names("MH 32")[0], "MH 32");
    assert!(names("supergee drela").contains(&"AG13 New SuperGee DLG by Mark Drela"));
    assert_eq!(names("").len(), library.entries().len());
    assert!(names("no such airfoil").is_empty());
}

#[test]
fn similar_names_replace_a_search_without_a_match() {
    let library = shipped();
    assert!(library.search("S 4089").is_empty());
    let similar = library.similar("S 4089");
    assert!(similar.iter().any(|e| e.name == "S4083 (8%)"));
    assert!(similar.iter().all(|e| e.name.starts_with("S408")));
    assert!(library.similar("???").is_empty());
}

#[test]
fn own_airfoils_are_imported_next_to_the_shipped_ones() {
    let source = empty_folder("own_source");
    let own = empty_folder("own_library").join("airfoils");
    fs::write(source.join("Own.airfoil"), old_airfoil(8.0)).unwrap();
    fs::write(source.join("MH 32.airfoil"), old_airfoil(8.0)).unwrap();
    fs::write(source.join("Broken.airfoil"), "no xml").unwrap();
    fs::write(source.join("notes.txt"), "").unwrap();

    let report = import_legacy_folder(&source, &shipped(), &own).unwrap();
    assert_eq!(report.imported, ["Own"]);
    assert_eq!(report.name_taken, ["MH 32"]);
    assert_eq!(report.failed.len(), 1);

    let library = AirfoilLibrary::open(&[&shipped_folder(), &own]).unwrap();
    assert_eq!(library.find("own"), AirfoilNameMatch::Found("Own"));
    assert_eq!(
        library.load("Own").unwrap().description.as_deref(),
        Some("Own")
    );

    let again = import_legacy_folder(&source, &library, &own).unwrap();
    assert!(again.imported.is_empty());
    assert_eq!(again.already_there, ["Own"]);
}

#[test]
fn the_airfoil_of_the_user_wins() {
    let own = empty_folder("own_wins");
    let source = empty_folder("own_wins_source");
    fs::write(source.join("MH 32.airfoil"), old_airfoil(8.0)).unwrap();
    import_legacy_folder(&source, &AirfoilLibrary::default(), &own).unwrap();
    let library = AirfoilLibrary::open(&[&shipped_folder(), &own]).unwrap();
    assert_eq!(
        library.load("MH 32").unwrap().description.as_deref(),
        Some("Own")
    );
    assert_eq!(library.entries().len(), shipped().entries().len());
}

#[test]
fn missing_folders_and_other_files_do_no_harm() {
    let folder = empty_folder("other_files");
    assert!(
        AirfoilLibrary::open(&[&folder.join("missing")])
            .unwrap()
            .entries()
            .is_empty()
    );
    assert!(import_legacy_folder(&folder.join("missing"), &shipped(), &folder).is_err());

    fs::write(folder.join("damaged.liftoff"), "{").unwrap();
    let library = AirfoilLibrary::open(&[&folder]).unwrap();
    assert_eq!(library.unreadable(), [folder.join("damaged.liftoff")]);
    assert!(matches!(library.load("damaged"), Err(LoadError::NotFound)));
}
