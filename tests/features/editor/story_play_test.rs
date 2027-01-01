//! A story of computing while it is used.

use yuragi::features::editor::{
    DiagramRepository, EditorState, FileDiagramRepository, ObjectId, Player, ShapeKind, Story,
    StoryKind, TaleKind, story_place, story_steps,
};

fn state(kind: StoryKind) -> (EditorState, ObjectId) {
    let mut state = EditorState::default();
    let id = state.add_story(kind, egui::pos2(0.0, 0.0));
    (state, id)
}

/// The step where it is, and if it is between two.
fn place(player: &Player, id: ObjectId) -> (usize, f32) {
    let level = player.diagram().shape(id).unwrap().level;
    story_place(level, player.telling(id).unwrap().steps)
}

fn wait(player: &mut Player, clock: &mut f64, seconds: f64) {
    for _ in 0..(seconds * 60.0).round() as u32 {
        *clock += 1.0 / 60.0;
        player.go_on(*clock);
    }
}

#[test]
fn a_story_goes_rests_and_goes_step_by_step() {
    let (state, id) = state(StoryKind::Bubble);
    let (mut player, mut clock) = (Player::start(state.diagram()), 0.0);
    player.go_on(clock);
    wait(&mut player, &mut clock, 1.0);
    assert_eq!(place(&player, id), (0, 0.0), "it waits for the person");
    player.step_story(id, false);
    wait(&mut player, &mut clock, 0.5);
    assert!(place(&player, id).1 > 0.3, "it is on its way");
    wait(&mut player, &mut clock, 0.6);
    assert_eq!(place(&player, id), (1, 0.0));
    // Twice, before the first one arrives.
    player.step_story(id, false);
    wait(&mut player, &mut clock, 0.1);
    player.step_story(id, false);
    wait(&mut player, &mut clock, 2.1);
    assert_eq!(place(&player, id), (3, 0.0));
    player.step_story(id, true);
    wait(&mut player, &mut clock, 1.1);
    assert_eq!(place(&player, id), (2, 0.0));
    player.start_or_rest(id);
    wait(&mut player, &mut clock, 2.5);
    player.start_or_rest(id);
    let stopped = place(&player, id);
    wait(&mut player, &mut clock, 1.0);
    assert_eq!((place(&player, id), stopped.0), (stopped, 4));
    player.start_or_rest(id);
    wait(&mut player, &mut clock, 60.0);
    let steps = player.telling(id).unwrap().steps;
    assert_eq!(place(&player, id), (steps, 0.0));
    assert!(!player.telling(id).unwrap().is_going() && player.rests().is_none());
    // From its end, it begins again.
    player.start_or_rest(id);
    wait(&mut player, &mut clock, 1.0);
    assert!(place(&player, id).0 <= 1);
}

#[test]
fn one_that_repeats_needs_nobody() {
    let (mut state, id) = state(StoryKind::Pointers);
    let story = Story { repeats: true, pace: 4.0, ..Story::new(StoryKind::Pointers) };
    let steps = story_steps(&story);
    state.set_story(id, story);
    let (mut player, mut clock) = (Player::start(state.diagram()), 0.0);
    player.go_on(clock);
    let (mut ends, mut was) = (0, 0);
    for _ in 0..200 {
        wait(&mut player, &mut clock, 0.1);
        let now = place(&player, id).0;
        ends += u32::from(now == steps && was != steps);
        was = now;
    }
    assert!(ends >= 4, "{ends}");
}

#[test]
fn a_slider_takes_it_to_a_step_and_a_switch_starts_it() {
    let (mut state, id) = state(StoryKind::Linear);
    let slider = state.add_shape(ShapeKind::Slider, egui::pos2(-500.0, 0.0));
    let switch = state.add_shape(ShapeKind::Switch, egui::pos2(-500.0, 200.0));
    state.select([slider, id]);
    state.connect_selection();
    state.select([switch, id]);
    state.connect_selection();
    let (mut player, mut clock) = (Player::start(state.diagram()), 0.0);
    player.go_on(clock);
    player.slide(slider, 100.0);
    let steps = player.telling(id).unwrap().steps;
    assert_eq!(place(&player, id), (steps, 0.0));
    player.slide(slider, 0.0);
    player.press(switch);
    wait(&mut player, &mut clock, 2.2);
    assert_eq!(place(&player, id).0, 2);
    player.press(switch);
    let rests = place(&player, id);
    wait(&mut player, &mut clock, 1.0);
    assert_eq!(place(&player, id), rests);
}

#[test]
fn a_story_goes_to_a_file_and_back() {
    let (mut state, id) = state(StoryKind::Quick);
    state.set_story(id, Story { values: vec![9, 1, 5], ..Story::new(StoryKind::Quick) });
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.yuragi");
    let repository = FileDiagramRepository::new(None);
    repository.save(&path, state.diagram()).unwrap();
    assert_eq!(&repository.open(&path).unwrap(), state.diagram());
    let text = std::fs::read_to_string(&path).unwrap();
    let wrong = text.replacen("9", "250", 1);
    std::fs::write(&path, wrong).unwrap();
    assert!(repository.open(&path).is_err());
}

#[test]
fn a_tale_goes_to_a_file_too() {
    let (state, _) = state(StoryKind::Tale(TaleKind::Balancer));
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.yuragi");
    let repository = FileDiagramRepository::new(None);
    repository.save(&path, state.diagram()).unwrap();
    assert_eq!(&repository.open(&path).unwrap(), state.diagram());
}
