use egui::{Rect, pos2, vec2};
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Check, Condition, Diagram, Effect, Event, ObjectId, Player, Rule, Shape, ShapeKind,
};

/// A diagram with these shapes, in this order.
fn diagram<const N: usize>(kinds: [ShapeKind; N]) -> (Diagram, [ObjectId; N]) {
    let mut diagram = Diagram::default();
    let ids = kinds.map(|kind| {
        diagram.add(
            kind,
            Rect::from_min_size(pos2(0.0, 0.0), vec2(80.0, 40.0)),
            YuragiSwatch::Paper,
        )
    });
    (diagram, ids)
}

fn rule(source: ObjectId, when: Event, then: Effect, target: ObjectId) -> Rule {
    Rule { id: source, source, when, only_if: None, then, target }
}

fn level(player: &Player, id: ObjectId) -> f32 {
    player.diagram().shape(id).unwrap().level
}

#[test]
fn a_switch_turns_on_the_lamp_it_is_joined_to() {
    let (mut diagram, [switch, lamp]) = diagram([ShapeKind::Switch, ShapeKind::Lamp]);
    diagram.connect(switch, lamp);
    let mut player = Player::start(&diagram);
    player.press(switch);
    assert_eq!(level(&player, lamp), Shape::FULL);
    player.press(switch);
    assert_eq!(level(&player, lamp), 0.0);
    assert_eq!(diagram.shape(lamp).unwrap().level, 0.0, "the drawing does not change");
}

#[test]
fn a_slider_gives_its_level_and_a_button_turns() {
    let (mut diagram, [slider, button, lamp, meter]) =
        diagram([ShapeKind::Slider, ShapeKind::Button, ShapeKind::Lamp, ShapeKind::Meter]);
    diagram.connect(slider, lamp);
    diagram.connect(lamp, meter);
    diagram.connect(button, lamp);
    let mut player = Player::start(&diagram);
    player.slide(slider, 40.0);
    assert_eq!((level(&player, lamp), level(&player, meter)), (40.0, 40.0));
    player.press(button);
    assert_eq!((level(&player, lamp), level(&player, meter)), (0.0, 0.0));
    player.slide(slider, 900.0);
    assert_eq!(level(&player, lamp), Shape::FULL, "it has a limit");
}

#[test]
fn the_signal_crosses_figures_and_only_goes_forward() {
    let (mut diagram, [switch, box_, lamp]) =
        diagram([ShapeKind::Switch, ShapeKind::Rectangle, ShapeKind::Lamp]);
    diagram.connect(switch, box_);
    diagram.connect(box_, lamp);
    let mut player = Player::start(&diagram);
    player.press(switch);
    assert_eq!(level(&player, lamp), Shape::FULL);
    let (mut backwards, [switch, lamp]) = self::diagram([ShapeKind::Switch, ShapeKind::Lamp]);
    backwards.connect(lamp, switch);
    let mut player = Player::start(&backwards);
    player.press(switch);
    assert_eq!(level(&player, lamp), 0.0);
}

#[test]
fn what_starts_on_lights_what_it_is_joined_to() {
    let (mut diagram, [switch, lamp]) = diagram([ShapeKind::Switch, ShapeKind::Lamp]);
    diagram.connect(switch, lamp);
    diagram.shape_mut(switch).unwrap().set_level(1.0);
    assert_eq!(level(&Player::start(&diagram), lamp), Shape::FULL);
}

#[test]
fn a_rule_happens_only_if_its_condition_is_true() {
    let (mut diagram, [button, guard, lamp]) =
        diagram([ShapeKind::Button, ShapeKind::Slider, ShapeKind::Lamp]);
    let only_if = Some(Condition { object: guard, check: Check::Above(50.0) });
    diagram.add_rule(&Rule { only_if, ..rule(button, Event::Pressed, Effect::TurnOn, lamp) });
    let mut player = Player::start(&diagram);
    player.press(button);
    assert_eq!(level(&player, lamp), 0.0);
    player.slide(guard, 60.0);
    player.press(button);
    assert_eq!(level(&player, lamp), Shape::FULL);
}

#[test]
fn every_effect_does_what_it_says() {
    let (diagram, [figure, lamp]) = diagram([ShapeKind::Rectangle, ShapeKind::Lamp]);
    let after = |then: Effect| {
        let mut diagram = diagram.clone();
        diagram.shape_mut(lamp).unwrap().set_level(30.0);
        diagram.add_rule(&rule(figure, Event::Pressed, then, lamp));
        let mut player = Player::start(&diagram);
        player.press(figure);
        player
    };
    for (effect, expected) in [
        (Effect::TurnOn, 100.0),
        (Effect::TurnOff, 0.0),
        (Effect::Toggle, 0.0),
        (Effect::Copy, 0.0),
        (Effect::SetLevel(70.0), 70.0),
    ] {
        assert_eq!(level(&after(effect), lamp), expected, "{effect:?}");
    }
    let painted = after(Effect::Paint(YuragiSwatch::Green));
    assert_eq!(painted.diagram().shape(lamp).unwrap().swatch, YuragiSwatch::Green);
    assert!(after(Effect::Hide).is_hidden(lamp) && !after(Effect::Show).is_hidden(lamp));
}

#[test]
fn events_come_in_their_moment() {
    for (when, presses, expected) in [
        (Event::Started, 0, true),
        (Event::TurnedOn, 1, true),
        (Event::TurnedOff, 1, false),
        (Event::TurnedOff, 2, true),
        (Event::Changed, 1, true),
    ] {
        let (mut diagram, [switch, figure]) = diagram([ShapeKind::Switch, ShapeKind::Rectangle]);
        diagram.add_rule(&rule(switch, when, Effect::Hide, figure));
        let mut player = Player::start(&diagram);
        for _ in 0..presses {
            player.press(switch);
        }
        assert_eq!(player.is_hidden(figure), expected, "{when:?} after {presses}");
    }
}

#[test]
fn two_that_turn_each_other_forever_come_to_rest() {
    let (mut diagram, [a, b]) = diagram([ShapeKind::Switch, ShapeKind::Switch]);
    diagram.add_rule(&rule(a, Event::Changed, Effect::Toggle, b));
    diagram.add_rule(&rule(b, Event::Changed, Effect::Toggle, a));
    diagram.connect(a, b);
    diagram.connect(b, a);
    Player::start(&diagram).press(a);
}

#[test]
fn only_what_does_something_can_be_used() {
    let (mut diagram, [switch, lamp, figure]) =
        diagram([ShapeKind::Switch, ShapeKind::Lamp, ShapeKind::Rectangle]);
    let usable = |diagram: &Diagram| {
        let player = Player::start(diagram);
        let shapes = diagram.shapes().iter().filter(|shape| player.is_usable(shape));
        shapes.map(|shape| shape.id).collect::<Vec<_>>()
    };
    assert_eq!(usable(&diagram), [switch]);
    diagram.add_rule(&rule(figure, Event::Pressed, Effect::Toggle, lamp));
    assert_eq!(usable(&diagram), [switch, figure]);
}
