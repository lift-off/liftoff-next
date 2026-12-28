//! Writes DXF in the version of AutoCAD R12. Nearly every program for CAD, laser cutters and mills
//! reads it. The version has no field for the unit, one unit is 1 mm.

use std::fmt::Write;

use super::drawing::{Drawing, Layer, Point};
use super::pdf::number;

pub(super) fn write_dxf(drawing: &Drawing) -> Vec<u8> {
    let bounds = drawing.bounds();
    let mut file = String::new();
    let mut pair = |code: u16, value: &str| {
        let _ = write!(file, "{code}\r\n{value}\r\n");
    };
    let place = |pair: &mut dyn FnMut(u16, &str), p: Point| {
        pair(10, &number(p.0));
        pair(20, &number(p.1));
        pair(30, "0");
    };

    pair(0, "SECTION");
    pair(2, "HEADER");
    for (name, code, value) in [("$ACADVER", 1, "AC1009"), ("$DWGCODEPAGE", 3, "ANSI_1252")] {
        pair(9, name);
        pair(code, value);
    }
    pair(9, "$EXTMIN");
    place(&mut pair, bounds.min);
    pair(9, "$EXTMAX");
    place(&mut pair, bounds.max);
    pair(0, "ENDSEC");

    pair(0, "SECTION");
    pair(2, "TABLES");
    pair(0, "TABLE");
    pair(2, "LTYPE");
    pair(70, "1");
    for (code, value) in [
        (0, "LTYPE"),
        (2, "CONTINUOUS"),
        (70, "0"),
        (3, "Solid line"),
        (72, "65"),
        (73, "0"),
        (40, "0"),
    ] {
        pair(code, value);
    }
    pair(0, "ENDTAB");
    pair(0, "TABLE");
    pair(2, "LAYER");
    pair(70, &Layer::ALL.len().to_string());
    for layer in Layer::ALL {
        let (name, color) = layer_name(layer);
        pair(0, "LAYER");
        pair(2, name);
        pair(70, "0");
        pair(62, color);
        pair(6, "CONTINUOUS");
    }
    pair(0, "ENDTAB");
    pair(0, "ENDSEC");

    pair(0, "SECTION");
    pair(2, "ENTITIES");
    for line in &drawing.lines {
        let (layer, _) = layer_name(line.layer);
        pair(0, "POLYLINE");
        pair(8, layer);
        pair(66, "1");
        place(&mut pair, (0.0, 0.0));
        pair(70, if line.is_closed { "1" } else { "0" });
        for &point in &line.points {
            pair(0, "VERTEX");
            pair(8, layer);
            place(&mut pair, point);
        }
        pair(0, "SEQEND");
        pair(8, layer);
    }
    for text in &drawing.texts {
        pair(0, "TEXT");
        pair(8, layer_name(Layer::Labels).0);
        place(&mut pair, text.at);
        pair(40, &number(text.height_mm));
        pair(1, &text.text.replace(char::is_control, " "));
    }
    pair(0, "ENDSEC");
    pair(0, "EOF");

    // Windows-1252 has the same codes as Unicode here.
    let encode = |letter: char| u8::try_from(letter).unwrap_or(b'?');
    file.chars().map(encode).collect()
}

/// The name and the number of the color.
fn layer_name(layer: Layer) -> (&'static str, &'static str) {
    match layer {
        Layer::Outline => ("OUTLINE", "7"),
        Layer::Breaks => ("BREAKS", "5"),
        Layer::QuarterChord => ("QUARTER_CHORD", "3"),
        Layer::Spar => ("SPAR", "1"),
        Layer::Airfoils => ("AIRFOILS", "6"),
        Layer::Marks => ("MARKS", "8"),
        Layer::Labels => ("LABELS", "2"),
    }
}
