use std::fs;
use std::path::{Path, PathBuf};

use liftoff_adapters::airfoil_library::{
    AirfoilLibrary, LoadError, import_files, import_folder, import_own_versions, own_airfoils,
};
use liftoff_adapters::legacy::{AirfoilNameMatch, ImportNote, import_model};
use liftoff_core::airfoil_characteristics::AirfoilCharacteristics;
use liftoff_core::model::CalculationMode;

fn shipped_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/airfoils")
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

/// The Finder writes accents in another form. For macOS the installed app is then damaged.
#[test]
fn shipped_files_have_ascii_names() {
    let mut folders = vec![shipped_folder()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            assert!(path.to_str().unwrap().is_ascii(), "{}", path.display());
            if path.is_dir() {
                folders.push(path);
            }
        }
    }
}

#[test]
fn all_shipped_airfoils_can_be_read() {
    let library = shipped();
    assert!(library.unreadable().is_empty());
    assert_eq!(library.entries().len(), 62 + 10 + 2242);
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

    let report = import_folder(&source, &shipped(), &own).unwrap();
    assert_eq!(report.imported, ["Own"]);
    assert_eq!(report.name_taken, ["MH 32"]);
    assert_eq!(report.failed.len(), 1);

    let library = AirfoilLibrary::open(&[&shipped_folder(), &own]).unwrap();
    assert_eq!(library.find("own"), AirfoilNameMatch::Found("Own"));
    assert_eq!(
        library.load("Own").unwrap().description.as_deref(),
        Some("Own")
    );

    let again = import_folder(&source, &library, &own).unwrap();
    assert!(again.imported.is_empty());
    assert_eq!(again.already_there, ["Own"]);
}

#[test]
fn a_changed_airfoil_can_come_as_an_own_version() {
    let source = empty_folder("versions_source");
    let own = empty_folder("versions_library");
    let open = || AirfoilLibrary::open(&[&shipped_folder(), &own]).unwrap();
    let paths = ["MH 32.airfoil", "Own.airfoil"].map(|name| source.join(name));
    let import = || import_own_versions(&paths, &open(), &own, "own version").unwrap();
    let found = || {
        let found = own_airfoils(&paths, &open(), "own version").into_iter();
        found.map(|a| (a.name, a.is_changed)).collect::<Vec<_>>()
    };
    fs::write(source.join("MH 32.airfoil"), old_airfoil(8.0)).unwrap();
    fs::write(source.join("Own.airfoil"), old_airfoil(8.0)).unwrap();
    let both = [("MH 32".to_owned(), true), ("Own".to_owned(), false)];
    assert_eq!(found(), both);

    let report = import();
    assert_eq!(report.imported, ["MH 32 (own version)", "Own"]);
    assert_eq!(report.renamed[0].from, "MH 32");
    assert_eq!(report.renamed[0].to, "MH 32 (own version)");
    assert_eq!(open().load("MH 32").unwrap().description, None);

    assert!(found().is_empty());
    let again = import();
    assert!(again.imported.is_empty());
    assert_eq!(again.renamed, report.renamed);

    fs::write(source.join("MH 32.airfoil"), old_airfoil(9.0)).unwrap();
    assert_eq!(import().imported, ["MH 32 (own version 2)"]);
}

#[test]
fn the_airfoil_of_the_user_wins() {
    let own = empty_folder("own_wins");
    let source = empty_folder("own_wins_source");
    fs::write(source.join("MH 32.airfoil"), old_airfoil(8.0)).unwrap();
    import_folder(&source, &AirfoilLibrary::default(), &own).unwrap();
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
    assert!(import_folder(&folder.join("missing"), &shipped(), &folder).is_err());

    fs::write(folder.join("damaged.liftoff"), "{").unwrap();
    let library = AirfoilLibrary::open(&[&folder]).unwrap();
    assert_eq!(library.unreadable(), [folder.join("damaged.liftoff")]);
    assert!(matches!(library.load("damaged"), Err(LoadError::NotFound)));
}

#[test]
fn dat_files_are_imported_and_get_polars_later() {
    let source = empty_folder("dat_source");
    let own = empty_folder("dat_library");
    let dat = "My airfoil\n1 0\n.75 .04\n.5 .07\n.25 .08\n.05 .04\n0 0\n.05 -.02\n.25 -.03\n.5 -.02\n.75 -.01\n1 0\n";
    fs::write(source.join("mine.dat"), dat).unwrap();
    let report = import_folder(&source, &shipped(), &own).unwrap();
    assert_eq!(report.imported, ["My airfoil"]);

    let mut library = AirfoilLibrary::open(&[&shipped_folder(), &own]).unwrap();
    let mut airfoil = library.load("My airfoil").unwrap();
    airfoil.polars = shipped().load("MH 32").unwrap().polars;
    library.save(&own, "My airfoil", airfoil.clone()).unwrap();
    assert_eq!(library.load("My airfoil").unwrap(), airfoil);
    assert_eq!(fs::read_dir(&own).unwrap().count(), 1);

    // Another airfoil with the same first line gets the name of its file.
    fs::write(source.join("other.dat"), dat.replace(".08", ".09")).unwrap();
    let again = import_folder(&source, &library, &own).unwrap();
    assert_eq!(again.already_there, ["My airfoil"]);
    assert_eq!(again.imported, ["other"]);
}

#[test]
fn a_dat_file_can_end_in_txt() {
    let source = empty_folder("txt_source").join("own.dat.txt");
    let own = empty_folder("txt_library");
    fs::write(
        &source,
        "Own 1\n1 0\n.75 .04\n.5 .07\n.25 .08\n.05 .04\n0 0\n.05 -.02\n.25 -.03\n.5 -.02\n.75 -.01\n1 0\n",
    )
    .unwrap();

    let report = import_files(&[source], &shipped(), &own).unwrap();
    assert_eq!(report.imported, ["Own 1"]);
}

#[test]
fn a_changed_shipped_airfoil_becomes_an_own_one() {
    let own = empty_folder("changed_library");
    let mut library = AirfoilLibrary::open(&[&shipped_folder(), &own]).unwrap();
    let count = library.entries().len();
    let mut airfoil = library.load("MH 32").unwrap();
    airfoil.description = Some("Changed".to_owned());
    library.save(&own, "MH 32", airfoil).unwrap();
    assert_eq!(library.entries().len(), count);
    let entry = library.search("MH 32")[0];
    assert!(entry.is_in(&own));
    assert!((entry.thickness_percent.unwrap() - 8.7).abs() < 0.05);
    assert_eq!(shipped().load("MH 32").unwrap().description, None);
}
