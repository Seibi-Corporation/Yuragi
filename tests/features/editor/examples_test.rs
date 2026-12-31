//! The widgets that come ready to use.

use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    CubeKind, Cue, Diagram, EditorState, Example, FileWidgetRepository, LibraryState, Player,
};

fn play(player: &mut Player, clock: &mut f64, seconds: f64) -> Vec<Cue> {
    let mut cues = Vec::new();
    for _ in 0..(seconds * 60.0) as u32 {
        *clock += 1.0 / 60.0;
        player.go_on(*clock);
        cues.extend(player.take_cues());
    }
    cues
}

#[test]
fn the_lever_of_the_examples_goes_to_the_other_side_and_back() {
    let texts = AppLanguage::Spanish.texts();
    let widget = Example::Lever.widget(texts);
    let mut state = EditorState::default();
    state.use_widget(&widget.content);
    let ids: Vec<_> = state.diagram().shapes().iter().map(|shape| shape.id).collect();
    let mut player = Player::start(state.diagram());
    let stick = ids[0];
    let look = |player: &Player| player.diagram().shape(stick).unwrap().drawing.clone().unwrap();
    let first = look(&player);
    let mut clock = 0.0;
    player.go_on(clock);
    // From the base too: all of it is one.
    for (press, is_first) in [(ids[3], false), (ids[0], true), (ids[1], false)] {
        player.press(press);
        let cues = play(&mut player, &mut clock, 0.6);
        assert!(!cues.is_empty());
        assert_eq!(look(&player) == first, is_first);
    }
    for id in &ids {
        assert!(player.is_movable(*id));
    }
}

#[test]
fn the_examples_come_once() {
    let texts = AppLanguage::Spanish.texts();
    let mut library = LibraryState::load(Box::new(FileWidgetRepository::new(None)));
    for _ in 0..2 {
        library.bring_examples(texts);
        assert_eq!(library.widgets().len(), Example::ALL.len());
    }
}

fn start(example: Example) -> (Player, f64) {
    let mut state = EditorState::default();
    state
        .camera
        .set_view(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(911.0, 607.0)));
    state.use_widget(&example.content(AppLanguage::Spanish.texts()));
    let mut player = Player::start(state.diagram());
    player.go_on(0.0);
    (player, 0.0)
}

fn press(player: &mut Player, wanted: CubeKind) {
    let is_it = |kind: CubeKind| kind == wanted;
    let shapes = player.diagram().shapes().iter();
    let id = shapes.filter(|shape| is_it(shape.cube.unwrap().kind)).map(|shape| shape.id).next();
    player.press(id.unwrap());
}

/// How far each stone is from the first of its row.
fn stones(diagram: &Diagram) -> Vec<f32> {
    let shapes = diagram.shapes().iter();
    let stones = shapes.filter(|shape| shape.cube.unwrap().kind == CubeKind::Stone);
    stones.map(|shape| shape.frame.min.x).collect()
}

#[test]
fn the_secret_door_closes_alone_and_the_lever_opens_it() {
    let (mut player, mut clock) = start(Example::Door);
    let open = stones(player.diagram());
    play(&mut player, &mut clock, 1.0);
    let closed = stones(player.diagram());
    for row in 0..3 {
        assert_eq!(closed[row * 2] - open[row * 2], 48.0);
        assert_eq!(closed[row * 2 + 1] - closed[row * 2], 48.0, "there is no way through");
    }
    press(&mut player, CubeKind::Lever);
    play(&mut player, &mut clock, 1.0);
    assert_eq!(stones(player.diagram()), open);
}

#[test]
fn the_clock_never_stops_and_the_music_plays_its_notes_in_order() {
    let (mut player, mut clock) = start(Example::Clock);
    let lit = |player: &Player| -> Vec<bool> {
        let lamps = player.diagram().shapes().iter();
        let lamps = lamps.filter(|shape| shape.cube.unwrap().kind == CubeKind::Lamp);
        lamps.map(|lamp| lamp.level > 0.0).collect()
    };
    let mut seen = std::collections::BTreeSet::new();
    play(&mut player, &mut clock, 10.0);
    for _ in 0..40 {
        play(&mut player, &mut clock, 0.1);
        seen.insert(lit(&player));
    }
    assert!(seen.len() >= 6, "the light goes around: {seen:?}");

    let (mut player, mut clock) = start(Example::Music);
    press(&mut player, CubeKind::StoneButton);
    let cues = play(&mut player, &mut clock, 6.0);
    let notes = cues.into_iter().filter_map(|cue| match cue {
        Cue::Note(note) => Some(note),
        _ => None,
    });
    assert_eq!(notes.collect::<Vec<_>>(), [7, 14, 11, 19, 16, 23, 14, 19]);
}

#[test]
fn the_dynamite_takes_the_wall_and_leaves_the_floor() {
    let (mut player, mut clock) = start(Example::Blast);
    press(&mut player, CubeKind::Lever);
    play(&mut player, &mut clock, 8.0);
    let left = player.diagram().shapes().iter().filter(|shape| !player.is_hidden(shape.id));
    let left: Vec<_> = left.map(|shape| shape.cube.unwrap().kind).collect();
    assert!(left.iter().all(|kind| *kind != CubeKind::Planks && *kind != CubeKind::Bomb));
    assert_eq!(left.iter().filter(|kind| **kind == CubeKind::Obsidian).count(), 8);
}

#[test]
fn the_race_starts_both_at_once_and_the_quick_one_wins() {
    let (mut player, mut clock) = start(Example::Race);
    let shapes = player.diagram().shapes();
    let ids: Vec<_> = shapes.iter().map(|shape| shape.id).collect();
    player.press(ids[0]);
    let mut ends = [None; 2];
    for time in 0..400 {
        play(&mut player, &mut clock, 0.1);
        for (end, id) in ends.iter_mut().zip(&ids[1..]) {
            let is_over = !player.telling(*id).unwrap().is_going();
            *end = end.or(is_over.then_some(time));
        }
    }
    let [bubble, quick] = ends.map(Option::unwrap);
    assert!(quick < bubble, "{quick} {bubble}");
}
