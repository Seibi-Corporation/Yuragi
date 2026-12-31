use egui::{Rect, pos2, vec2};
use yuragi::core::errors::Failure;
use yuragi::core::motion::YuragiCurve;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Block, BlockKind, Check, Condition, Cue, Diagram, DiagramFile, Effect, Event, ObjectId, Player,
    ShapeKind, Slot,
};

/// A button, a lamp and a meter.
fn parts() -> (Diagram, [ObjectId; 3]) {
    let mut diagram = Diagram::default();
    let frame = Rect::from_min_size(pos2(0.0, 0.0), vec2(80.0, 40.0));
    let ids = [ShapeKind::Button, ShapeKind::Lamp, ShapeKind::Meter]
        .map(|kind| diagram.add(kind, frame, YuragiSwatch::Paper));
    (diagram, ids)
}

const fn turn(target: ObjectId, effect: Effect) -> BlockKind {
    BlockKind::Do { target, effect }
}

const fn wait(seconds: f32) -> BlockKind {
    BlockKind::Wait { seconds }
}

const NEW: ObjectId = ObjectId(0);

fn inside(kind: BlockKind) -> Block {
    Block { id: NEW, kind }
}

/// Puts the pieces under a new event of the button.
fn script(diagram: &mut Diagram, source: ObjectId, kinds: Vec<BlockKind>) -> ObjectId {
    let script = diagram.add_script(source, Event::Pressed);
    for (index, kind) in kinds.into_iter().enumerate() {
        diagram.add_block(Slot { script, within: None, index }, kind).unwrap();
    }
    script
}

fn level(player: &Player, id: ObjectId) -> f32 {
    player.diagram().shape(id).unwrap().level
}

#[test]
fn each_piece_waits_for_the_one_before() {
    let (mut diagram, [button, lamp, meter]) = parts();
    let pieces = vec![
        turn(lamp, Effect::TurnOn),
        wait(1.0),
        turn(meter, Effect::SetLevel(40.0)),
        wait(0.5),
        turn(lamp, Effect::TurnOff),
    ];
    script(&mut diagram, button, pieces);
    let mut player = Player::start(&diagram);
    player.go_on(100.0);
    player.press(button);
    assert_eq!((level(&player, lamp), level(&player, meter)), (100.0, 0.0));
    assert!((player.rests().unwrap() - 1.0).abs() < 1e-6);
    player.go_on(100.9);
    assert_eq!(level(&player, meter), 0.0);
    player.go_on(101.0);
    assert_eq!((level(&player, lamp), level(&player, meter)), (100.0, 40.0));
    player.go_on(101.6);
    assert_eq!(level(&player, lamp), 0.0);
    assert_eq!(player.rests(), None, "it ended");
}

#[test]
fn it_repeats_as_many_times_as_it_says() {
    let (mut diagram, [button, lamp, _]) = parts();
    let blocks = vec![inside(turn(lamp, Effect::Toggle)), inside(wait(1.0))];
    script(&mut diagram, button, vec![BlockKind::Repeat { times: 3, blocks }]);
    let mut player = Player::start(&diagram);
    player.go_on(0.0);
    player.press(button);
    let mut seen = vec![level(&player, lamp)];
    for second in 1..6_u8 {
        player.go_on(f64::from(second));
        seen.push(level(&player, lamp));
    }
    assert_eq!(seen, [100.0, 0.0, 100.0, 100.0, 100.0, 100.0]);
    assert_eq!(player.rests(), None);
}

#[test]
fn forever_lets_the_window_breathe_and_pressing_again_begins_again() {
    let (mut diagram, [button, lamp, _]) = parts();
    let blocks = vec![inside(turn(lamp, Effect::Toggle))];
    script(&mut diagram, button, vec![BlockKind::Forever { blocks }]);
    let mut player = Player::start(&diagram);
    player.go_on(0.0);
    player.press(button);
    assert_eq!(level(&player, lamp), 100.0);
    player.go_on(0.1);
    assert_eq!(level(&player, lamp), 0.0, "one turn in each frame");
    assert_eq!(player.rests(), Some(0.0));
    player.press(button);
    player.go_on(0.2);
    player.go_on(0.3);
    assert_eq!(level(&player, lamp), 100.0, "there is only one of it");
}

#[test]
fn a_large_repetition_does_not_stop_the_window() {
    let (mut diagram, [button, lamp, _]) = parts();
    let blocks = vec![inside(turn(lamp, Effect::Toggle))];
    let one = BlockKind::Repeat { times: 1000, blocks };
    let two = BlockKind::Repeat { times: 1000, blocks: vec![inside(one)] };
    script(&mut diagram, button, vec![two]);
    let mut player = Player::start(&diagram);
    player.press(button);
    assert!(player.rests().is_some(), "the rest waits for the next frame");
}

#[test]
fn if_not_goes_the_other_way() {
    let (mut diagram, [button, lamp, meter]) = parts();
    let condition = Condition { object: lamp, check: Check::IsOn };
    let kind = BlockKind::If {
        condition,
        blocks: vec![inside(turn(lamp, Effect::TurnOff))],
        otherwise: Some(vec![inside(turn(lamp, Effect::TurnOn))]),
    };
    script(&mut diagram, button, vec![kind, turn(meter, Effect::Toggle)]);
    let mut player = Player::start(&diagram);
    player.press(button);
    assert_eq!((level(&player, lamp), level(&player, meter)), (100.0, 100.0));
    player.press(button);
    assert_eq!((level(&player, lamp), level(&player, meter)), (0.0, 0.0));
}

