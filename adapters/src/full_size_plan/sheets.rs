//! Spreads a drawing over A4 sheets with marks to glue them together.

use super::PlanLabels;
use super::drawing::{Bounds, Drawing, Layer, Point};
use super::pdf::Page;

const A4_MM: (f64, f64) = (210.0, 297.0);
/// Many printers leave up to 14.5 mm at the top and bottom of an upright sheet blank.
const LONG_MARGIN_MM: f64 = 15.0;
const SIDE_MARGIN_MM: f64 = 12.0;
const FOOTER_MM: f64 = 10.0;
/// Both sheets show this strip. The seam is in its middle.
const OVERLAP_MM: f64 = 10.0;
const CROSS_MM: f64 = 4.0;
pub(super) const CHECK_LENGTH_MM: f64 = 100.0;
const SMALL_TEXT_MM: f64 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Paper {
    is_upright: bool,
}

impl Paper {
    pub const LANDSCAPE: Self = Self { is_upright: false };
    const UPRIGHT: Self = Self { is_upright: true };

    fn size(self) -> (f64, f64) {
        let (short, long) = A4_MM;
        if self.is_upright {
            (short, long)
        } else {
            (long, short)
        }
    }

    fn margins(self) -> (f64, f64) {
        if self.is_upright {
            (SIDE_MARGIN_MM, LONG_MARGIN_MM)
        } else {
            (LONG_MARGIN_MM, SIDE_MARGIN_MM)
        }
    }

    /// The part of the sheet for the drawing.
    pub fn area(self) -> Bounds {
        let ((width, height), (side, end)) = (self.size(), self.margins());
        Bounds {
            min: (side, end + FOOTER_MM),
            max: (width - side, height - end),
        }
    }

    /// A sheet with the line to check the print, and with a text above it.
    pub fn page(self, title: &str, hint: &str) -> Page {
        let (width, height) = self.size();
        let (side, end) = self.margins();
        let mut footer = Drawing::default();
        footer.add(check_line(true), (side, end));
        let x = side + CHECK_LENGTH_MM + 3.0;
        footer.text((x, end + 4.5), SMALL_TEXT_MM, title);
        footer.text((x, end + 0.5), 2.3, hint);
        let mut page = Page::new(width, height);
        page.draw(&footer, (0.0, 0.0), 1.0);
        page
    }
}

/// A ruler of 100 mm from the zero point to the right or up.
pub(super) fn check_line(is_horizontal: bool) -> Drawing {
    let mut drawing = Drawing::default();
    let place = |along: f64, across: f64| {
        if is_horizontal {
            (along, across)
        } else {
            (-across, along)
        }
    };
    let mut line = |points: [Point; 2]| {
        let points = points.map(|(along, across)| place(along, across));
        drawing.line(Layer::Labels, points.to_vec());
    };
    line([(0.0, 0.0), (CHECK_LENGTH_MM, 0.0)]);
    for i in 0..=10 {
        let at = f64::from(i) * CHECK_LENGTH_MM / 10.0;
        line([(at, 0.0), (at, if i % 5 == 0 { 3.0 } else { 2.0 })]);
    }
    let label_at = if is_horizontal {
        (2.0, 3.5)
    } else {
        (1.5, 52.0)
    };
    drawing.text(label_at, SMALL_TEXT_MM, "100 mm");
    drawing
}

struct Grid {
    paper: Paper,
    bounds: Bounds,
    columns: usize,
    rows: usize,
}

impl Grid {
    fn new(paper: Paper, bounds: Bounds) -> Self {
        let (width, height) = Self::step_of(paper);
        let count =
            |length: f64, step: f64| ((length - OVERLAP_MM) / step).ceil().max(1.0) as usize;
        Self {
            paper,
            bounds,
            columns: count(bounds.width(), width),
            rows: count(bounds.height(), height),
        }
    }

    fn step_of(paper: Paper) -> (f64, f64) {
        let area = paper.area();
        (area.width() - OVERLAP_MM, area.height() - OVERLAP_MM)
    }

