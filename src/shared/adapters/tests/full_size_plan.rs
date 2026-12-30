use std::collections::BTreeMap;

use liftoff_adapters::full_size_plan::{
    PlanError, PlanInput, PlanLabels, airfoil_templates_pdf, plan_dxf, plan_on_sheets_pdf, plan_pdf,
};
use liftoff_adapters::liftoff_file::{HorizontalTail, Section, UnknownFields, Variant};
use liftoff_core::airfoil::Airfoil;

const POINTS_PER_MM: f64 = 72.0 / 25.4;

fn section(position_mm: f64, chord_mm: f64, sweep_offset_mm: f64) -> Section {
    Section {
        position_mm,
        chord_mm,
        sweep_offset_mm: Some(sweep_offset_mm),
        ..Section::default()
    }
}

/// A wing with one break between two airfoils.
fn variant() -> Variant {
    let json = r#"{ "id": "6f1b1c1e-0000-4000-8000-000000000000", "name": "Test",
        "wing": { "sections": [] }, "design": {} }"#;
    let mut variant: Variant = serde_json::from_str(json).unwrap();
    let mut root = section(0.0, 240.0, 0.0);
    root.airfoil = Some("Thick".to_owned());
    root.spar_width_mm = Some(20.0);
    let mut tip = section(1500.0, 120.0, 40.0);
    tip.airfoil = Some("Thin".to_owned());
    tip.spar_width_mm = Some(10.0);
    variant.wing.sections = vec![root, section(900.0, 200.0, 10.0), tip];
    variant.horizontal_tail = Some(HorizontalTail {
        distance_from_wing_mm: 1000.0,
        sections: vec![section(0.0, 110.0, 0.0), section(300.0, 80.0, 8.0)],
        unknown: UnknownFields::new(),
    });
    variant
}

fn outlines() -> BTreeMap<String, Vec<[f64; 2]>> {
    let outline = |digits| {
        let points = Airfoil::naca_four_digit(digits, 60).coordinates;
        points.iter().map(|p| [p.x, p.y]).collect()
    };
    [("Thick", outline(12)), ("Thin", outline(8))]
        .map(|(name, outline)| (name.to_owned(), outline))
        .into()
}

fn labels() -> PlanLabels {
    PlanLabels {
        title: "Möwe (Test)".to_owned(),
        wing_sections: ["Root", "Break", "Tip"].map(str::to_owned).to_vec(),
        missing_spar: "No spar".to_owned(),
        decimal_separator: ",".to_owned(),
        ..PlanLabels::default()
    }
}

/// Calls `run` with a complete input.
fn with_input<T>(variant: &Variant, sheeting_mm: f64, run: impl Fn(PlanInput) -> T) -> T {
    run(PlanInput {
        variant,
        outlines: &outlines(),
        sheeting_mm,
        labels: &labels(),
    })
}

fn text(file: Vec<u8>) -> String {
    file.into_iter().map(char::from).collect()
}

/// Width and height of every page in mm.
fn pages(pdf: &str) -> Vec<(f64, f64)> {
    let boxes = pdf.split("/MediaBox [0 0 ").skip(1);
    boxes
        .map(|rest| {
            let mut sizes = rest.split([' ', ']']).map(|n| n.parse::<f64>().unwrap());
            let mut next = || sizes.next().unwrap() / POINTS_PER_MM;
            (next(), next())
        })
        .collect()
}

type Points = Vec<(f64, f64)>;

/// The points of all lines on a layer.
fn dxf_lines(dxf: &str, layer: &str) -> Vec<Points> {
    let fields: Vec<&str> = dxf.split("\r\n").collect();
    let pairs: Vec<_> = fields
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[code, value]| (code, value))
        .collect();
    let entities = pairs.split(|pair| pair.0 == "0");
    // The type of an entity is lost by the split, but only a vertex has a position that is not 0.
    let mut lines: Vec<Points> = Vec::new();
    for entity in entities {
        let value = |code| entity.iter().find(|pair| pair.0 == code).map(|pair| pair.1);
        if value("8") != Some(layer) {
            continue;
        }
        if value("66").is_some() {
            lines.push(Vec::new());
        } else if let (Some(x), Some(y)) = (value("10"), value("20")) {
            let point = (x.parse().unwrap(), y.parse().unwrap());
            lines.last_mut().unwrap().push(point);
        }
    }
    lines
}

#[test]
fn the_page_has_the_real_size_of_the_wing() {
    let pdf = text(with_input(&variant(), 0.0, plan_pdf).unwrap());
    let pages = pages(&pdf);
    assert_eq!(pages.len(), 1);
    // 10 mm of margin on both sides.
    assert!((pages[0].0 - 1520.0).abs() < 1.0, "{pages:?}");
    assert!(pdf.contains("/PrintScaling /None"));
    // The tip in mm, 10 mm from the edge of the page.
    assert!(pdf.contains(" 1510 "));
}

#[test]
fn the_table_of_a_pdf_names_the_place_of_every_object() {
    let pdf = text(with_input(&variant(), 0.0, plan_on_sheets_pdf));
    let table = pdf.rsplit("xref\n0 ").next().unwrap();
    let places = table
        .lines()
        .skip(2)
        .take_while(|line| line.ends_with("n "));
    let mut count = 0;
    for (i, line) in places.enumerate() {
        let place: usize = line[..10].parse().unwrap();
        assert!(pdf[place..].starts_with(&format!("{} 0 obj", i + 1)));
        count += 1;
    }
    assert_eq!(count, 4 + 2 * pages(&pdf).len());
}

