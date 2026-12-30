//! Compares with the original NeuralFoil. The reference comes from
//! `tools/airfoils/build_neuralfoil_reference.py`.

use liftoff_airfoil_analysis::{AirfoilAnalysis, FlowConditions};

struct Case {
    airfoil: String,
    points: Vec<[f64; 2]>,
    flow: FlowConditions,
    angle_and_reynolds: (f64, f64),
    expected: [f64; 6],
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    let mut airfoil = String::new();
    let mut points = Vec::new();
    let mut flow = FlowConditions::default();
    for line in include_str!("neuralfoil_reference.txt").lines() {
        let (keyword, rest) = line.split_once(' ').unwrap();
        if keyword == "airfoil" {
            airfoil = rest.to_string();
            points.clear();
            continue;
        }
        let numbers: Vec<f64> = rest.split(' ').map(|n| n.parse().unwrap()).collect();
        match (keyword, numbers.as_slice()) {
            ("point", &[x, y]) => points.push([x, y]),
            ("flow", &[critical_amplification, upper, lower]) => {
                flow = FlowConditions {
                    critical_amplification,
                    forced_transition_upper: upper,
                    forced_transition_lower: lower,
                }
            }
            ("result", &[angle, reynolds, ref expected @ ..]) => cases.push(Case {
                airfoil: airfoil.clone(),
                points: points.clone(),
                flow,
                angle_and_reynolds: (angle, reynolds),
                expected: expected.try_into().unwrap(),
            }),
            _ => panic!("unknown line: {line}"),
        }
    }
    cases
}

#[test]
fn matches_the_original() {
    let cases = cases();
    assert_eq!(cases.len(), 7 * 3 * 4 * 6);
    for case in cases {
        let result = AirfoilAnalysis::new(&case.points)
            .unwrap()
            .coefficients(&[case.angle_and_reynolds], &case.flow)[0];
        let [confidence, lift, drag, moment, upper, lower] = case.expected;
        for (name, actual, expected, tolerance) in [
            ("confidence", result.confidence, confidence, 2e-4),
            ("lift", result.lift_coefficient, lift, 1e-4),
            ("drag", result.drag_coefficient, drag, 2e-4 * drag),
            ("moment", result.moment_coefficient, moment, 1e-5),
            ("upper transition", result.transition_upper, upper, 1e-4),
            ("lower transition", result.transition_lower, lower, 1e-4),
        ] {
            assert!(
                (actual - expected).abs() <= tolerance,
                "{name} of {} at {:?}, {:?}: {actual} instead of {expected}",
                case.airfoil,
                case.angle_and_reynolds,
                case.flow,
            );
        }
    }
}