    /// What a sheet shows, in the drawing. The first row is at the top.
    fn area(&self, column: usize, row: usize) -> Bounds {
        let ((step_x, step_y), area) = (Self::step_of(self.paper), self.paper.area());
        let x = self.bounds.min.0 + column as f64 * step_x;
        let y = self.bounds.max.1 - row as f64 * step_y;
        Bounds {
            min: (x, y - area.height()),
            max: (x + area.width(), y),
        }
    }

    /// The sheet without the strips that belong to the neighbors.
    fn own_area(&self, column: usize, row: usize) -> Bounds {
        let half = OVERLAP_MM / 2.0;
        let mut area = self.area(column, row);
        if column > 0 {
            area.min.0 += half;
        }
        if column + 1 < self.columns {
            area.max.0 -= half;
        }
        if row + 1 < self.rows {
            area.min.1 += half;
        }
        if row > 0 {
            area.max.1 -= half;
        }
        area
    }

    /// Columns and rows of the sheets that are not blank.
    fn sheets(&self, drawing: &Drawing) -> Vec<(usize, usize)> {
        let all = (0..self.rows).flat_map(|row| (0..self.columns).map(move |column| (column, row)));
        all.filter(|&(column, row)| drawing.touches(&self.own_area(column, row)))
            .collect()
    }

    /// The seams of a sheet: crosses on all, and a line to cut on the left and at the top.
    fn marks(&self, column: usize, row: usize) -> Drawing {
        let mut marks = Drawing::default();
        let (area, own) = (self.area(column, row), self.own_area(column, row));
        let mut cross = |x: f64, y: f64| {
            let half = CROSS_MM / 2.0;
            marks.line(Layer::Breaks, vec![(x - half, y), (x + half, y)]);
            marks.line(Layer::Breaks, vec![(x, y - half), (x, y + half)]);
        };
        // Neighbors have the same area in the other direction, so their crosses meet.
        let quarters = |from: f64, to: f64| [0.25, 0.75].map(|part| from + part * (to - from));
        for y in quarters(area.min.1, area.max.1) {
            if column > 0 {
                cross(own.min.0, y);
            }
            if column + 1 < self.columns {
                cross(own.max.0, y);
            }
        }
        for x in quarters(area.min.0, area.max.0) {
            if row > 0 {
                cross(x, own.max.1);
            }
            if row + 1 < self.rows {
                cross(x, own.min.1);
            }
        }
        if column > 0 {
            let x = own.min.0;
            marks.line(Layer::Marks, vec![(x, area.min.1), (x, area.max.1)]);
        }
        if row > 0 {
            let y = own.max.1;
            marks.line(Layer::Marks, vec![(area.min.0, y), (area.max.0, y)]);
        }
        marks
    }

    fn overview(&self, drawing: &Drawing, sheets: &[(usize, usize)], labels: &PlanLabels) -> Page {
        let paper = Paper::LANDSCAPE;
        let mut page = paper.page(&labels.title, &labels.print_hint);
        let area = paper.area();
        let area_part = |from: f64, to: f64| 0.45 * (to - from);
        let mut grid = Drawing::default();
        for (i, &(column, row)) in sheets.iter().enumerate() {
            let Bounds { min, max } = self.own_area(column, row);
            let corners = vec![min, (max.0, min.1), max, (min.0, max.1)];
            grid.outline(Layer::Marks, corners);
            let middle = (
                min.0 + area_part(min.0, max.0),
                min.1 + area_part(min.1, max.1),
            );
            grid.text(middle, 5.0, (i + 1).to_string());
        }
        const TEXT_ROOM_MM: f64 = 20.0;
        let whole = grid.bounds();
        let scale = (area.width() / whole.width())
            .min((area.height() - TEXT_ROOM_MM) / whole.height())
            .min(1.0);
        let top = area.max.1 - TEXT_ROOM_MM;
        let origin = (area.min.0 - whole.min.0 * scale, top - whole.max.1 * scale);
        page.draw(&grid, origin, scale);
        let lines_only = Drawing {
            texts: Vec::new(),
            ..drawing.clone()
        };
        page.draw(&lines_only, origin, scale);

        let mut texts = Drawing::default();
        texts.text((area.min.0, area.max.1 - 5.0), 5.0, labels.overview.clone());
        texts.text(
            (area.min.0, area.max.1 - 12.0),
            SMALL_TEXT_MM,
            labels.glue_hint.clone(),
        );
        page.draw(&texts, (0.0, 0.0), 1.0);
        page
    }
}

