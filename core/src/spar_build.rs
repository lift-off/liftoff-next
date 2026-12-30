//! Which rovings to cut for a carbon spar, and which of them already lie in it.

use crate::spar::SparStation;
use crate::units::Millimeters;

/// As exactly as a roving can be cut and laid by hand.
const MAX_SHORTFALL_MM: f64 = 10.0;

/// Rovings with the same length for one cap of one wing half. They start at the center line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RovingCut {
    pub length_mm: Millimeters,
    pub count: u32,
}

/// The rovings that lie in one cap.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LaidRovings {
    /// For each [`RovingCut`] the lengths that count for it.
    pub by_cut: Vec<Vec<Millimeters>>,
    /// Too short for the rovings that are missing, or more than the cap needs.
    pub unused: Vec<Millimeters>,
}

/// The longest rovings come first.
///
/// The spar needs the rovings of a station until the next station, so a roving ends one station
/// after the last one that needs it.
pub fn roving_cuts(stations: &[SparStation], half_span: Millimeters) -> Vec<RovingCut> {
    let highest = stations.iter().map(|s| s.roving_count).max().unwrap_or(0);
    let mut cuts: Vec<RovingCut> = Vec::new();
    for number in 1..=highest {
        let last = stations.iter().rposition(|s| s.roving_count >= number);
        let end = last
            .and_then(|last| stations.get(last + 1))
            .map_or(half_span.0, |next| next.position_mm.0.min(half_span.0));
        let length_mm = Millimeters(whole_mm_up(end));
        match cuts.last_mut() {
            Some(cut) if cut.length_mm == length_mm => cut.count += 1,
            _ => cuts.push(RovingCut {
                length_mm,
                count: 1,
            }),
        }
    }
    cuts
}

/// Each roving counts for the longest cut that it is long enough for and that is not complete yet.
pub fn laid_rovings(cuts: &[RovingCut], laid: &[Millimeters]) -> LaidRovings {
    let mut rest = laid.to_vec();
    rest.sort_by(|a, b| b.0.total_cmp(&a.0));
    let by_cut = cuts
        .iter()
        .map(|cut| {
            let is_long_enough = |l: &&Millimeters| l.0 >= cut.length_mm.0 - MAX_SHORTFALL_MM;
            let fitting = rest.iter().take_while(is_long_enough).count();
            rest.drain(..fitting.min(cut.count as usize)).collect()
        })
        .collect();
    LaidRovings {
        by_cut,
        unused: rest,
    }
}

/// How many of the rovings pass this place.
pub fn rovings_at(position: Millimeters, laid: &[Millimeters]) -> u32 {
    laid.iter().filter(|length| length.0 > position.0).count() as u32
}

/// Rounding errors must not add a millimeter.
fn whole_mm_up(length: f64) -> f64 {
    (length - 1e-6).ceil()
}
