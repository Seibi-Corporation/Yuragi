//! A story that was taken apart: loose pieces with a state for each step.

use egui::{Vec2, pos2};
use yuragi::features::editor::{
    BlockKind, Cue, Diagram, DiagramFile, EditorState, Effect, Event, Label, ObjectId, Player,
    Reach, Shape, ShapeKind, Slot, Story, StoryKind, TaleKind, UnfoldWords, scenes, unfold,
};

fn words() -> UnfoldWords<'static> {
    UnfoldWords {
        label: &|label| match label {
            Label::Worker => "worker",
            Label::Queue => "queue",
            _ => "other",
        },
        step: &|step| format!("step {step}"),
    }
}

fn pieces(kind: StoryKind) -> Diagram {
    unfold(&Story::new(kind), &words())
}

fn find(diagram: &Diagram, name: &str) -> ObjectId {
    let called = |shape: &Shape| {
        shape.text == name || shape.tech.as_ref().is_some_and(|tech| tech.name == name)
    };
    diagram.shapes().iter().find(|shape| called(shape)).unwrap().id
}

fn all(diagram: &Diagram) -> Vec<ObjectId> {
    diagram.shapes().iter().map(|shape| shape.id).collect()
}

/// An editor with the queue of jobs, already in pieces.
fn jobs() -> EditorState {
    let mut state = EditorState::default();
    let id = state.add_story(StoryKind::Tale(TaleKind::Jobs), pos2(400.0, 400.0));
    state.take_apart(id, &words());
    state
}

#[test]
fn each_scene_of_every_story_is_a_state() {
    for kind in StoryKind::all() {
        let told = scenes(&Story::new(kind));
        let mut diagram = pieces(kind);
        let ids = all(&diagram);
        let states = diagram.states(&ids);
        assert_eq!(states.len(), told.len(), "{kind:?}");
        for (tag, scene) in states.iter().zip(&told) {
            diagram.show_state(&ids, tag.id);
            let seen = diagram.shapes().iter().filter(|shape| !shape.is_away()).count();
            // Nothing else: no name, words nor buttons over them.
            assert_eq!(seen, scene.tokens.len(), "{kind:?} in {}", tag.id);
            let lines = diagram.connectors().iter();
            let lines = lines.filter(|one| !one.look.away.contains(&tag.id)).count();
            let mut links: Vec<_> = scene.links.iter().map(|link| (link.from, link.to)).collect();
            links.sort_unstable();
            links.dedup();
            assert_eq!(lines, links.len(), "{kind:?} in {}", tag.id);
        }
        let file = serde_json::to_string(&DiagramFile::from_diagram(&diagram)).unwrap();
        let read: DiagramFile = serde_json::from_str(&file).unwrap();
        let read = read.into_draft().unwrap().diagram;
        assert_eq!(read.states(&ids), states, "{kind:?} comes back from its file");
    }
}

#[test]
fn the_pieces_of_a_script_go_from_a_state_to_another() {
    let mut diagram = pieces(StoryKind::Tale(TaleKind::Jobs));
    let ids = all(&diagram);
    diagram.remove_script(diagram.scripts()[0].id);
    let [back, play, next] = ["other", "queue", "worker"].map(|name| find(&diagram, name));
    let (seconds, curve) = (0.7, yuragi::core::motion::YuragiCurve::EASE_IN_OUT);
    for (source, effect) in [
        (back, Effect::PreviousState { seconds, curve }),
        (play, Effect::EachState { seconds, rests: 0.9, curve }),
        (next, Effect::NextState { seconds, curve }),
    ] {
        let script = diagram.add_script(source, Event::Pressed);
        let slot = Slot { script, within: None, index: 0 };
        diagram.add_block(slot, BlockKind::Do { target: source, effect });
    }
    let mut player = Player::start(&diagram);
    let now = |player: &Player| player.diagram().state_now(&ids).id;
    player.press(next);
    player.press(next);
    assert_eq!(now(&player), 2);
    player.press(back);
    assert_eq!(now(&player), 1);
    player.press(back);
    player.press(back);
    assert_eq!(now(&player), 0, "before the first one there is nothing");

    let last = diagram.states(&ids).len() as u32 - 1;
    let mut clock = 0.0;
    let mut go = |player: &mut Player, seconds: f64| {
        let until = clock + seconds;
        while clock < until {
            clock += 0.05;
            player.go_on(clock);
        }
    };
    go(&mut player, 0.1);
    player.press(play);
    go(&mut player, 3.0);
    let middle = now(&player);
    assert!(middle > 0 && middle < last);
    player.press(play);
    go(&mut player, 5.0);
    assert_eq!(now(&player), middle, "pressed again, it stays");
    player.press(play);
    go(&mut player, 30.0);
    assert_eq!(now(&player), last);
    player.press(play);
    assert_eq!(now(&player), 0, "from the end it begins again");
}

#[test]
fn what_is_not_there_comes_little_by_little() {
    let diagram = pieces(StoryKind::Tale(TaleKind::Jobs));
    let mut player = Player::start(&diagram);
    let job =
        player.diagram().shapes().iter().find(|shape| shape.kind == ShapeKind::Ellipse).unwrap().id;
    assert!(player.is_hidden(job) && !player.is_gone(job));
    player.go_on(0.0);
    player.go_on(1.0);
    assert!(!player.is_hidden(job));
    let came = |cue: &Cue| matches!(cue, Cue::Morph { was, .. } if was.id == job && was.is_away());
    assert!(player.take_cues().iter().any(came));
}