/// The sheets of a drawing. More than one get an overview as the first page.
pub(super) fn sheets(drawing: &Drawing, labels: &PlanLabels) -> Vec<Page> {
    let bounds = drawing.bounds();
    let grids = [Paper::LANDSCAPE, Paper::UPRIGHT].map(|paper| {
        let grid = Grid::new(paper, bounds);
        let sheets = grid.sheets(drawing);
        (grid, sheets)
    });
    let [landscape, upright] = grids;
    let (grid, sheets) = if upright.1.len() < landscape.1.len() {
        upright
    } else {
        landscape
    };

    let mut pages = Vec::new();
    if sheets.len() > 1 {
        pages.push(grid.overview(drawing, &sheets, labels));
    }
    let on_page = grid.paper.area();
    for (i, &(column, row)) in sheets.iter().enumerate() {
        let title = format!(
            "{} {}/{} · {}",
            labels.sheet,
            i + 1,
            sheets.len(),
            labels.title
        );
        let mut page = grid.paper.page(&title, &labels.print_hint);
        let shown = grid.area(column, row);
        let origin = (on_page.min.0 - shown.min.0, on_page.min.1 - shown.min.1);
        page.draw_clipped(drawing, origin, &on_page);
        page.draw_clipped(&grid.marks(column, row), origin, &on_page);
        pages.push(page);
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHOLE: Bounds = Bounds {
        min: (0.0, 0.0),
        max: (1000.0, 600.0),
    };

    #[test]
    fn the_sheets_cover_the_drawing_without_gaps() {
        for paper in [Paper::LANDSCAPE, Paper::UPRIGHT] {
            let grid = Grid::new(paper, WHOLE);
            for column in 1..grid.columns {
                let (left, right) = (grid.own_area(column - 1, 0), grid.own_area(column, 0));
                assert!((left.max.0 - right.min.0).abs() < 1e-9);
            }
            for row in 1..grid.rows {
                let (upper, lower) = (grid.own_area(0, row - 1), grid.own_area(0, row));
                assert!((upper.min.1 - lower.max.1).abs() < 1e-9);
            }
            let last = grid.own_area(grid.columns - 1, grid.rows - 1);
            assert!(last.max.0 >= WHOLE.max.0 && last.min.1 <= WHOLE.min.1);
        }
    }

    #[test]
    fn crosses_of_neighbors_lie_at_the_same_place() {
        let grid = Grid::new(Paper::LANDSCAPE, WHOLE);
        let crosses = |column, row, at: fn(&Bounds) -> f64, axis: fn(&Point) -> f64| {
            let seam = at(&grid.own_area(column, row));
            let lines = grid.marks(column, row).lines.into_iter();
            let lines = lines.filter(|line| line.layer == Layer::Breaks);
            let mut on_seam: Vec<_> = lines
                .filter(|line| line.points.iter().all(|p| (axis(p) - seam).abs() < 1e-9))
                .map(|line| line.points)
                .collect();
            on_seam.sort_by(|a, b| a.partial_cmp(b).unwrap());
            on_seam
        };
        let left = crosses(0, 0, |b| b.max.0, |p| p.0);
        assert_eq!(left.len(), 2);
        assert_eq!(left, crosses(1, 0, |b| b.min.0, |p| p.0));
        let upper = crosses(0, 0, |b| b.min.1, |p| p.1);
        assert_eq!(upper.len(), 2);
        assert_eq!(upper, crosses(0, 1, |b| b.max.1, |p| p.1));
    }

    #[test]
    fn blank_sheets_are_left_out() {
        let mut drawing = Drawing::default();
        drawing.line(Layer::Outline, vec![(0.0, 0.0), (1000.0, 0.0)]);
        drawing.line(Layer::Outline, vec![(0.0, 0.0), (0.0, 600.0)]);
        let grid = Grid::new(Paper::LANDSCAPE, WHOLE);
        assert_eq!(grid.sheets(&drawing).len(), grid.columns + grid.rows - 1);
    }
}
