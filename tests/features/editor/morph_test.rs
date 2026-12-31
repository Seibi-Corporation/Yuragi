use egui::{Rect, pos2, vec2};
use yuragi::core::motion::YuragiCurve;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Animation, Cue, Diagram, Effect, Event, ObjectId, Player, Recipe, Rule, ShapeKind,
};

fn place(x: f32) -> Rect {
    Rect::from_min_size(pos2(x, 0.0), vec2(100.0, 50.0))
}

fn morph(into: ObjectId) -> Effect {
    Effect::Morph { into, seconds: 1.0, curve: YuragiCurve::EASE_OUT }
}

fn rule(source: ObjectId, then: Effect, target: ObjectId) -> Rule {
    Rule { id: source, source, when: Event::Pressed, only_if: None, then, target }
}

#[test]
fn one_shape_takes_the_look_of_another_and_keeps_its_place() {
    let mut diagram = Diagram::default();
    let a = diagram.add(ShapeKind::Rectangle, place(0.0), YuragiSwatch::Paper);
    let tall = Rect::from_min_size(pos2(500.0, 300.0), vec2(40.0, 90.0));
    let b = diagram.add(ShapeKind::Ellipse, tall, YuragiSwatch::Green);
    diagram.shape_mut(b).unwrap().text = "Done".into();
    diagram.add_rule(&rule(a, morph(b), a));
    let mut player = Player::start(&diagram);
    player.press(a);
    let after = player.diagram().shape(a).unwrap();
    assert_eq!((after.kind, after.swatch), (ShapeKind::Ellipse, YuragiSwatch::Green));
    assert_eq!((after.frame.center(), after.frame.size()), (place(0.0).center(), tall.size()));
    assert_eq!(after.text, "Done");
    let cues = player.take_cues();
    let [Cue::Morph { was, .. }] = cues.as_slice() else { panic!("{cues:?}") };
    assert_eq!((was.id, was.kind), (a, ShapeKind::Rectangle));
    assert!(player.take_cues().is_empty(), "each one comes once");
}

/// Two groups of different sizes, and which one turns into the other.
fn groups(from: usize, into: usize) -> Player {
    let mut diagram = Diagram::default();
    let mut group = |count: usize, x: f32| {
        let ids: Vec<_> = (0..count)
            .map(|_| diagram.add(ShapeKind::Diamond, place(x), YuragiSwatch::Paper))
            .collect();
        diagram.group(&ids);
        ids
    };
    let (here, there) = (group(from, 0.0), group(into, 900.0));
    diagram.add_rule(&rule(here[0], morph(there[0]), here[0]));
    let mut player = Player::start(&diagram);
    player.press(here[0]);
    player
}

#[test]
fn a_whole_widget_turns_into_another_with_more_or_fewer_shapes() {
    let seen = |player: &Player| {
        let shapes = player.diagram().shapes().iter();
        shapes.filter(|shape| !player.is_hidden(shape.id) && shape.frame.left() < 500.0).count()
    };
    assert_eq!(seen(&groups(2, 4)), 4);
    assert_eq!(seen(&groups(4, 2)), 2);
}

#[test]
fn entrances_and_effects_give_their_cues() {
    let mut diagram = Diagram::default();
    let a = diagram.add(ShapeKind::Rectangle, place(0.0), YuragiSwatch::Paper);
    let (pop, spin) = (Animation::new(Recipe::Pop, 0.5), Animation::new(Recipe::Spin, 1.0));
    diagram.shape_mut(a).unwrap().entrance = Some(pop);
    diagram.add_rule(&rule(a, Effect::Animate(spin), a));
    let mut player = Player::start(&diagram);
    assert_eq!(player.take_cues(), [Cue::Animate(a, pop)]);
    player.press(a);
    assert_eq!(player.take_cues(), [Cue::Animate(a, spin)]);
}
