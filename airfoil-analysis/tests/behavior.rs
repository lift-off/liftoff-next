use liftoff_airfoil_analysis::{AirfoilAnalysis, FlowConditions, InvalidCoordinates};

const SYMMETRIC: [[f64; 2]; 9] = [
    [1.0, 0.0],
    [0.7, 0.035],
    [0.3, 0.055],
    [0.05, 0.03],
    [0.0, 0.0],
    [0.05, -0.03],
    [0.3, -0.055],
    [0.7, -0.035],
    [1.0, 0.0],
];

#[test]
fn symmetric_airfoil_has_no_lift_and_no_moment_at_zero_angle() {
    let analysis = AirfoilAnalysis::new(&SYMMETRIC).unwrap();
    let result = analysis.coefficients(&[(0.0, 200_000.0)], &FlowConditions::default())[0];
    assert!(result.lift_coefficient.abs() < 1e-6);
    assert!(result.moment_coefficient.abs() < 1e-6);
    assert!((result.transition_upper - result.transition_lower).abs() < 1e-6);
}

#[test]
fn many_cases_at_once_give_the_same_as_one_by_one() {
    let analysis = AirfoilAnalysis::new(&SYMMETRIC).unwrap();
    let flow = FlowConditions::default();
    let cases: Vec<(f64, f64)> = (0..70)
        .map(|i| (f64::from(i) * 0.1, 50_000.0 + 1000.0 * f64::from(i)))
        .collect();
    let together = analysis.coefficients(&cases, &flow);
    for (case, result) in cases.iter().zip(together) {
        assert_eq!(analysis.coefficients(&[*case], &flow), [result]);
    }
}

#[test]
fn rejects_coordinates_that_are_no_airfoil() {
    let reject = |coordinates: &[[f64; 2]]| AirfoilAnalysis::new(coordinates).unwrap_err();
    assert_eq!(reject(&SYMMETRIC[..2]), InvalidCoordinates::TooFewPoints);
    assert_eq!(
        reject(&[[1.0, 0.0], [0.0, f64::NAN], [1.0, 0.0]]),
        InvalidCoordinates::NotFinite
    );
    assert_eq!(
        reject(&[[1.0, 0.0], [0.5, 0.0], [0.0, 0.0]]),
        InvalidCoordinates::NoArea
    );
    assert_eq!(reject(&SYMMETRIC[..7]), InvalidCoordinates::OpenContour);
}

#[test]
#[should_panic(expected = "Reynolds number")]
fn panics_without_a_positive_reynolds_number() {
    let analysis = AirfoilAnalysis::new(&SYMMETRIC).unwrap();
    analysis.coefficients(&[(0.0, 0.0)], &FlowConditions::default());
}
