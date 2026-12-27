use std::fs;
use std::path::Path;

use liftoff_adapters::airfoil_library::{AirfoilLibrary, export_airfoil, import_folder};
use liftoff_adapters::dat::import_dat;
use liftoff_adapters::legacy::{ImportError, import_koo, import_pef, import_plr};

const KOO: &[u8] = b"H\x81gel 9,11\r\n0,0\r\n10,5.5\r\n30,8\r\n50,7\r\n75,4\r\n100,0\r\n0,0\r\n10,-2\r\n30,-3\r\n75,-1\r\n100,0\r\n";
const PLR: &str =
    "0.1 0.4\r\n100000 200000\r\n; comment\r\n0.012  0.010\r\n0.011 0.009\r\n0.012 0\r\n0.014\r\n";
const PEF: &str = "[General]\nVersion=1\n[Set1]\nOrigin=XFOIL\nDescription1=Thin\nDescription2=and fast\nNumberPolars=2\n\
    [Set1-Polar1]\nRe-Nr=100000\nNumberPoints=2\nValue01=0.1 0.012\nValue02=0.5\t0.010\n\
    [Set1-Polar2]\nRe-Nr=200000\nNumberPoints=1\nValue01=2.0 0.4 0.009 -0.05\n";

#[test]
fn koo_files_give_the_outline_in_the_usual_order() {
    let read = import_koo(KOO).unwrap();
    assert_eq!(read.name.as_deref(), Some("Hügel 9"));
    let points = &read.airfoil.coordinates;
    assert_eq!(points.len(), 10);
    assert_eq!((points[0], points[5]), ([1.0, 0.0], [0.0, 0.0]));
    assert_eq!((points[4], points[6]), ([0.1, 0.055], [0.1, -0.02]));
    assert!(!read.airfoil.outline_unclear);

    let spaces = String::from_utf8_lossy(KOO).replace(",", " ");
    let spaces = spaces.replacen(" 11\r", ",11\r", 1);
    let read = import_koo(spaces.as_bytes()).unwrap();
    assert_eq!(&read.airfoil.coordinates, points);
    assert_eq!(import_koo(b"").unwrap_err(), ImportError::NoOutline);
}

#[test]
fn exported_outlines_can_be_read_again() {
    let read = import_koo(KOO).unwrap();
    let koo = export_airfoil(Path::new("a.KOO"), "Hügel 9", &read.airfoil);
    assert!(koo.starts_with(b"H\x81gel 9,11\r\n0.0000,0.0000\r\n10.0000,5.5000\r\n"));
    assert_eq!(import_koo(&koo).unwrap(), read);

    let dat = export_airfoil(Path::new("a.dat"), "Hügel 9", &read.airfoil);
    let again = import_dat(&dat).unwrap();
    assert_eq!(again.name, read.name);
    assert_eq!(again.airfoil.coordinates, read.airfoil.coordinates);
}

#[test]
fn plr_files_leave_out_missing_values() {
    let polars = import_plr(PLR.as_bytes()).unwrap();
    assert_eq!(polars[0].reynolds, 100_000.0);
    assert_eq!(
        polars[0].points,
        [[0.1, 0.012], [0.2, 0.011], [0.3, 0.012], [0.4, 0.014]]
    );
    assert_eq!(polars[1].points, [[0.1, 0.01], [0.2, 0.009]]);
    assert_eq!(import_plr(b"").unwrap_err(), ImportError::NoPolars);
}

#[test]
fn pef_files_have_a_description_and_two_kinds_of_points() {
    let (description, polars) = import_pef(PEF.as_bytes()).unwrap();
    assert_eq!(description.as_deref(), Some("Thin and fast"));
    assert_eq!(polars[0].points, [[0.1, 0.012], [0.5, 0.01]]);
    assert_eq!(
        (polars[1].reynolds, &polars[1].points[..]),
        (200_000.0, &[[0.4, 0.009]][..])
    );
    assert_eq!(import_pef(b"[A]\nB=1").unwrap_err(), ImportError::NoPolars);
}

#[test]
fn a_koo_file_brings_the_polars_next_to_it() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("koo_source");
    let own = Path::new(env!("CARGO_TARGET_TMPDIR")).join("koo_library");
    for folder in [&folder, &own] {
        let _ = fs::remove_dir_all(folder);
        fs::create_dir_all(folder).unwrap();
    }
    fs::write(folder.join("Mine.koo"), KOO).unwrap();
    fs::write(folder.join("Mine.PLR"), PLR).unwrap();
    fs::write(folder.join("Other.koo"), KOO).unwrap();
    fs::write(folder.join("Other.plr"), PLR).unwrap();
    fs::write(folder.join("Other.pef"), PEF).unwrap();
    let report = import_folder(&folder, &AirfoilLibrary::default(), &own).unwrap();
    assert_eq!(report.imported, ["Mine", "Other"]);

    let library = AirfoilLibrary::open(&[&own]).unwrap();
    assert_eq!(library.load("Mine").unwrap().polars[0].points.len(), 4);
    let other = library.load("Other").unwrap();
    assert_eq!(other.polars[0].points.len(), 2);
    assert_eq!(other.description.as_deref(), Some("Thin and fast"));

    assert!(!library.is_free(&own, "mine") && library.is_free(&own, "Mine 2"));
    library.delete(&own, "Mine").unwrap();
    assert!(library.delete(&folder, "Other").is_err());
    assert_eq!(AirfoilLibrary::open(&[&own]).unwrap().entries().len(), 1);
}
