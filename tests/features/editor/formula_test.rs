use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    AnimationEditing, Expression, Formula, FormulaTarget, MotionProblemKind as Kind, MotionText,
    OwnAnimation, Pose,
};

fn own(text: &str) -> OwnAnimation {
    MotionText::read(text).unwrap()
}

fn problem(text: &str) -> Kind {
    MotionText::read(text).unwrap_err()[0].kind.clone()
}

/// What a calculation gives, seen in `x`.
fn value(formula: &str, time: f32) -> f32 {
    own(&format!("x = {formula}")).pose(time).offset.x * 100.0
}

#[test]
fn it_calculates_in_the_right_order() {
    for (formula, result) in [
        ("1 + 2 * 3", 7.0),
        ("(1 + 2) * 3", 9.0),
        ("10 - 3 - 2", 5.0),
        ("2 ^ 3 ^ 2", 512.0),
        ("-2 ^ 2", -4.0),
        ("2 * -3", -6.0),
        ("8 / 4 / 2", 1.0),
        ("20% + 5", 25.0),
        ("t * 100", 50.0),
        ("sin(90) + cos(0)", 2.0),
        ("max(3, min(9, 5))", 5.0),
        ("mod(-1, 4)", 3.0),
        ("if(t > 0.4, 7, 8)", 7.0),
        ("clamp(50, 0, 20)", 20.0),
        ("abs(-3) + floor(2.9) + sqrt(16)", 9.0),
    ] {
        assert!((value(formula, 0.5) - result).abs() < 0.01, "{formula}: {}", value(formula, 0.5));
    }
}

#[test]
fn names_and_steps_go_together() {
    let text = "0%: y 0%\n100%: y 100%, curva constante\nfuerza = 10 * (1 - t)\n\
                siempre: y = y + fuerza";
    let own = own(text);
    assert!((own.pose(0.0).offset.y - 0.1).abs() < 0.001);
    assert!((own.pose(0.5).offset.y - 0.55).abs() < 0.001);
}

#[test]
fn it_repeats_and_ends_where_it_should() {
    let own = own("repeat 4\n0%: turn 0\n100%: turn 90, curve constant");
    let turn = |time: f32| own.pose(time).turn.to_degrees();
    assert!((turn(0.125) - 45.0).abs() < 0.01);
    assert!((turn(0.625) - 45.0).abs() < 0.01);
    assert!((turn(1.0) - 90.0).abs() < 0.01);
}

#[test]
fn what_is_written_reads_the_same_in_every_language() {
    let own = own("repite 3\n0%: ancho 50%\nb = si(t < 0.5, azar(t * 9), -(2 - 3) ^ 2)\n\
                   y = (1 + b) * -3 - (4 - 5) / 2\ngira = resto(t * 720, 360)\n\
                   opacidad = 2 ^ (3 ^ 2) - (2 ^ 3) ^ 2");
    for language in AppLanguage::ALL {
        let text = MotionText::write(&own, language.texts());
        assert_eq!(MotionText::read(&text).unwrap(), own, "{text}");
    }
}

#[test]
fn a_mistake_is_explained() {
    assert_eq!(problem("y = 3 +"), Kind::Unfinished);
    assert_eq!(problem("y = (3 + 1"), Kind::NotClosed);
    assert_eq!(problem("y = 3 3"), Kind::Unexpected("3".into()));
    assert_eq!(problem("y = 3 $ 1"), Kind::Unexpected("$".into()));
    assert_eq!(problem("t = 3"), Kind::Unexpected("t".into()));
    assert_eq!(problem("y = min(3)"), Kind::Takes("min".into(), 2));
    assert_eq!(problem("y = delete(3)"), Kind::Unknown("delete".into(), None));
    assert!(matches!(problem("y = later\nlater = 1"), Kind::Unknown(..)), "it comes after");
    assert_eq!(problem("repite"), Kind::NoNumber("repite".into()));
    assert_eq!(problem("repite 90"), Kind::TooFar("repite".into()));
}

#[test]
fn it_never_breaks_and_never_goes_out_of_the_limits() {
    for formula in ["1 / 0", "0 / 0", "sqrt(-1)", "10 ^ 99", "mod(3, 0)", "(-8) ^ 0.5"] {
        for moment in [0.0, 0.3, 1.0] {
            let own = own(&format!("x = {formula}\nsize = {formula}\nopacity = {formula}"));
            assert!(own.pose(moment).is_right(), "{formula}");
        }
    }
    let deep = format!("x = {}1{}", "(".repeat(5000), ")".repeat(5000));
    assert_eq!(problem(&deep), Kind::TooMany);
    let long = format!("x = 1{}", " + 1".repeat(5000));
    assert_eq!(problem(&long), Kind::TooMany);
}

#[test]
fn a_file_that_goes_too_deep_is_not_right() {
    let mut value = Expression::Time;
    for _ in 0..60 {
        value = Expression::Minus(Box::new(value));
    }
    let formula = Formula { target: FormulaTarget::Name("a".into()), value };
    let own = OwnAnimation { formulas: vec![formula], ..OwnAnimation::default() };
    assert!(!own.is_right());
}

#[test]
fn chance_is_soft_and_always_the_same() {
    let one = own("x = 100 * noise(t * 8)");
    let mut last = one.pose(0.0).offset.x;
    let (mut low, mut high) = (last, last);
    for look in 1..=400_u16 {
        let moment = f32::from(look) / 400.0;
        let now = one.pose(moment).offset.x;
        assert!((now - last).abs() < 0.06, "it jumps at {moment}");
        assert_eq!(now, one.pose(moment).offset.x);
        (low, high, last) = (low.min(now), high.max(now), now);
    }
    assert!(high - low > 0.4, "from {low} to {high}");
}

#[test]
fn a_formula_that_flashes_is_told_too() {
    let own = own("opacity = 50 + 50 * sin(t * 360 * 8)");
    assert!(own.flashes(1.0));
    assert!(!own.flashes(5.0));
}

#[test]
fn an_animation_can_be_only_formulas_and_points_can_come_later() {
    let texts = AppLanguage::Spanish.texts();
    let mut table = AnimationEditing::new(own("y = 5 * sin(t * 360)"), texts);
    assert_eq!(table.step(), None);
    table.add_step(texts);
    assert_eq!(table.step().unwrap().at, 0.0);
    assert_eq!(table.animation.formulas.len(), 1, "the formula stays");
    assert!(table.can_remove());
    table.remove_step(texts);
    assert!(!table.can_remove());
    table.set_repeats(3, texts);
    assert!(table.code().starts_with("repite 3"), "{}", table.code());
    assert_eq!(table.animation.pose(0.0), Pose::STILL);
}
