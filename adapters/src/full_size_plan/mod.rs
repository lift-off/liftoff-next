//! The plan of the right half in full size, for a plotter, a copy shop, A4 sheets and CAD programs.
//!
//! It shows only what the model really has: the wing, the horizontal tail and the airfoils.

mod airfoil_shape;
mod drawing;
mod dxf;
mod pdf;
mod sheets;
mod windows_1252;

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use serde::Deserialize;

use crate::liftoff_file::{HorizontalTail, Section, Variant};
use airfoil_shape::{blended, height_at, sides_at, thickest_place, without_sheeting};
use drawing::{Drawing, Layer, Point};
use pdf::{MAX_PAGE_MM, Page, write_pdf};
use sheets::{CHECK_LENGTH_MM, Paper, check_line, sheets};

const TEXT_MM: f64 = 3.5;
const TITLE_MM: f64 = 6.0;
const GAP_MM: f64 = 15.0;
const PAGE_MARGIN_MM: f64 = 10.0;
const LABEL_GAP_MM: f64 = 3.0;

/// All texts of the plan in the language of the user.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanLabels {
    /// Names the model and the variant.
    pub title: String,
    pub wing: String,
    pub horizontal_tail: String,
    /// One name for each section.
    pub wing_sections: Vec<String>,
    pub tail_sections: Vec<String>,
    pub from_center: String,
    pub chord: String,
    pub spar: String,
    /// Stands in the wing if the plan cannot show the spar.
    pub missing_spar: String,
    pub blended_airfoil: String,
    pub sheeting: String,
    pub sheet: String,
    pub overview: String,
    pub print_hint: String,
    pub glue_hint: String,
    pub decimal_separator: String,
}

/// All sections need a sweep offset.
#[derive(Debug, Clone, Copy)]
pub struct PlanInput<'a> {
    pub variant: &'a Variant,
    /// With the chord 1, keyed by the name in the sections.
    pub outlines: &'a BTreeMap<String, Vec<[f64; 2]>>,
    /// The ribs get smaller by this on all sides.
    pub sheeting_mm: f64,
    pub labels: &'a PlanLabels,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanError {
    /// A section has an airfoil that is not in `outlines`, or no airfoil at all.
    MissingAirfoil,
    /// Nothing of a rib is left.
    SheetingTooThick,
    /// No PDF page can be so long.
    TooLarge,
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MissingAirfoil => "an airfoil is missing",
            Self::SheetingTooThick => "the sheeting is too thick for a rib",
            Self::TooLarge => "the plan is too large for one page",
        })
    }
}

impl Error for PlanError {}

/// One page in the size of the plan.
pub fn plan_pdf(input: PlanInput) -> Result<Vec<u8>, PlanError> {
    let labels = input.labels;
    let mut drawing = planform(input, TailPlace::BelowWing);
    let below = drawing.bounds().min.1;
    // Beside the tail, so that the plan fits on a narrower roll of paper.
    let title = title_block(labels);
    let place = match &input.variant.horizontal_tail {
        Some(tail) => {
            let half_span = tail.sections.iter().map(|s| s.position_mm);
            let x = half_span.fold(0.0, f64::max) + 4.0 * GAP_MM;
            // A small tail is lower than the title, which must not reach into the wing.
            let tail_top = below + tail_surface(tail, labels).bounds().height();
            (x, below.min(tail_top - title.bounds().max.1))
        }
        None => (5.0, below - GAP_MM - CHECK_LENGTH_MM),
    };
    drawing.add(title, place);

    let bounds = drawing.bounds();
    let (width, height) = (
        bounds.width() + 2.0 * PAGE_MARGIN_MM,
        bounds.height() + 2.0 * PAGE_MARGIN_MM,
    );
    if width.max(height) > MAX_PAGE_MM {
        return Err(PlanError::TooLarge);
    }
    let mut page = Page::new(width, height);
    let origin = (PAGE_MARGIN_MM - bounds.min.0, PAGE_MARGIN_MM - bounds.min.1);
    page.draw(&drawing, origin, 1.0);
    Ok(write_pdf(&labels.title, &[page]))
}

