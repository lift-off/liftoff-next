use crate::error::CalculationError;
use crate::model::Section;
use crate::units::Millimeters;

/// Right half of a wing or tail. All values in mm and mm².
#[derive(Debug, Clone)]
pub(crate) struct Planform {
    pub stations: Vec<Station>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Station {
    pub y: f64,
    pub chord: f64,
    /// Leading edge behind the leading edge of the root.
    pub leading_edge: f64,
}

pub(crate) struct ChordAt {
    pub y: f64,
    pub chord: f64,
}

impl Planform {
    pub fn new(sections: &[Section]) -> Result<Self, CalculationError> {
        if sections.len() < 2 {
            return Err(CalculationError::UnusablePlanform);
        }
        let quarter_chord_line = quarter_chord_line(sections);
        let stations = sections
            .iter()
            .zip(quarter_chord_line)
            .map(|(section, quarter_chord)| Station {
                y: section.position_mm.0,
                chord: section.chord_mm.0,
                leading_edge: quarter_chord - section.chord_mm.0 / 4.0,
            })
            .collect();
        let planform = Self { stations };
        let is_usable = planform.area() > 0.0 && planform.wingspan() > 0.0;
        if is_usable {
            Ok(planform)
        } else {
            Err(CalculationError::UnusablePlanform)
        }
    }

    pub fn root_chord(&self) -> f64 {
        self.stations[0].chord
    }

    pub fn tip(&self) -> Station {
        self.stations[self.stations.len() - 1]
    }

    pub fn wingspan(&self) -> f64 {
        2.0 * self.tip().y
    }

    pub fn aspect_ratio(&self) -> f64 {
        self.wingspan().powi(2) / self.area()
    }

    pub fn mean_chord(&self) -> f64 {
        self.area() / self.wingspan()
    }

    pub fn panels(&self) -> impl Iterator<Item = (Station, Station)> + '_ {
        self.stations.windows(2).map(|pair| (pair[0], pair[1]))
    }

    /// Both halves.
    pub fn area(&self) -> f64 {
        2.0 * self.sum(|inner, outer| (inner.chord + outer.chord) / 2.0)
    }

    /// `2 / S * integral of c² dy`
    pub fn mean_aerodynamic_chord(&self) -> f64 {
        let integral = self.sum(|inner, outer| {
            (inner.chord.powi(2) + inner.chord * outer.chord + outer.chord.powi(2)) / 3.0
        });
        2.0 * integral / self.area()
    }

    /// Area-weighted mean of the quarter-chord points, behind the leading edge of the root.
    pub fn aerodynamic_center(&self) -> f64 {
        let integral = self.sum(|inner, outer| {
            let (a, b) = (inner.quarter_chord(), outer.quarter_chord());
            (2.0 * inner.chord * a + inner.chord * b + outer.chord * a + 2.0 * outer.chord * b)
                / 6.0
        });
        2.0 * integral / self.area()
    }

    /// The place with the same area inside and outside.
    pub fn area_bisector(&self) -> ChordAt {
        let mut missing = self.area() / 4.0;
        for (inner, outer) in self.panels() {
            let width = outer.y - inner.y;
            let area = width * (inner.chord + outer.chord) / 2.0;
            if area < missing {
                missing -= area;
                continue;
            }
            let taper = (outer.chord - inner.chord) / width;
            let chord = (inner.chord.powi(2) + 2.0 * missing * taper).sqrt();
            let y = inner.y + 2.0 * missing / (inner.chord + chord);
            return ChordAt { y, chord };
        }
        let tip = self.tip();
        ChordAt {
            y: tip.y,
            chord: tip.chord,
        }
    }

    fn sum(&self, mean_of_panel: impl Fn(Station, Station) -> f64) -> f64 {
        self.panels()
            .map(|(inner, outer)| (outer.y - inner.y) * mean_of_panel(inner, outer))
            .sum()
    }
}

impl Station {
    fn quarter_chord(&self) -> f64 {
        self.leading_edge + self.chord / 4.0
    }
}

/// Sections without a sweep offset lie on a straight line between their neighbours.
fn quarter_chord_line(sections: &[Section]) -> Vec<f64> {
    let root = sections[0].chord_mm.0 / 4.0;
    let mut known = vec![(0.0, root)];
    for section in &sections[1..] {
        if let Some(Millimeters(offset)) = section.sweep_offset_mm {
            known.push((section.position_mm.0, offset + section.chord_mm.0 / 4.0));
        }
    }
    let mut line: Vec<f64> = sections
        .iter()
        .map(|s| match s.sweep_offset_mm {
            Some(Millimeters(offset)) => offset + s.chord_mm.0 / 4.0,
            None => interpolate(&known, s.position_mm.0),
        })
        .collect();
    line[0] = root;
    line
}

/// `points` hold position and value in ascending order. Outside, the nearest value counts.
pub(crate) fn interpolate(points: &[(f64, f64)], at: f64) -> f64 {
    let Some(next) = points.iter().position(|p| p.0 > at) else {
        return points[points.len() - 1].1;
    };
    if next == 0 {
        return points[0].1;
    }
    let (from, to) = (points[next - 1], points[next]);
    from.1 + (to.1 - from.1) * (at - from.0) / (to.0 - from.0)
}
