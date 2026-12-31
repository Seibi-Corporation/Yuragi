//! Every lesson, from its card to its end, as a person would do it.

use egui::{Key, Modifiers, PointerButton, Pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::app::AppScreen;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{Lesson, LessonStep, ShapeKind};

use crate::helpers::{AppHarness, Scene};

fn texts() -> &'static yuragi::core::l10n::YuragiTexts {
    AppLanguage::English.texts()
}

fn step(harness: &AppHarness) -> Option<LessonStep> {
    harness.state().editor().learning().and_then(|learning| learning.step())
}

fn start(lesson: Lesson, name: &str) -> AppHarness {
    let mut harness = Scene { size: vec2(1280.0, 800.0), ..Scene::default() }.open_learn();
    harness.get_by_label_contains(name).click();
    harness.run_steps(5);
    assert_eq!(harness.state().screen(), AppScreen::Editor);
    assert_eq!(step(&harness), lesson.steps().first().copied());
    harness
}

fn press(harness: &mut AppHarness, name: &str) {
    // What is drawn can have the same name: the control comes first.
    harness.query_all_by_label(name).next().unwrap().scroll_to_me();
    harness.run_steps(3);
    harness.query_all_by_label(name).next().unwrap().click();
    harness.run_steps(4);
}

fn click_at(harness: &mut AppHarness, place: Pos2) {
    harness.hover_at(place);
    harness.step();
    for pressed in [true, false] {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        harness.event(egui::Event::PointerButton { pos: place, button, pressed, modifiers });
        harness.step();
    }
}

fn middle(harness: &AppHarness, kind: ShapeKind) -> Pos2 {
    let editor = harness.state().editor();
    let shape = editor.scene().shapes().iter().find(|shape| shape.kind == kind).unwrap();
    editor.camera.to_screen(shape.frame.center())
}

/// Does what a step says.
fn follow(harness: &mut AppHarness, step: LessonStep) {
    let texts = texts();
    let name = match step {
        LessonStep::AddFigure => texts.editor_rounded,
        LessonStep::AddAnother => texts.editor_ellipse,
        LessonStep::AddSwitch => texts.editor_switch,
        LessonStep::AddLamp => texts.editor_lamp,
        LessonStep::Connect => texts.editor_connect,
        LessonStep::Paint => texts.editor_blue,
        LessonStep::OpenText => texts.reading_title,
        LessonStep::WriteText => texts.reading_example,
        LessonStep::InsertText => texts.reading_insert,
        LessonStep::OpenFilm => texts.motion_film,
        LessonStep::AddTrack => texts.motion_film_add,
        LessonStep::Play => texts.motion_film_play,
        LessonStep::OpenVideo => texts.video_title,
        LessonStep::ChooseVideo => texts.common_cancel,
        LessonStep::Test => texts.editor_test,
        LessonStep::Stop => texts.editor_stop,
        LessonStep::Group => texts.editor_group,
        LessonStep::SaveWidget => texts.editor_widget_save,
        LessonStep::UseWidget => {
            let name = harness.state().library().widgets()[0].name.clone();
            press(harness, &name);
            return;
        }
        LessonStep::Write => {
            harness.key_press(Key::F2);
            harness.run_steps(3);
            harness.event(egui::Event::Text("Idea".to_owned()));
            harness.run_steps(2);
            let outside = harness.state().editor().camera.view().center_top() + vec2(0.0, 12.0);
            click_at(harness, outside);
            harness.run_steps(3);
            return;
        }
        LessonStep::SelectBoth => {
            harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
            harness.run_steps(3);
            return;
        }
        LessonStep::AddMove => {
            harness.get_by_label(texts.motion_film_add_clip).click();
            harness.run_steps(6);
            press(harness, yuragi::features::editor::Recipe::Pop.name(texts));
            return;
        }
        LessonStep::Press => {
            let place = middle(harness, ShapeKind::Switch);
            click_at(harness, place);
            harness.run_steps(20);
            return;
        }
    };
    press(harness, name);
}

