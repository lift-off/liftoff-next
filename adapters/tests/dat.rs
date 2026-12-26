use liftoff_adapters::dat::import_dat;

const UPPER: [[f64; 2]; 6] = [
    [1.0, 0.001],
    [0.75, 0.04],
    [0.5, 0.07],
    [0.25, 0.08],
    [0.05, 0.04],
    [0.0, 0.0],
];
const LOWER: [[f64; 2]; 5] = [
    [0.05, -0.02],
    [0.25, -0.03],
    [0.5, -0.02],
    [0.75, -0.01],
    [1.0, -0.001],
];

fn outline() -> Vec<[f64; 2]> {
    [&UPPER[..], &LOWER[..]].concat()
}

fn lines(points: &[[f64; 2]], factor: f64, separator: &str) -> String {
    let line = |[x, y]: &[f64; 2]| format!(" {}{separator}{}\r\n", x * factor, y * factor);
    points.iter().map(line).collect()
}

#[test]
fn selig_files_are_read_as_they_are() {
    let file = format!("Test  12%\r\n{}", lines(&outline(), 1.0, "  "));
    let read = import_dat(file.as_bytes()).unwrap();
    assert_eq!(read.name.as_deref(), Some("Test 12%"));
    assert_eq!(read.airfoil.coordinates, outline());
    assert!(!read.airfoil.outline_unclear);
}

#[test]
fn lednicer_files_get_the_usual_order() {
    let mut upper = UPPER.to_vec();
    upper.reverse();
    let lower = [&[[0.0, 0.0]], &LOWER[..]].concat();
    let sides = [lines(&upper, 1.0, " "), lines(&lower, 1.0, " ")].join("\r\n");
    let file = format!("Test\r\n 6.  6.\r\n\r\n{sides}");
    let read = import_dat(file.as_bytes()).unwrap();
    assert_eq!(read.airfoil.coordinates, outline());
    assert!(!read.airfoil.outline_unclear);
}

#[test]
fn units_direction_and_number_format_do_not_matter() {
    let mut reversed = outline();
    reversed.reverse();
    let decimal_comma = lines(&outline(), 1.0, " ").replace('.', ",");
    for file in [
        lines(&outline(), 100.0, "\t"),
        lines(&outline(), 180.0, ";"),
        lines(&outline(), 1.0, ","),
        lines(&reversed, 1.0, " "),
        decimal_comma,
    ] {
        let read = import_dat(file.as_bytes()).unwrap();
        assert_eq!(read.name, None);
        assert_eq!(read.airfoil.coordinates, outline(), "{file}");
    }
}

#[test]
fn sides_without_counts_are_put_together() {
    let mut upper = UPPER.to_vec();
    upper.reverse();
    let lower = [&[[0.0, 0.0]], &LOWER[..]].concat();
    let file = lines(&[upper, lower].concat(), 1.0, " ");
    let read = import_dat(file.as_bytes()).unwrap();
    assert_eq!(read.airfoil.coordinates, outline());
}

#[test]
fn a_missing_nose_is_unclear() {
    let points = [&UPPER[..4], &LOWER[1..]].concat();
    let read = import_dat(lines(&points, 1.0, " ").as_bytes()).unwrap();
    assert!(read.airfoil.outline_unclear);
}

#[test]
fn a_long_first_line_is_a_description() {
    let long = "An airfoil for large gliders that I drew in the winter";
    let file = format!("{long}\n{}", lines(&outline(), 1.0, " "));
    let read = import_dat(file.as_bytes()).unwrap();
    assert_eq!(read.name, None);
    assert_eq!(read.airfoil.description.as_deref(), Some(long));
}

#[test]
fn other_files_are_refused() {
    for file in ["", "Only text", "Name\n1 0\n", "Name\n1 0\n1 0\n1 0\n"] {
        assert!(import_dat(file.as_bytes()).is_err());
    }
}

#[test]
fn a_line_with_parameters_is_no_point_of_the_outline() {
    let parameters = "Test\n -2.000  3.000  -2.646  3.454\n";
    let file = format!("{parameters}{}", lines(&outline(), 1.0, " "));
    let airfoil = import_dat(file.as_bytes()).unwrap().airfoil;
    assert_eq!(airfoil.coordinates, outline());
    assert!(!airfoil.outline_unclear);
}