#[test]
fn a_move_takes_its_time_and_says_where_it_was() {
    let (mut diagram, [button, lamp, _]) = parts();
    let curve = YuragiCurve::EASE_OUT;
    let kind = BlockKind::Move { target: lamp, by: [30.0, -10.0], seconds: 2.0, curve };
    script(&mut diagram, button, vec![kind, turn(lamp, Effect::TurnOn)]);
    let before = diagram.shape(lamp).unwrap().frame;
    let mut player = Player::start(&diagram);
    player.go_on(0.0);
    player.press(button);
    let after = player.diagram().shape(lamp).unwrap().frame;
    assert_eq!(after, before.translate(vec2(30.0, -10.0)));
    assert_eq!(player.take_cues(), [Cue::Move { id: lamp, from: before, seconds: 2.0, curve }]);
    player.go_on(1.0);
    assert_eq!(level(&player, lamp), 0.0);
    player.go_on(2.0);
    assert_eq!(level(&player, lamp), 100.0);
}

#[test]
fn a_piece_goes_to_another_place_but_never_inside_itself() {
    let (mut diagram, [button, lamp, _]) = parts();
    let holder = BlockKind::Repeat { times: 2, blocks: vec![inside(wait(1.0))] };
    let id = script(&mut diagram, button, vec![turn(lamp, Effect::TurnOn), holder, wait(3.0)]);
    let ids = |diagram: &Diagram| {
        let mut ids = Vec::new();
        diagram.scripts()[0].visit(&mut |block| ids.push(block.id));
        ids
    };
    let [on, holder, inner, last] = ids(&diagram)[..] else { panic!("four pieces") };
    assert!(
        !diagram.move_block(holder, Slot { script: id, within: Some((holder, false)), index: 0 })
    );
    assert!(diagram.move_block(on, Slot { script: id, within: Some((holder, false)), index: 1 }));
    assert_eq!(ids(&diagram), [holder, inner, on, last]);
    assert!(diagram.move_block(holder, Slot { script: id, within: None, index: 2 }));
    assert_eq!(ids(&diagram), [last, holder, inner, on], "its own place does not count");
    assert!(!diagram.move_block(on, Slot { script: ObjectId(999), within: None, index: 0 }));
    assert_eq!(ids(&diagram), [last, holder, inner, on], "nothing is lost");
}

#[test]
fn too_many_inside_each_other_do_not_fit() {
    let (mut diagram, [button, ..]) = parts();
    let script = diagram.add_script(button, Event::Pressed);
    let mut slot = Slot { script, within: None, index: 0 };
    let mut deep = 0;
    while let Some(id) = diagram.add_block(slot, BlockKind::Forever { blocks: vec![] }) {
        slot = Slot { script, within: Some((id, false)), index: 0 };
        deep += 1;
    }
    assert_eq!(deep, Block::DEEPEST);
}

fn read(text: &str) -> Result<Diagram, Failure> {
    let file: DiagramFile = serde_json::from_str(text).unwrap();
    file.into_draft().map(|draft| draft.diagram)
}

#[test]
fn a_file_with_rules_of_the_first_version_still_works() {
    let text = r#"{"version":1,"shapes":[
        {"id":1,"kind":"switch","x":0,"y":0,"width":80,"height":40},
        {"id":2,"kind":"lamp","x":200,"y":0,"width":48,"height":48}],
        "rules":[{"id":3,"source":1,"when":"pressed",
            "only_if":{"object":2,"check":"is_off"},"then":"turn_on","target":2}]}"#;
    let diagram = read(text).unwrap();
    let BlockKind::If { blocks, .. } = &diagram.scripts()[0].blocks[0].kind else {
        panic!("the condition is a piece that holds the other")
    };
    assert_eq!(blocks[0].kind, turn(ObjectId(2), Effect::TurnOn));
    let mut player = Player::start(&diagram);
    player.press(ObjectId(1));
    assert_eq!(level(&player, ObjectId(2)), 100.0);
    let again = serde_json::to_string(&DiagramFile::from_diagram(&diagram)).unwrap();
    assert!(!again.contains("rules"));
    assert_eq!(read(&again).unwrap(), diagram);
}

#[test]
fn a_file_with_pieces_that_make_no_sense_is_refused() {
    let (mut diagram, [button, ..]) = parts();
    script(&mut diagram, button, vec![wait(1.25)]);
    let text = serde_json::to_string(&DiagramFile::from_diagram(&diagram)).unwrap();
    assert!(read(&text).is_ok());
    for wrong in ["-1.25", "99999.0"] {
        assert_eq!(read(&text.replace("1.25", wrong)), Err(Failure::Unreadable), "{wrong}");
    }
}

#[test]
fn deleting_an_object_takes_only_its_pieces() {
    let (mut diagram, [button, lamp, meter]) = parts();
    let blocks = vec![inside(turn(lamp, Effect::TurnOn)), inside(turn(meter, Effect::TurnOn))];
    script(&mut diagram, button, vec![BlockKind::Repeat { times: 2, blocks }]);
    diagram.remove(&[lamp]);
    let mut left = Vec::new();
    diagram.scripts()[0].visit(&mut |block| left.extend(block.kind.objects()));
    assert_eq!(left, [meter]);
    diagram.remove(&[button]);
    assert!(diagram.scripts().is_empty());
}