#[test]
fn every_lesson_can_be_done_until_its_end() {
    let texts = texts();
    let names = [
        texts.learn_first,
        texts.learn_text,
        texts.learn_moves,
        texts.learn_video,
        texts.learn_rules,
        texts.learn_widgets,
    ];
    for (lesson, name) in Lesson::ALL.into_iter().zip(names) {
        let mut harness = start(lesson, name);
        for (index, now) in lesson.steps().iter().enumerate() {
            assert_eq!(step(&harness), Some(*now), "{lesson:?}");
            let place =
                texts.learn_place(&(index + 1).to_string(), &lesson.steps().len().to_string());
            assert!(harness.query_by_label(&place).is_some(), "{lesson:?} says {place}");
            follow(&mut harness, *now);
        }
        assert_eq!(step(&harness), None, "{lesson:?} is over");
        assert!(harness.query_by_label(texts.learn_done).is_some());
        harness.get_by_label(texts.learn_more).click();
        harness.run_steps(3);
        assert_eq!(harness.state().screen(), AppScreen::Learn);
        assert!(harness.state().editor().learning().is_none());
    }
}

#[test]
fn a_step_can_be_skipped_and_a_lesson_left() {
    let texts = texts();
    let mut harness = start(Lesson::Moves, texts.learn_moves);
    harness.get_by_label(texts.learn_skip).click();
    harness.run_steps(3);
    assert_eq!(step(&harness), Some(LessonStep::OpenFilm));
    harness.get_by_label(texts.learn_leave).click();
    harness.run_steps(3);
    assert!(harness.state().editor().learning().is_none());
    assert!(harness.query_by_label(texts.learn_skip).is_none());
}

#[test]
fn a_lesson_asks_before_it_takes_the_sheet() {
    let texts = texts();
    let mut harness = Scene::default().open_sample();
    let shapes = harness.state().editor().diagram().shapes().len();
    harness.key_press_modifiers(Modifiers::SHIFT, Key::F1);
    harness.run_steps(3);
    assert_eq!(harness.state().screen(), AppScreen::Learn);
    harness.get_by_label_contains(texts.learn_first).click();
    harness.run_steps(3);
    assert!(harness.state().document().question().is_some());
    harness.get_by_label(texts.common_cancel).click();
    harness.run_steps(3);
    assert_eq!(harness.state().editor().diagram().shapes().len(), shapes, "nothing was lost");
    assert!(harness.state().editor().learning().is_none());
}

#[test]
fn the_words_never_cover_what_they_point_at() {
    for size in [vec2(640.0, 480.0), vec2(1280.0, 800.0)] {
        let mut harness = Scene { size, ..Scene::default() }.open_guide();
        for _ in 0..3 {
            harness.run_steps(12);
            let target = yuragi::core::widgets::YuragiSpot::found(&harness.ctx);
            let words = harness.get_by_label(texts().learn_skip).rect();
            if let Some(target) = target {
                assert!(!target.intersects(words), "{size:?}: {target:?} is under {words:?}");
            }
            harness.get_by_label(texts().learn_skip).click();
            harness.step();
        }
    }
}

#[test]
fn a_frame_can_be_dragged_under_the_words() {
    let mut harness = start(Lesson::First, texts().learn_first);
    for step in &Lesson::First.steps()[..3] {
        follow(&mut harness, *step);
    }
    assert_eq!(step(&harness), Some(LessonStep::SelectBoth));
    let editor = harness.state().editor();
    let frames: Vec<_> = editor.diagram().shapes().iter().map(|shape| shape.frame).collect();
    assert!(!frames[0].intersects(frames[1]), "the second one has its own place");
    let around = editor.camera.rect_to_screen(frames[0].union(frames[1])).expand(20.0);
    let words = harness.get_by_label(texts().learn_skip).rect().center();
    harness.drag_at(around.left_top());
    harness.step();
    // Slowly: the panel of what was selected closes on the way.
    for part in 1..=20 {
        let goal = words.max(around.right_bottom());
        harness.hover_at(around.left_top().lerp(goal, part as f32 / 20.0));
        harness.step();
    }
    harness.drop_at(words.max(around.right_bottom()));
    harness.run_steps(3);
    assert_eq!(step(&harness), Some(LessonStep::Connect));
}
