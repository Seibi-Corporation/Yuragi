//! A widget takes with it all that it has: how it moves, how it sounds, and
//! what it does when it is dragged.

use egui::{Key, Vec2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::platform::SoundFormat;
use yuragi::features::editor::{
    Cue, Diagram, EditorState, FileWidgetRepository, GestureKind, Gestures, Library, Moment, Noise,
    NoiseMaker, ObjectId, Player, ReadyNoise, Recipe, Shot, SoundReader, TrickKind, Widget,
    WidgetRepository,
};
use yuragi::features::settings::Motion;

use crate::helpers::Scene;
use crate::helpers::fake_sound::FakeSound;
use crate::helpers::sample_lever::draw_lever;
use crate::helpers::sample_sound::koto;

fn lever_of(diagram: &Diagram) -> ObjectId {
    diagram.shapes().iter().find(|shape| shape.text == "Palanca").unwrap().id
}

fn play(player: &mut Player, clock: &mut f64, seconds: f64) -> Vec<Cue> {
    let mut cues = Vec::new();
    for _ in 0..(seconds * 60.0) as u32 {
        *clock += 1.0 / 60.0;
        player.go_on(*clock);
        cues.extend(player.take_cues());
    }
    cues
}

/// Presses, drags and drops it, and looks at all that it does.
fn is_whole(diagram: &Diagram, noise: Noise) {
    let lever = lever_of(diagram);
    let mut player = Player::start(diagram);
    let mut clock = 0.0;
    player.go_on(clock);
    player.take_cues();
    let place = |player: &Player| player.diagram().shape(lever).unwrap().frame.min;
    let was = place(&player);
    player.press(lever);
    let mut cues = player.take_cues();
    assert!(cues.contains(&Cue::Sound { noise, volume: Noise::VOLUME }), "{cues:?}");
    cues.extend(play(&mut player, &mut clock, 1.0));
    let swings = cues.iter().any(
        |cue| matches!(cue, Cue::Animate(id, how) if *id == lever && how.recipe == Recipe::Swing),
    );
    assert!(swings, "{cues:?}");
    assert!((place(&player) - was - vec2(16.0, 0.0)).length() < 0.1);

    // The sparks come again and again while it is dragged.
    let mut cues = Vec::new();
    for _ in 0..90 {
        player.drag(lever, vec2(2.0, 0.0));
        cues.extend(play(&mut player, &mut clock, 1.0 / 59.0));
        cues.extend(player.take_cues());
    }
    let sparks = Recipe::Trick(TrickKind::Sparks);
    let count =
        cues.iter().filter(|cue| matches!(cue, Cue::Animate(_, how) if how.recipe == sparks));
    let count = count.count();
    assert!((2..=4).contains(&count), "{count}");
    assert!((place(&player) - was - vec2(196.0, 0.0)).length() < 0.5);
    player.drop_it(lever);
    let cues = player.take_cues();
    let jumps =
        cues.iter().any(|cue| matches!(cue, Cue::Animate(_, how) if how.recipe == Recipe::Bounce));
    assert!(jumps, "{cues:?}");
}

#[test]
fn a_widget_keeps_all_of_it_in_the_library_and_in_a_file() {
    let own = SoundReader::from_voice(&koto(0.3, 330.0, 8000), 8000);
    for sound in [None, Some(&own)] {
        let mut state = EditorState::default();
        draw_lever(&mut state, sound);
        let noise = |diagram: &Diagram| match sound {
            Some(_) => Noise::Own(*diagram.noises().keys().next().unwrap()),
            None => Noise::Ready(ReadyNoise::Clack),
        };
        let content = state.selection_content();
        is_whole(&content, noise(&content));

        // To a file, and back from it, as in another computer.
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("palanca.yuragi");
        let widget = Widget { name: "Palanca".into(), group: String::new(), content };
        let library = Library { widgets: vec![widget], ..Library::default() };
        let repository = FileWidgetRepository::new(None);
        repository.share(&path, &library).unwrap();
        let read = repository.bring(&path).unwrap().widgets.remove(0);
        is_whole(&read.content, noise(&read.content));

        // Two of them in a diagram that already has something else.
        let mut other = EditorState::default();
        let song = SoundReader::from_voice(&koto(0.2, 500.0, 8000), 8000);
        draw_lever(&mut other, Some(&song));
        other.delete_selection();
        other.use_widget(&read.content);
        other.use_widget(&read.content);
        let copies = other.selection_content();
        is_whole(&copies, noise(&copies));
        let kept = other.diagram().noises().len();
        assert_eq!(kept, usize::from(sound.is_some()) + 1, "each sound once");
    }
}

#[test]
fn a_file_without_its_sound_is_refused() {
    let mut state = EditorState::default();
    let own = SoundReader::from_voice(&koto(0.1, 330.0, 8000), 8000);
    draw_lever(&mut state, Some(&own));
    let file = yuragi::features::editor::DiagramFile::from_diagram(state.diagram());
    let mut value = serde_json::to_value(&file).unwrap();
    value["sounds"]["noises"] = serde_json::json!([]);
    let file: yuragi::features::editor::DiagramFile = serde_json::from_value(value).unwrap();
    assert!(file.into_draft().is_err());
}

#[test]
fn every_sound_of_the_app_is_right() {
    for kind in ReadyNoise::ALL {
        let sound = NoiseMaker::make(kind);
        let wave = sound.wave();
        let at = |index: usize| f32::from(wave.samples[index]).abs() / f32::from(i16::MAX);
        let count = wave.samples.len();
        assert!((0.03..2.0).contains(&sound.seconds()), "{kind:?}");
        assert!(at(0) < 0.02 && at(count - 1) < 0.02, "{kind:?} makes a click at an end");
        let loudest = (0..count).map(at).fold(0.0, f32::max);
        assert!((0.6..0.8).contains(&loudest), "{kind:?}: {loudest}");
        assert_eq!(NoiseMaker::make(kind), sound, "always the same");
    }
}

#[test]
fn two_sounds_at_once_do_not_break_and_then_nothing_is_left() {
    let format = SoundFormat { rate: 44_100, sides: 2 };
    let shot = |kind| Shot { sound: NoiseMaker::make(kind), gain: 2.0, along: 0.0 };
    let mut shots = vec![shot(ReadyNoise::Boom), shot(ReadyNoise::Clack)];
    let mut out = vec![0.0; 44_100 * 4];
    Shot::fill(&mut shots, format, &mut out);
    assert!(out.iter().all(|one| one.abs() <= 1.0));
    assert!(out.iter().any(|one| one.abs() > 0.3));
    assert!(shots.is_empty());
    assert!(out[44_100 * 3..].iter().all(|one| *one == 0.0));
}

#[test]
fn it_is_used_with_the_pointer_and_with_the_keyboard() {
    let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_editor();
    let sound = FakeSound::default();
    let editor = harness.state_mut().editor_mut();
    editor.room = sound.room();
    let lever = draw_lever(editor, None);
    editor.start_test();
    harness.run_steps(30);
    let place = |harness: &crate::helpers::AppHarness| {
        harness.state().editor().player().unwrap().diagram().shape(lever).unwrap().frame.min
    };
    let was = place(&harness);
    harness.get_by_label("Rectangle: Palanca").focus();
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(3);
    assert!((place(&harness) - was - Vec2::X * 16.0).length() < 0.1);
    let sparks = harness.state().editor().stage.moment(lever);
    assert!(matches!(sparks, Some(Moment::Pose(_))), "{sparks:?}");
    assert!(sound.hear(800).iter().any(|one| one.abs() > 0.05), "it is heard");
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    assert!(sound.hear(2400).iter().any(|one| one.abs() > 0.05));
}

#[test]
fn what_is_dragged_while_drawing_can_let_sparks_out_and_sound() {
    let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_editor();
    let sound = FakeSound::default();
    let mut gestures = Gestures::default();
    gestures.carry.kind = GestureKind::Recipe(Recipe::Trick(TrickKind::Sparks));
    gestures.land.kind = GestureKind::Recipe(Recipe::Jelly);
    gestures.land.noise = Some(ReadyNoise::Drop);
    harness.state_mut().library_mut().set_gestures(gestures);
    harness.run_steps(2);
    let editor = harness.state_mut().editor_mut();
    editor.room = sound.room();
    let id = editor.add_shape(yuragi::features::editor::ShapeKind::Ellipse, egui::pos2(0.0, 0.0));
    harness.run_steps(60);
    let recipe =
        |harness: &crate::helpers::AppHarness| match harness.state().editor().stage.moment(id) {
            Some(Moment::Pose(pose)) => Some(pose),
            _ => None,
        };
    let editor = harness.state_mut().editor_mut();
    editor.start_move(egui::pos2(0.0, 0.0));
    editor.drag_to(egui::pos2(30.0, 0.0), true, false);
    harness.run_steps(3);
    let pose = recipe(&harness).unwrap();
    assert_eq!(pose.trick.unwrap().kind, TrickKind::Sparks);
    harness.state_mut().editor_mut().finish_gesture(egui::pos2(30.0, 0.0), None);
    harness.run_steps(3);
    let pose = recipe(&harness).unwrap();
    assert!(pose.trick.is_none() && pose.scale != Vec2::splat(1.0), "{pose:?}");
    assert!(sound.hear(800).iter().any(|one| one.abs() > 0.05), "it is heard");
}

#[test]
fn a_new_connector_draws_itself() {
    let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_editor();
    let editor = harness.state_mut().editor_mut();
    let ids = [0.0, 400.0].map(|x| {
        editor.add_shape(yuragi::features::editor::ShapeKind::Ellipse, egui::pos2(x, 0.0))
    });
    editor.select(ids);
    editor.connect_selection();
    let one = editor.diagram().connectors()[0].id;
    let mut last = 0.0;
    for _ in 0..60 {
        harness.run_steps(1);
        let now = harness.state().editor().stage.drawn(one);
        assert!(now >= last);
        last = now;
    }
    assert!((last - 1.0).abs() < f32::EPSILON);
}

#[test]
fn the_timeline_uses_it_and_it_does_the_same() {
    let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_editor();
    let sound = FakeSound::default();
    let editor = harness.state_mut().editor_mut();
    editor.room = sound.room();
    let lever = draw_lever(editor, None);
    let was = editor.diagram().shape(lever).unwrap().frame.min;
    editor.select([lever]);
    editor.toggle_film();
    editor.reel.time = 1.0;
    editor.add_clip(Recipe::Use);
    editor.go_to(0.8);
    let drawing = editor.diagram().clone();
    harness.run_steps(3);
    assert!(sound.hear(400).iter().all(|one| *one == 0.0));
    harness.state_mut().editor_mut().play_film(true);
    harness.run_steps(14);
    let editor = harness.state().editor();
    assert!(editor.reel.time > 1.05, "{}", editor.reel.time);
    let seen = editor.stage.moment(lever);
    let turns = matches!(seen, Some(Moment::Pose(pose)) if pose.turn.abs() > 0.001);
    assert!(turns, "{seen:?} at {}", editor.reel.time);
    assert!(sound.hear(1600).iter().any(|one| one.abs() > 0.05), "it is heard");
    harness.run_steps(70);
    let editor = harness.state().editor();
    let place = editor.scene().shape(lever).unwrap().frame.min;
    assert!((place - was - vec2(16.0, 0.0)).length() < 0.1, "it went to the side");
    assert_eq!(editor.diagram(), &drawing, "the drawing is as it was");
    // At another moment it is as before.
    harness.state_mut().editor_mut().go_to(0.0);
    harness.run_steps(3);
    let place = harness.state().editor().scene().shape(lever).unwrap().frame.min;
    assert_eq!(place, was);
    // And when it is presented, too.
    let editor = harness.state_mut().editor_mut();
    editor.start_show(false);
    editor.reel.time = 0.9;
    harness.run_steps(120);
    let player = harness.state().editor().player().unwrap();
    let place = player.diagram().shape(lever).unwrap().frame.min;
    assert!((place - was - vec2(16.0, 0.0)).length() < 0.1);
}

#[test]
fn it_is_written_in_the_code_of_the_timeline() {
    let mut state = EditorState::default();
    let lever = draw_lever(&mut state, None);
    let names = [(lever, "Palanca".to_owned())];
    let code = "película 4\n\n\"Palanca\" desde 0\n  en 1: usar 0.6";
    state.set_film_code(code.to_owned(), &names);
    assert_eq!(state.diagram().film().used(0.0, 4.0), [lever]);
    assert!(state.diagram().film().used(0.0, 1.0).is_empty());
}