/// The title with a line to check the print in each direction, because some plotters are exact in only
/// one of them.
fn title_block(labels: &PlanLabels) -> Drawing {
    let mut block = check_line(true);
    block.add(check_line(false), (0.0, 0.0));
    block.text((GAP_MM, 85.0), TITLE_MM, labels.title.clone());
    block.text((GAP_MM, 77.0), TEXT_MM, labels.print_hint.clone());
    block
}

/// The plan on A4 sheets to glue together.
pub fn plan_on_sheets_pdf(input: PlanInput) -> Vec<u8> {
    let drawing = planform(input, TailPlace::BelowWing);
    write_pdf(&input.labels.title, &sheets(&drawing, input.labels))
}

/// A template for every section of the wing, on A4.
pub fn airfoil_templates_pdf(input: PlanInput) -> Result<Vec<u8>, PlanError> {
    let labels = input.labels;
    let area = Paper::LANDSCAPE.area();
    let mut pages = Vec::new();
    let mut on_sheet = Drawing::default();
    let mut next_top = area.max.1;
    let mut flush = |on_sheet: &mut Drawing| {
        if !on_sheet.lines.is_empty() {
            let mut page = Paper::LANDSCAPE.page(&labels.title, &labels.print_hint);
            page.draw(&std::mem::take(on_sheet), (0.0, 0.0), 1.0);
            pages.push(page);
        }
    };
    let mut large = Vec::new();
    for template in templates(input)? {
        let bounds = template.bounds();
        if bounds.width() > area.width() || bounds.height() > area.height() {
            large.push(template);
            continue;
        }
        if next_top - bounds.height() < area.min.1 {
            flush(&mut on_sheet);
            next_top = area.max.1;
        }
        let place = (area.min.0 - bounds.min.0, next_top - bounds.max.1);
        on_sheet.add(template, place);
        next_top -= bounds.height() + GAP_MM;
    }
    flush(&mut on_sheet);
    for template in &large {
        pages.extend(sheets(template, labels));
    }
    Ok(write_pdf(&labels.title, &pages))
}

/// The plan and the airfoils side by side. The horizontal tail stands at its real distance.
pub fn plan_dxf(input: PlanInput) -> Result<Vec<u8>, PlanError> {
    let mut drawing = planform(input, TailPlace::RealDistance);
    let mut next_top = drawing.bounds().min.1 - GAP_MM;
    for template in templates(input)? {
        let bounds = template.bounds();
        drawing.add(template, (0.0, next_top - bounds.max.1));
        next_top -= bounds.height() + GAP_MM;
    }
    // The file cannot name its unit.
    drawing.add(check_line(true), (0.0, next_top - GAP_MM));
    Ok(dxf::write_dxf(&drawing))
}

#[derive(Clone, Copy, PartialEq)]
enum TailPlace {
    /// Saves paper.
    BelowWing,
    RealDistance,
}

/// The zero point is the leading edge of the wing root.
fn planform(input: PlanInput, tail_place: TailPlace) -> Drawing {
    let PlanInput {
        variant, labels, ..
    } = input;
    let sections = &variant.wing.sections;
    let mut drawing = surface(sections, &labels.wing, &labels.wing_sections, labels);
    if let Some(spar) = spar_lines(input) {
        let [front, back] = spar;
        let label_at = back[0];
        drawing.line(Layer::Spar, front);
        drawing.line(Layer::Spar, back);
        drawing.text(
            (label_at.0 + 3.0, label_at.1 - 2.0 * TEXT_MM),
            TEXT_MM,
            labels.spar.clone(),
        );
    } else if let Some(root) = sections.first() {
        let middle = leading_edge(root) - root.chord_mm / 2.0;
        drawing.text((3.0, middle), TEXT_MM, labels.missing_spar.clone());
    }
    if let Some(tail) = &variant.horizontal_tail {
        let tail_drawing = tail_surface(tail, labels);
        let y = match tail_place {
            TailPlace::RealDistance => -tail.distance_from_wing_mm,
            TailPlace::BelowWing => drawing.bounds().min.1 - GAP_MM - tail_drawing.bounds().max.1,
        };
        drawing.add(tail_drawing, (0.0, y));
    }
    drawing
}

