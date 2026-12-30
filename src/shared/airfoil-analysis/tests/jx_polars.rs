//! Compares with the polars of the JX library, which come from the original NeuralFoil.

use liftoff_airfoil_analysis::{AirfoilAnalysis, FlowConditions};

/// One airfoil of each family.
const AIRFOILS: [&str; 8] = [
    include_str!("../../../../data/airfoils/jx/JX-Fe/JX-Fe-150.liftoff"),
    include_str!("../../../../data/airfoils/jx/JX-GP4/JX-GP4-55.liftoff"),
    include_str!("../../../../data/airfoils/jx/JX-GS3/JX-GS3-100.liftoff"),
    include_str!("../../../../data/airfoils/jx/JX-GT3/JX-GT3-100.liftoff"),
    include_str!("../../../../data/airfoils/jx/JX-MT/JX-MT-70.liftoff"),
    include_str!("../../../../data/airfoils/jx/JX-MTW/JX-MTW-70.liftoff"),
    include_str!("../../../../data/airfoils/jx/JX-RS/JX-RS.liftoff"),
    include_str!("../../../../data/airfoils/jx/JX-ST/JX-ST-200.liftoff"),
];

struct StoredPolar {
    reynolds: f64,
    lift_and_drag: Vec<[f64; 2]>,
}

/// Relies on the layout that `build_jx_library.py` writes: one pair of numbers per line.
fn read(json: &str) -> (Vec<[f64; 2]>, Vec<StoredPolar>) {
    let (mut coordinates, mut polars) = (Vec::new(), Vec::<StoredPolar>::new());
    for line in json.lines().map(|line| line.trim().trim_end_matches(',')) {
        if let Some(reynolds) = line.strip_prefix("\"reynolds\": ") {
            polars.push(StoredPolar {
                reynolds: reynolds.parse().unwrap(),
                lift_and_drag: Vec::new(),
            });
        } else if let Some(pair) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let (a, b) = pair.split_once(", ").unwrap();
            let pair = [a.parse().unwrap(), b.parse().unwrap()];
            match polars.last_mut() {
                Some(polar) => polar.lift_and_drag.push(pair),
                None => coordinates.push(pair),
            }
        }
    }
    (coordinates, polars)
}

#[test]
fn reproduces_the_stored_polars() {
    for json in AIRFOILS {
        let (coordinates, stored) = read(json);
        assert_eq!(stored.len(), 24);
        let reynolds: Vec<f64> = stored.iter().map(|polar| polar.reynolds).collect();
        let computed = AirfoilAnalysis::new(&coordinates)
            .unwrap()
            .polars(&reynolds, &FlowConditions::default());
        for (computed, stored) in computed.iter().zip(&stored) {
            assert_eq!(computed.reynolds, stored.reynolds);
            assert_eq!(computed.points.len(), stored.lift_and_drag.len());
            for (point, [lift, drag]) in computed.points.iter().zip(&stored.lift_and_drag) {
                assert!((point.coefficients.lift_coefficient - lift).abs() < 1.5e-4);
                assert!((point.coefficients.drag_coefficient - drag).abs() < 1.5e-5);
            }
        }
    }
}
