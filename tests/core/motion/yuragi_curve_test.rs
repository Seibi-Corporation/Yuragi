use yuragi::core::motion::YuragiCurve;

const PRESETS: [YuragiCurve; 6] = [
    YuragiCurve::LINEAR,
    YuragiCurve::EASE_IN,
    YuragiCurve::EASE_OUT,
    YuragiCurve::EASE_IN_OUT,
    YuragiCurve::OVERSHOOT,
    YuragiCurve::ANTICIPATE,
];

#[test]
fn every_curve_starts_at_nothing_and_ends_at_all() {
    for curve in PRESETS {
        assert!(curve.at(0.0).abs() < 0.001 && (curve.at(1.0) - 1.0).abs() < 0.001, "{curve:?}");
        assert_eq!(curve, curve.within_limits());
    }
}

#[test]
fn each_one_moves_as_its_name_says() {
    let half = |curve: YuragiCurve| curve.at(0.5);
    assert!((half(YuragiCurve::LINEAR) - 0.5).abs() < 0.01);
    assert!(half(YuragiCurve::EASE_IN) < 0.35);
    assert!(half(YuragiCurve::EASE_OUT) > 0.65);
    assert!((half(YuragiCurve::EASE_IN_OUT) - 0.5).abs() < 0.01);
    let moments = || (0..=50_u8).map(|step| f32::from(step) / 50.0);
    assert!(moments().any(|time| YuragiCurve::OVERSHOOT.at(time) > 1.02));
    assert!(moments().any(|time| YuragiCurve::ANTICIPATE.at(time) < -0.02));
}

#[test]
fn a_handle_never_goes_back_in_time() {
    let wild = YuragiCurve::new([-3.0, 9.0], [2.0, -9.0]).within_limits();
    assert_eq!(wild.start, [0.0, YuragiCurve::HIGHEST]);
    assert_eq!(wild.end, [1.0, YuragiCurve::LOWEST]);
    assert!(!YuragiCurve::new([f32::NAN, 0.0], [1.0, 1.0]).is_finite());
}