fn tail_surface(tail: &HorizontalTail, labels: &PlanLabels) -> Drawing {
    let names = &labels.tail_sections;
    surface(&tail.sections, &labels.horizontal_tail, names, labels)
}

fn leading_edge(section: &Section) -> f64 {
    -section.sweep_offset_mm.unwrap_or_default()
}

fn surface(sections: &[Section], name: &str, names: &[String], labels: &PlanLabels) -> Drawing {
    let mut drawing = Drawing::default();
    let at = |section: &Section, share: f64| {
        let y = leading_edge(section) - share * section.chord_mm;
        (section.position_mm, y)
    };
    let line = |share: f64| sections.iter().map(move |s| at(s, share));
    let outline = line(0.0).chain(line(1.0).rev()).collect();
    drawing.outline(Layer::Outline, outline);
    drawing.line(Layer::QuarterChord, line(0.25).collect());

    let trailing_edge: Vec<Point> = line(1.0).collect();
    for (i, section) in sections.iter().enumerate() {
        let is_tip = i + 1 == sections.len();
        if i > 0 && !is_tip {
            drawing.line(Layer::Breaks, vec![at(section, 0.0), at(section, 1.0)]);
        }
        let section_name = names.get(i).map_or("", String::as_str);
        let first = if i == 0 {
            format!("{name} · {section_name}")
        } else {
            let position = labels.length(section.position_mm);
            format!("{section_name} · {position} {}", labels.from_center)
        };
        let second = format!("{} {}", labels.chord, labels.length(section.chord_mm));
        add_label(
            &mut drawing,
            &trailing_edge,
            section.position_mm,
            is_tip,
            [first, second],
        );
    }
    drawing
}

/// Two lines of text behind the trailing edge and below the last label, if that is close. At the tip
/// they end at the edge, so that the plan does not get longer.
fn add_label(
    drawing: &mut Drawing,
    trailing_edge: &[Point],
    position_mm: f64,
    is_tip: bool,
    lines: [String; 2],
) {
    let mut label = Drawing::default();
    let [first, second] = lines;
    label.text((0.0, -TEXT_MM), TEXT_MM, first);
    label.text((0.0, -2.3 * TEXT_MM), TEXT_MM, second);
    let width = label.bounds().width();
    let from = if is_tip {
        (position_mm - width).max(0.0)
    } else {
        position_mm
    };
    let covers = |x: f64| from - TEXT_MM < x && x < from + width + TEXT_MM;
    let edge = trailing_edge.iter().filter(|p| covers(p.0)).map(|p| p.1);
    let ends = [from, from + width].map(|x| height_at(trailing_edge, x));
    let others = drawing.texts.iter();
    let others = others.filter(|t| covers(t.at.0) || covers(t.at.0 + t.width_mm()));
    let above = edge.chain(ends).chain(others.map(|t| t.at.1));
    let y = above.fold(f64::INFINITY, f64::min) - LABEL_GAP_MM;
    drawing.add(label, (from, y));
}

/// Front and back of the spar. It stands at the thickest place of the airfoil, because the
/// calculation of the spar uses the full thickness there. `None` if the plan cannot know it.
fn spar_lines(input: PlanInput) -> Option<[Vec<Point>; 2]> {
    let sections = &input.variant.wing.sections;
    let shapes = section_outlines(input).ok()?;
    let mut front = Vec::new();
    let mut back = Vec::new();
    for (section, shape) in sections.iter().zip(&shapes) {
        let half = spar_width(sections, section.position_mm)? / 2.0;
        let y = leading_edge(section) - thickest_place(shape)?;
        front.push((section.position_mm, y + half));
        back.push((section.position_mm, y - half));
    }
    Some([front, back])
}

