//! How far the user has come with laying the rovings of the spar.

use liftoff_adapters::liftoff_file::{RovingCut, SparBuild};
use liftoff_core::model::{SparConstruction, Variant};
use liftoff_core::spar::Spar;
use liftoff_core::spar_build::{self, laid_rovings, roving_cuts, rovings_at};
use liftoff_core::units::Millimeters;
use serde::Serialize;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RovingBuild {
    /// For one cap of one wing half, the longest first. All four caps need the same.
    pub cuts: Vec<RovingCut>,
    pub count_per_cap: u32,
    /// Always all four, in the order of [`WingSparCap`].
    pub caps: Vec<CapBuild>,
    /// The model needs other rovings than the user last confirmed.
    pub is_changed: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapBuild {
    pub cap: WingSparCap,
    /// For each of the cuts, the lengths of the rovings that count for it.
    pub laid_mm: Vec<Vec<f64>>,
    /// Without the unused ones.
    pub laid_count: u32,
    /// Lie in the cap, but are too short for what is missing or more than it needs.
    pub unused_mm: Vec<f64>,
    /// For each station of the spar, never more than it needs.
    pub laid_at_stations: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WingSparCap {
    LeftUpper,
    LeftLower,
    RightUpper,
    RightLower,
}

/// `None` if the spar has no rovings.
pub fn roving_build(
    variant: &Variant,
    spar: &Spar,
    build: Option<&SparBuild>,
) -> Option<RovingBuild> {
    if variant.spar.construction == Some(SparConstruction::Pine) {
        return None;
    }
    let half_span = variant.wing.sections.last()?.position_mm;
    let needed = roving_cuts(&spar.stations, half_span);
    if needed.is_empty() {
        return None;
    }
    let cuts: Vec<_> = needed
        .iter()
        .map(|cut| RovingCut {
            length_mm: cut.length_mm.0,
            count: cut.count,
        })
        .collect();
    let cap = |cap, laid: fn(&SparBuild) -> &Vec<f64>| {
        cap_build(cap, spar, &needed, build.map_or(&[], |b| laid(b)))
    };
    Some(RovingBuild {
        count_per_cap: cuts.iter().map(|cut| cut.count).sum(),
        caps: vec![
            cap(WingSparCap::LeftUpper, |b| &b.left_upper_laid_mm),
            cap(WingSparCap::LeftLower, |b| &b.left_lower_laid_mm),
            cap(WingSparCap::RightUpper, |b| &b.right_upper_laid_mm),
            cap(WingSparCap::RightLower, |b| &b.right_lower_laid_mm),
        ],
        is_changed: build.is_some_and(|b| b.confirmed_cuts != cuts),
        cuts,
    })
}

fn cap_build(
    cap: WingSparCap,
    spar: &Spar,
    cuts: &[spar_build::RovingCut],
    laid: &[f64],
) -> CapBuild {
    let in_mm = |lengths: &Vec<Millimeters>| lengths.iter().map(|l| l.0).collect::<Vec<_>>();
    let laid: Vec<_> = laid.iter().copied().map(Millimeters).collect();
    let sorted = laid_rovings(cuts, &laid);
    let at_station =
        |s: &liftoff_core::spar::SparStation| rovings_at(s.position_mm, &laid).min(s.roving_count);
    CapBuild {
        cap,
        laid_count: sorted.by_cut.iter().map(|laid| laid.len() as u32).sum(),
        laid_mm: sorted.by_cut.iter().map(in_mm).collect(),
        unused_mm: in_mm(&sorted.unused),
        laid_at_stations: spar.stations.iter().map(at_station).collect(),
    }
}

#[cfg(test)]
mod tests {
    use liftoff_core::model::CalculationMode;

    use super::*;
    use crate::calculation::{SparResult, design_model};
    use crate::samples;
    use crate::test_support::first_variant;

    /// The spar of the first sample after a change of its variant.
    fn spar_after(change: impl FnOnce(&mut liftoff_adapters::liftoff_file::Variant)) -> SparResult {
        let mode = CalculationMode::Modern;
        let (mut variant, airfoils) = first_variant(samples::files().swap_remove(0), mode);
        change(&mut variant);
        design_model(&variant, &airfoils, mode).spar.unwrap()
    }

    fn started() -> SparBuild {
        let build = spar_after(|_| {}).roving_build.unwrap();
        SparBuild {
            confirmed_cuts: build.cuts,
            ..SparBuild::default()
        }
    }

    #[test]
    fn complete_caps_have_what_every_station_needs() {
        let mut build = started();
        let cuts = build.confirmed_cuts.iter();
        build.left_upper_laid_mm = cuts
            .flat_map(|cut| vec![cut.length_mm; cut.count as usize])
            .collect();
        let spar = spar_after(|variant| variant.spar_build = Some(build));
        let needed: Vec<_> = spar.stations.iter().map(|s| s.roving_count).collect();
        let build = spar.roving_build.unwrap();
        assert!(!build.is_changed);
        assert_eq!(build.count_per_cap, needed[0]);
        assert_eq!(build.caps[0].laid_count, needed[0]);
        assert_eq!(build.caps[0].laid_at_stations, needed);
        assert!(build.caps[1..].iter().all(|cap| cap.laid_count == 0));
    }

    #[test]
    fn a_higher_load_changes_the_rovings_and_keeps_the_laid_ones() {
        let mut build = started();
        build.right_lower_laid_mm = vec![build.confirmed_cuts[0].length_mm];
        let changed = spar_after(|variant| {
            variant.spar_build = Some(build);
            let spar = variant.spar.get_or_insert_default();
            spar.max_speed_m_per_s = Some(spar.max_speed_m_per_s.unwrap_or(40.0) + 5.0);
        });
        let build = changed.roving_build.unwrap();
        assert!(build.is_changed);
        assert_eq!(build.caps[3].laid_count, 1);
    }

    #[test]
    fn a_pine_spar_has_no_rovings() {
        let spar = spar_after(|variant| {
            let spar = variant.spar.get_or_insert_default();
            spar.construction = Some(liftoff_adapters::liftoff_file::SparConstruction::Pine);
            spar.max_speed_m_per_s = Some(15.0);
        });
        assert_eq!(spar.roving_build, None);
    }
}