#[test]
fn sheets_are_a4() {
    let pdf = text(with_input(&variant(), 0.0, plan_on_sheets_pdf));
    let pages = pages(&pdf);
    assert!(pages.len() > 6);
    for (width, height) in pages {
        let (short, long) = (width.min(height), width.max(height));
        assert!((short - 210.0).abs() < 0.01 && (long - 297.0).abs() < 0.01);
    }
}

#[test]
fn a_wing_too_long_for_one_page_still_fits_on_sheets() {
    let mut variant = variant();
    variant.wing.sections[2].position_mm = 5200.0;
    let result = with_input(&variant, 0.0, plan_pdf);
    assert_eq!(result.unwrap_err(), PlanError::TooLarge);
    assert!(!with_input(&variant, 0.0, plan_on_sheets_pdf).is_empty());
}

#[test]
fn a_dxf_file_has_the_dimensions_of_the_model() {
    let dxf = text(with_input(&variant(), 0.0, plan_dxf).unwrap());
    let outlines = dxf_lines(&dxf, "OUTLINE");
    let wing = [
        (0.0, 0.0),
        (900.0, -10.0),
        (1500.0, -40.0),
        (1500.0, -160.0),
        (900.0, -210.0),
        (0.0, -240.0),
    ];
    assert_eq!(outlines[0], wing);
    assert_eq!(outlines[1][0], (0.0, -1000.0));
    let chords = dxf_lines(&dxf, "AIRFOILS").into_iter().map(|points| {
        let x = points.iter().map(|p| p.0);
        x.clone().fold(f64::NEG_INFINITY, f64::max) - x.fold(f64::INFINITY, f64::min)
    });
    for (chord, expected) in chords.zip([240.0, 200.0, 120.0]) {
        assert!(
            (chord - expected).abs() < 0.1,
            "{chord} instead of {expected}"
        );
    }
}

#[test]
fn the_spar_stands_at_the_thickest_place() {
    let dxf = text(with_input(&variant(), 0.0, plan_dxf).unwrap());
    let [front, back] = &dxf_lines(&dxf, "SPAR")[..2] else {
        panic!("two lines expected");
    };
    assert!((front[0].1 - (-0.3 * 240.0 + 10.0)).abs() < 1.0);
    assert!((front[0].1 - back[0].1 - 20.0).abs() < 1e-6);
    // Between the entered 20 mm and 10 mm.
    assert!((front[1].1 - back[1].1 - 14.0).abs() < 1e-3);
}

#[test]
fn the_plan_says_that_the_spar_is_missing() {
    let mut variant = variant();
    let says_so = |variant: &Variant| {
        let pdf = text(with_input(variant, 0.0, plan_pdf).unwrap());
        pdf.contains("(No spar)")
    };
    assert!(!says_so(&variant));
    for section in &mut variant.wing.sections {
        section.spar_width_mm = None;
    }
    assert!(says_so(&variant));
}

#[test]
fn the_title_stays_below_the_wing_with_a_small_tail() {
    let mut variant = variant();
    let tail = variant.horizontal_tail.as_mut().unwrap();
    tail.sections = vec![section(0.0, 30.0, 0.0), section(100.0, 30.0, 0.0)];
    let pdf = text(with_input(&variant, 0.0, plan_pdf).unwrap());
    let page = pages(&pdf)[0];
    // The wing with its labels, a gap, the vertical line of 100 mm and the margins.
    let labels_mm = 2.0 * 3.5 + 3.0;
    let least = 240.0 + labels_mm + 15.0 + 100.0 + 20.0;
    assert!(page.1 > least, "{page:?}");
}

#[test]
fn a_sheeting_makes_the_ribs_smaller() {
    let height = |sheeting_mm| {
        let dxf = text(with_input(&variant(), sheeting_mm, plan_dxf).unwrap());
        let rib = &dxf_lines(&dxf, "AIRFOILS")[0];
        let y = rib.iter().map(|p| p.1);
        y.clone().fold(f64::NEG_INFINITY, f64::max) - y.fold(f64::INFINITY, f64::min)
    };
    assert!((height(0.0) - 28.8).abs() < 0.1);
    assert!((height(0.0) - height(2.0) - 4.0).abs() < 0.02);
}

#[test]
fn templates_need_all_airfoils_and_a_thin_sheeting() {
    let mut variant = variant();
    let result = with_input(&variant, 6.0, airfoil_templates_pdf);
    assert_eq!(result.unwrap_err(), PlanError::SheetingTooThick);
    variant.wing.sections[0].airfoil = Some("Unknown".to_owned());
    let result = with_input(&variant, 0.0, airfoil_templates_pdf);
    assert_eq!(result.unwrap_err(), PlanError::MissingAirfoil);
    assert!(with_input(&variant, 0.0, plan_pdf).is_ok());
}

#[test]
fn a_template_wider_than_a_sheet_is_spread_over_several() {
    let mut variant = variant();
    let count = |variant: &Variant| {
        pages(&text(
            with_input(variant, 0.0, airfoil_templates_pdf).unwrap(),
        ))
        .len()
    };
    assert_eq!(count(&variant), 1);
    variant.wing.sections[0].chord_mm = 400.0;
    // The two others, an overview and two parts.
    assert_eq!(count(&variant), 4);
}
