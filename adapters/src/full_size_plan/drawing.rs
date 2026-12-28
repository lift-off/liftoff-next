/// In mm. The y axis points up, on the paper and in CAD programs.
pub(super) type Point = (f64, f64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Layer {
    Outline,
    Breaks,
    QuarterChord,
    Spar,
    Airfoils,
    Marks,
    Labels,
}

impl Layer {
    pub const ALL: [Self; 7] = [
        Self::Outline,
        Self::Breaks,
        Self::QuarterChord,
        Self::Spar,
        Self::Airfoils,
        Self::Marks,
        Self::Labels,
    ];
}

#[derive(Debug, Clone)]
pub(super) struct Line {
    pub layer: Layer,
    pub points: Vec<Point>,
    pub is_closed: bool,
}

#[derive(Debug, Clone)]
pub(super) struct Text {
    /// Left end of the baseline.
    pub at: Point,
    pub height_mm: f64,
    pub text: String,
}

impl Text {
    /// On the safe side, because nothing here knows the font.
    pub fn width_mm(&self) -> f64 {
        const WIDTH_PER_HEIGHT: f64 = 0.56;
        self.text.chars().count() as f64 * self.height_mm * WIDTH_PER_HEIGHT
    }

    fn bounds(&self) -> Bounds {
        let (x, y) = self.at;
        Bounds {
            min: (x, y - 0.25 * self.height_mm),
            max: (x + self.width_mm(), y + self.height_mm),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct Drawing {
    pub lines: Vec<Line>,
    pub texts: Vec<Text>,
}

impl Drawing {
    pub fn line(&mut self, layer: Layer, points: Vec<Point>) {
        self.lines.push(Line {
            layer,
            points,
            is_closed: false,
        });
    }

    pub fn outline(&mut self, layer: Layer, points: Vec<Point>) {
        self.lines.push(Line {
            layer,
            points,
            is_closed: true,
        });
    }

    pub fn text(&mut self, at: Point, height_mm: f64, text: impl Into<String>) {
        self.texts.push(Text {
            at,
            height_mm,
            text: text.into(),
        });
    }

    /// Puts another drawing into this one.
    pub fn add(&mut self, other: Self, offset: Point) {
        let moved = |p: Point| (p.0 + offset.0, p.1 + offset.1);
        self.lines.extend(other.lines.into_iter().map(|line| Line {
            points: line.points.into_iter().map(moved).collect(),
            ..line
        }));
        self.texts.extend(other.texts.into_iter().map(|text| Text {
            at: moved(text.at),
            ..text
        }));
    }

    pub fn bounds(&self) -> Bounds {
        let points = self.lines.iter().flat_map(|line| &line.points);
        let of_lines = points.map(|&p| Bounds { min: p, max: p });
        let all = of_lines.chain(self.texts.iter().map(Text::bounds));
        all.reduce(Bounds::including).unwrap_or_default()
    }

    /// Whether a line or a text runs through the rectangle.
    pub fn touches(&self, area: &Bounds) -> bool {
        let crosses = |line: &Line| {
            let next = line.points.iter().cycle().skip(1);
            let count = line.points.len() - usize::from(!line.is_closed);
            let mut pairs = line.points.iter().zip(next).take(count);
            pairs.any(|(&from, &to)| area.is_crossed_by(from, to))
        };
        self.lines.iter().any(crosses) || self.texts.iter().any(|t| area.overlaps(&t.bounds()))
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Bounds {
    pub min: Point,
    pub max: Point,
}

impl Bounds {
    pub fn width(&self) -> f64 {
        self.max.0 - self.min.0
    }

    pub fn height(&self) -> f64 {
        self.max.1 - self.min.1
    }

    fn including(self, other: Self) -> Self {
        Self {
            min: (self.min.0.min(other.min.0), self.min.1.min(other.min.1)),
            max: (self.max.0.max(other.max.0), self.max.1.max(other.max.1)),
        }
    }

    fn overlaps(&self, other: &Self) -> bool {
        self.min.0 < other.max.0
            && other.min.0 < self.max.0
            && self.min.1 < other.max.1
            && other.min.1 < self.max.1
    }

    /// Clips the line at the four sides, after Liang and Barsky.
    fn is_crossed_by(&self, from: Point, to: Point) -> bool {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let sides = [
            (-dx, from.0 - self.min.0),
            (dx, self.max.0 - from.0),
            (-dy, from.1 - self.min.1),
            (dy, self.max.1 - from.1),
        ];
        let (mut start, mut end) = (0.0_f64, 1.0_f64);
        for (step, room) in sides {
            if step == 0.0 {
                if room < 0.0 {
                    return false;
                }
            } else if step < 0.0 {
                start = start.max(room / step);
            } else {
                end = end.min(room / step);
            }
        }
        start <= end
    }
}