/// Between the entered widths it changes evenly, as in the calculation of the spar.
fn spar_width(sections: &[Section], position_mm: f64) -> Option<f64> {
    let entered = sections
        .iter()
        .filter_map(|s| Some((s.position_mm, s.spar_width_mm?)));
    let entered: Vec<Point> = entered.collect();
    (!entered.is_empty()).then(|| height_at(&entered, position_mm))
}

/// The airfoil of every section of the wing in its real size, from the leading edge at 0.
fn section_outlines(input: PlanInput) -> Result<Vec<Vec<Point>>, PlanError> {
    let sections = &input.variant.wing.sections;
    let outline = |section: &Section| -> Option<Vec<Point>> {
        let points = input.outlines.get(section.airfoil.as_ref()?)?;
        Some(points.iter().map(|&[x, y]| (x, y)).collect())
    };
    let has_airfoil = |section: &&Section| section.airfoil.is_some();
    let shape = |(i, section): (usize, &Section)| {
        let shape = if section.airfoil.is_some() {
            outline(section)?
        } else {
            let inner = sections[..i].iter().rev().find(has_airfoil);
            let outer = sections[i..].iter().find(has_airfoil);
            match (inner, outer) {
                (Some(inner), Some(outer)) => {
                    let width = outer.position_mm - inner.position_mm;
                    let share = (section.position_mm - inner.position_mm) / width;
                    let share = if width > 0.0 { share } else { 0.0 };
                    blended(&outline(inner)?, &outline(outer)?, share)?
                }
                (Some(only), None) | (None, Some(only)) => outline(only)?,
                (None, None) => return None,
            }
        };
        let chord = section.chord_mm;
        Some(shape.iter().map(|&(x, y)| (x * chord, y * chord)).collect())
    };
    let shapes = sections.iter().enumerate().map(shape);
    shapes
        .map(|shape| shape.ok_or(PlanError::MissingAirfoil))
        .collect()
}

/// One drawing per section of the wing. The zero point is the leading edge of the airfoil.
fn templates(input: PlanInput) -> Result<Vec<Drawing>, PlanError> {
    let PlanInput {
        variant,
        sheeting_mm,
        labels,
        ..
    } = input;
    let sections = &variant.wing.sections;
    let outlines = section_outlines(input)?;
    let template = |(i, (section, outline)): (usize, (&Section, &Vec<Point>))| {
        let rib = without_sheeting(outline, sheeting_mm).ok_or(PlanError::SheetingTooThick)?;
        let mut drawing = Drawing::default();
        let ends = [(0.0, 0.0), (section.chord_mm, 0.0)];
        drawing.line(Layer::Marks, ends.to_vec());
        let spar = thickest_place(outline).zip(spar_width(sections, section.position_mm));
        if let Some((middle, width)) = spar {
            for x in [middle - width / 2.0, middle + width / 2.0] {
                if let Some((top, bottom)) = sides_at(&rib, x) {
                    drawing.line(Layer::Spar, vec![(x, top), (x, bottom)]);
                }
            }
        }
        drawing.outline(Layer::Airfoils, rib);

        let name = labels.wing_sections.get(i).map_or("", String::as_str);
        let airfoil = section.airfoil.as_ref().unwrap_or(&labels.blended_airfoil);
        let chord = labels.length(section.chord_mm);
        let mut text = format!("{name} · {airfoil} · {} {chord}", labels.chord);
        if sheeting_mm > 0.0 {
            text += &format!(" · {} {}", labels.sheeting, labels.length(sheeting_mm));
        }
        let below = drawing.bounds().min.1 - 2.0 - TEXT_MM;
        drawing.text((0.0, below), TEXT_MM, text);
        Ok(drawing)
    };
    sections
        .iter()
        .zip(&outlines)
        .enumerate()
        .map(template)
        .collect()
}

impl PlanLabels {
    fn length(&self, mm: f64) -> String {
        let text = pdf::number((mm * 10.0).round() / 10.0);
        format!("{} mm", text.replace('.', &self.decimal_separator))
    }
}
