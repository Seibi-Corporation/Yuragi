use yuragi::core::motion::YuragiCurve;
use yuragi::features::editor::{Animation, Pose, Recipe};

#[test]
fn every_recipe_moves_and_ends_as_it_was() {
    for recipe in Recipe::ALL {
        let animation = Animation { curve: YuragiCurve::LINEAR, ..Animation::new(recipe, 1.0) };
        assert_eq!(Pose::of(&animation, 1.0), Pose::STILL, "{recipe:?}");
        assert!(animation.is_right(), "{recipe:?}");
        let near = Pose::of(&animation, 0.999);
        let far = (near.offset.length() + (near.scale - Pose::STILL.scale).length()).abs();
        assert!(far < 0.05 && near.opacity > 0.95, "{recipe:?} jumps at the end: {near:?}");
        let moves =
            (1..20_u8).any(|step| Pose::of(&animation, f32::from(step) / 20.0) != Pose::STILL);
        assert!(moves, "{recipe:?}");
    }
}

#[test]
fn a_wild_curve_never_asks_for_the_impossible() {
    let curve = YuragiCurve::new([0.1, YuragiCurve::HIGHEST], [0.2, YuragiCurve::LOWEST]);
    for recipe in Recipe::ALL {
        for step in 0..=100_u8 {
            let animation = Animation { curve, ..Animation::new(recipe, 1.0) };
            let pose = Pose::of(&animation, f32::from(step) / 100.0);
            assert!((0.0..=1.0).contains(&pose.opacity), "{recipe:?}: {pose:?}");
            assert!(pose.scale.x >= 0.0 && pose.scale.y >= 0.0, "{recipe:?}: {pose:?}");
        }
    }
}

/// WCAG 2.3.1: nothing flashes more than three times in a second.
#[test]
fn the_blink_is_safe_for_the_eyes() {
    let animation = Animation { curve: YuragiCurve::LINEAR, ..Animation::new(Recipe::Blink, 1.0) };
    let light = |step: u8| Pose::of(&animation, f32::from(step) / 100.0).opacity;
    let falls = (1..100_u8)
        .filter(|step| light(*step) < light(step - 1) && light(*step) <= light(step + 1));
    assert!(falls.count() <= 3);
}
