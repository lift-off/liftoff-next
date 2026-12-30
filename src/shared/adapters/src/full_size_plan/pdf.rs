//! A small writer for PDF 1.4 with lines and texts. The unit of every page is 1 mm.

use std::fmt::Write;

use super::drawing::{Bounds, Drawing, Layer, Line, Point, Text};
use super::windows_1252::code_of;

const POINTS_PER_MM: f64 = 72.0 / 25.4;
/// Many programs do not open larger pages, see ISO 32000-1, annex C.
pub(super) const MAX_PAGE_MM: f64 = 14_400.0 / POINTS_PER_MM;

pub(super) struct Page {
    pub width_mm: f64,
    pub height_mm: f64,
    content: String,
}

impl Page {
    pub fn new(width_mm: f64, height_mm: f64) -> Self {
        Self {
            width_mm,
            height_mm,
            content: format!("{0} 0 0 {0} 0 0 cm 1 J 1 j\n", number(POINTS_PER_MM)),
        }
    }

    /// `origin` is where the zero point of the drawing lies on the page.
    pub fn draw(&mut self, drawing: &Drawing, origin: Point, scale: f64) {
        for line in &drawing.lines {
            self.line(line, origin, scale);
        }
        for text in &drawing.texts {
            let at = (origin.0 + text.at.0 * scale, origin.1 + text.at.1 * scale);
            self.text(&Text { at, ..text.clone() });
        }
    }

    /// Shows only the part of the drawing inside `area`, which is in mm on the page.
    pub fn draw_clipped(&mut self, drawing: &Drawing, origin: Point, area: &Bounds) {
        let (x, y) = (number(area.min.0), number(area.min.1));
        let (width, height) = (number(area.width()), number(area.height()));
        let _ = writeln!(self.content, "q {x} {y} {width} {height} re W n");
        self.draw(drawing, origin, 1.0);
        self.content += "Q\n";
    }

    fn line(&mut self, line: &Line, origin: Point, scale: f64) {
        let Some((first, rest)) = line.points.split_first() else {
            return;
        };
        let place = |p: &Point| {
            let (x, y) = (origin.0 + p.0 * scale, origin.1 + p.1 * scale);
            format!("{} {}", number(x), number(y))
        };
        let (width, dashes, gray) = style(line.layer);
        let _ = write!(self.content, "{width} w [{dashes}] 0 d {gray} G ");
        let _ = write!(self.content, "{} m", place(first));
        for point in rest {
            let _ = write!(self.content, " {} l", place(point));
        }
        self.content += if line.is_closed { " s\n" } else { " S\n" };
    }

    fn text(&mut self, text: &Text) {
        let (x, y) = (number(text.at.0), number(text.at.1));
        let size = number(text.height_mm);
        let letters: String = text.text.chars().map(escaped).collect();
        let _ = writeln!(self.content, "BT /F {size} Tf {x} {y} Td ({letters}) Tj ET");
    }
}

/// Line width in mm, dashes in mm and the gray level.
fn style(layer: Layer) -> (&'static str, &'static str, &'static str) {
    match layer {
        Layer::Outline | Layer::Airfoils => ("0.25", "", "0"),
        Layer::Breaks | Layer::Labels => ("0.18", "", "0"),
        Layer::QuarterChord => ("0.13", "8 2 1 2", "0"),
        Layer::Spar => ("0.18", "4 2", "0"),
        Layer::Marks => ("0.13", "1 1.5", "0.4"),
    }
}

/// One letter in Windows-1252, as octal code where the format needs it.
fn escaped(letter: char) -> String {
    match code_of(letter) {
        code @ (b'(' | b')' | b'\\') => format!("\\{}", char::from(code)),
        code @ 0x20..=0x7E => char::from(code).to_string(),
        0..=0x1F | 0x7F => " ".to_owned(),
        code => format!("\\{code:03o}"),
    }
}

pub(super) fn number(value: f64) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_owned()
}

/// Asks the print dialog not to scale the pages.
pub(super) fn write_pdf(title: &str, pages: &[Page]) -> Vec<u8> {
    const FIRST_PAGE: usize = 5;
    let page_object = |i: usize| FIRST_PAGE + 2 * i;
    let kids: String = (0..pages.len())
        .map(|i| format!("{} 0 R ", page_object(i)))
        .collect();
    // Windows-1252 is only for texts on a page. Here the format wants UTF-16.
    let title: String = title.encode_utf16().map(|c| format!("{c:04X}")).collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R /ViewerPreferences << /PrintScaling /None /PickTrayByPDFSize true >> >>".to_owned(),
        format!("<< /Type /Pages /Count {} /Kids [ {kids}] >>", pages.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_owned(),
        format!("<< /Title <FEFF{title}> /Producer (Liftoff) >>"),
    ];
    for (i, page) in pages.iter().enumerate() {
        let width = number(page.width_mm * POINTS_PER_MM);
        let height = number(page.height_mm * POINTS_PER_MM);
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Resources << /Font << /F 3 0 R >> >> /Contents {} 0 R >>",
            page_object(i) + 1
        ));
        let content = &page.content;
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}endstream",
            content.len()
        ));
    }

    let mut file = "%PDF-1.4\n".to_owned();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for (i, object) in objects.iter().enumerate() {
        let _ = writeln!(table, "{:010} 00000 n ", file.len());
        let _ = writeln!(file, "{} 0 obj\n{object}\nendobj", i + 1);
    }
    let start = file.len();
    let _ = write!(
        file,
        "{table}trailer\n<< /Size {} /Root 1 0 R /Info 4 0 R >>\nstartxref\n{start}\n%%EOF\n",
        objects.len() + 1
    );
    file.into_bytes()
}