#[test]
fn taking_it_apart_is_one_step() {
    let mut state = jobs();
    assert!(state.diagram().shapes().iter().all(|shape| shape.story.is_none()));
    assert_eq!(state.selection().ids().len(), state.diagram().shapes().len());
    assert_eq!(state.reach, Reach::All);
    state.undo();
    assert_eq!(state.diagram().shapes().len(), 1);
    assert!(state.diagram().shapes()[0].story.is_some());
}

#[test]
fn another_worker_keeps_its_lines_and_is_in_every_state() {
    let mut state = jobs();
    let (queue, worker) = (find(state.diagram(), "queue"), find(state.diagram(), "worker"));
    let before = all(state.diagram()).len();
    state.select([worker]);
    state.add_like();
    let new = state.selection().single().unwrap();
    assert_eq!(state.diagram().group_of(new).len(), before + 1);
    let joins = |one: &&yuragi::features::editor::Connector| one.from == queue && one.to == new;
    assert_eq!(state.diagram().connectors().iter().filter(joins).count(), 1);
    let apart = |state: &EditorState| {
        let frame = |id| state.diagram().shape(id).unwrap().frame;
        assert!(!frame(new).intersects(frame(worker)));
        frame(new).min - frame(worker).min
    };
    let by = apart(&state);
    state.show_state(4);
    assert_eq!(apart(&state), by);
    // Pasting a part does the same.
    state.select([new]);
    state.copy_selection();
    state.paste();
    assert_eq!(state.diagram().group_of(worker).len(), before + 2);
    // The whole of it is another widget.
    state.select(all(state.diagram()));
    state.copy_selection();
    state.paste();
    assert_eq!(state.diagram().group_of(worker).len(), before + 2);
}

#[test]
fn a_change_goes_to_all_the_states_or_to_one() {
    let mut state = jobs();
    let worker = find(state.diagram(), "worker");
    let place = |state: &EditorState| state.diagram().shape(worker).unwrap().frame.min;
    let was = place(&state);
    let by = Vec2::new(0.0, 80.0);
    state.select([worker]);
    state.nudge(by);
    state.show_state(3);
    assert_eq!(place(&state), was + by);
    state.reach = Reach::This;
    state.select([worker]);
    state.nudge(by);
    state.show_state(4);
    assert_eq!(place(&state), was + by);
    state.show_state(3);
    assert_eq!(place(&state), was + by + by);
    // What already had its own color in a state keeps it.
    state.reach = Reach::All;
    let color = |state: &EditorState| state.diagram().shape(worker).unwrap().swatch;
    state.show_state(4);
    let done = color(&state);
    state.show_state(0);
    state.select([worker]);
    state.set_swatch(yuragi::core::theme::YuragiSwatch::Crimson);
    state.show_state(4);
    assert_eq!(color(&state), done);
    state.show_state(1);
    assert_eq!(color(&state), yuragi::core::theme::YuragiSwatch::Crimson);
}

#[test]
fn a_part_can_be_out_of_one_state() {
    let mut state = jobs();
    let worker = find(state.diagram(), "worker");
    state.show_state(2);
    state.select([worker]);
    state.set_away(true);
    assert!(state.diagram().shape(worker).unwrap().is_away());
    state.show_state(3);
    assert!(!state.diagram().shape(worker).unwrap().is_away());
    state.undo();
    state.undo();
    assert!(!state.diagram().shape(worker).unwrap().is_away());
}

#[test]
fn a_new_state_goes_after_the_one_that_is_seen() {
    let mut state = EditorState::default();
    let one = state.add_shape(ShapeKind::Rounded, pos2(0.0, 0.0));
    let other = state.add_shape(ShapeKind::Rounded, pos2(300.0, 0.0));
    state.select([one, other]);
    state.group_selection();
    state.add_state("last");
    let script = state.add_script(one, Event::Pressed);
    let curve = yuragi::core::motion::YuragiCurve::EASE_IN_OUT;
    let effect = Effect::GoTo { state: 1, seconds: 0.4, curve };
    let slot = Slot { script, within: None, index: 0 };
    state.add_block(slot, BlockKind::Do { target: one, effect });
    state.select([one, other]);
    state.show_state(0);
    state.add_state("middle");
    let names = |state: &EditorState| {
        let tags = state.diagram().states(&[one, other]).into_iter();
        tags.map(|tag| tag.name).collect::<Vec<_>>()
    };
    assert_eq!(names(&state), ["", "middle", "last"]);
    assert_eq!(state.diagram().state_now(&[one, other]).name, "middle");
    let mut player = Player::start(state.diagram());
    player.press(one);
    assert_eq!(player.diagram().state_now(&[one, other]).name, "last", "the piece follows it");
}

#[test]
fn all_of_it_is_seen_in_every_state() {
    let mut state = jobs();
    state.set_view(egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(600.0, 400.0)));
    let worker = find(state.diagram(), "worker");
    state.show_state(3);
    state.reach = Reach::This;
    state.select([worker]);
    state.nudge(Vec2::new(0.0, 900.0));
    let far = state.diagram().shape(worker).unwrap().frame;
    state.select(all(state.diagram()));
    state.show_state(0);
    state.fit_all();
    state.camera.arrive();
    assert!(state.camera.view().contains_rect(state.camera.rect_to_screen(far)));
}
