use liftoff_adapters::legacy::ImportError;
use liftoff_adapters::liftoff_file::Section;
use liftoff_adapters::wing_designer::{export_wing_designer, import_wing_designer};

fn wing() -> Vec<Section> {
    let section = |position_mm, chord_mm, sweep_offset_mm, thickness_percent| Section {
        position_mm,
        chord_mm,
        sweep_offset_mm: Some(sweep_offset_mm),
        thickness_percent: Some(thickness_percent),
        ..Section::default()
    };
    let mut sections = vec![
        section(0.0, 250.0, 0.0, 9.0),
        section(904.0, 230.0, 20.0, 8.5),
        section(1650.0, 160.0, 62.5, 8.0),
    ];
    sections[0].airfoil = Some("MH 32".to_owned());
    sections[2].airfoil = Some("Hügel 8.5".to_owned());
    sections
}

fn import(text: &str) -> Result<Vec<Section>, ImportError> {
    import_wing_designer(text.as_bytes())
}

#[test]
fn the_export_has_the_values_of_the_old_liftoff() {
    let expected = "[GENERAL]\r\nFV=1.3\r\nBZ=Hang\r\n\
        [WURZELPROFIL]\r\nNA=MH 32.airfoil\r\nTI=250 mm\r\nDI=9 %\r\n\
        [SEGMENT1]\r\nSL=904 mm\r\nTI=230 mm\r\nDI=8.5 %\r\nPN=20 mm\r\n\
        [SEGMENT2]\r\nNA=H\u{fc}gel 8.5.airfoil\r\nSL=746 mm\r\nTI=160 mm\r\nDI=8 %\r\nPN=42.5 mm\r\n";
    let expected: Vec<u8> = expected.chars().map(|c| u8::try_from(c).unwrap()).collect();
    assert_eq!(export_wing_designer("Hang", &wing()), expected);
}

#[test]
fn an_exported_wing_comes_back_unchanged() {
    let content = export_wing_designer("Hang", &wing());
    assert_eq!(import_wing_designer(&content).unwrap(), wing());
}

#[test]
fn the_sweep_can_belong_to_each_edge() {
    let offset = |sweep: &str| {
        let text = format!(
            "[WURZELPROFIL]\nTI=200 mm\n[SEGMENT1]\nSL=500 mm\nTI=200 mm\nPN=10 mm\n\
             [SEGMENT2]\nSL=100 mm\nTI=150 mm\n{sweep}"
        );
        import(&text).unwrap()[2].sweep_offset_mm.unwrap()
    };
    assert_eq!(offset("PN=5 mm"), 15.0);
    assert_eq!(offset("PN=-45 °"), -90.0);
    assert_eq!(offset("PE=5 mm"), 65.0);
    assert_eq!(offset("PE=45 °"), 160.0);
    assert_eq!(offset(""), 60.0);
}

#[test]
fn inches_and_the_degree_sign_of_windows_are_read() {
    let text = "[WURZELPROFIL]\nNA=C:\\Profile\\RG 15.airfoil\nTI=10 inch\nDI=8.9 %\n\
        [SEGMENT1]\nSL=100 mm\nTI=10 inch\nPN=45 \u{b0}\n";
    let content: Vec<u8> = text.chars().map(|c| u8::try_from(c).unwrap()).collect();
    let sections = import_wing_designer(&content).unwrap();
    assert_eq!(sections[0].airfoil.as_deref(), Some("RG 15"));
    assert_eq!((sections[0].chord_mm, sections[1].chord_mm), (254.0, 254.0));
    assert_eq!(sections[1].sweep_offset_mm, Some(100.0));
    assert_eq!(sections[1].thickness_percent, None);
}

#[test]
fn damaged_files_are_refused() {
    let segment = "[SEGMENT1]\nSL=500 mm\nTI=200 mm\n";
    let root = "[WURZELPROFIL]\nTI=200 mm\n";
    assert!(import(&format!("{root}{segment}")).is_ok());
    for text in [
        String::new(),
        root.to_owned(),
        segment.to_owned(),
        format!("[WURZELPROFIL]\nTI=200 %\n{segment}"),
        format!("[WURZELPROFIL]\nTI=200\n{segment}"),
        format!("{root}DI=9 mm\n{segment}"),
        format!("{root}{segment}PN=90 °\n"),
        format!("{root}[SEGMENT1]\nSL=0 mm\nTI=200 mm\n"),
    ] {
        assert!(import(&text).is_err(), "{text}");
    }
}
