use egui::pos2;
use yuragi::core::motion::LiquidNeck;

#[test]
fn it_joins_what_is_near_and_breaks_when_it_is_far() {
    let neck = |distance: f32| {
        LiquidNeck::between((pos2(0.0, 0.0), 40.0), (pos2(distance, 0.0), 20.0), 1.2)
    };
    assert_eq!(neck(10.0), None, "one is inside the other");
    assert!(neck(50.0).is_some() && neck(70.0).is_some());
    assert_eq!(neck(200.0), None, "too far");
}

#[test]
fn the_order_does_not_matter() {
    let (one, other) = ((pos2(0.0, 0.0), 40.0), (pos2(60.0, 10.0), 20.0));
    assert_eq!(LiquidNeck::between(one, other, 1.2), LiquidNeck::between(other, one, 1.2));
}
