use egui::Key;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::motion::YuragiCurve;
use yuragi::features::editor::{
    Animation, BlockKind, CurveTarget, DiagramFile, EditorState, Effect, Recipe, ShapeKind, Slot,
};

use crate::helpers::{AppHarness, Scene};

fn curve(harness: &AppHarness) -> YuragiCurve {
    harness.state().editor().curve_editing().unwrap().curve
}

fn entrance(harness: &AppHarness) -> Animation {
    harness.state().editor().single_shape().unwrap().entrance.unwrap()
}

#[test]
fn the_arrows_bend_the_curve_and_use_puts_it_in_place() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_curve();
    let before = curve(&harness);
    harness.get_by_label(texts.editor_curve_start).focus();
    harness.run();
    for key in [Key::ArrowUp, Key::ArrowUp, Key::ArrowRight] {
        harness.key_press(key);
        harness.run();
    }
    let after = curve(&harness);
    assert!((after.start[1] - before.start[1] - 0.1).abs() < 0.001, "{after:?}");
    assert!((after.start[0] - before.start[0] - 0.05).abs() < 0.001, "{after:?}");
    assert_eq!(entrance(&harness).curve, before, "nothing changes until it is used");
    harness.get_by_label(texts.editor_curve_use).click();
    harness.run();
    assert_eq!(entrance(&harness).curve, after);
    harness.state_mut().editor_mut().undo();
    assert_eq!(entrance(&harness).curve, before);
}

#[test]
fn a_handle_is_dragged() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_curve();
    let before = curve(&harness);
    let from = harness.get_by_label(texts.editor_curve_end).rect().center();
    harness.drag_at(from);
    harness.run();
    harness.hover_at(from + egui::vec2(20.0, 40.0));
    harness.run();
    harness.drop_at(from + egui::vec2(20.0, 40.0));
    harness.run();
    let after = curve(&harness);
    assert!(after.end[0] > before.end[0] && after.end[1] < before.end[1], "{after:?}");
}

#[test]
fn escape_leaves_everything_as_it_was() {
    let mut harness = Scene::default().open_curve();
    let before = entrance(&harness);
    harness.state_mut().editor_mut().curve_editing_mut().unwrap().curve = YuragiCurve::LINEAR;
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().editor().curve_editing().is_none());
    assert_eq!(entrance(&harness), before);
}

#[test]
fn a_curve_with_a_name_is_offered_from_then_on() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_curve();
    harness.state_mut().editor_mut().curve_editing_mut().unwrap().name = "Mine".into();
    harness.run();
    harness.get_by_label(texts.editor_curve_save).click();
    harness.run();
    assert_eq!(harness.state().library().curves()[0].name, "Mine");
    assert!(harness.query_by_label("Mine").is_some());
}

#[test]
fn the_curve_of_a_morph_is_edited_too_and_goes_to_the_file() {
    let mut state = EditorState::default();
    let a = state.add_shape(ShapeKind::Rectangle, egui::pos2(80.0, 40.0));
    let b = state.add_shape(ShapeKind::Ellipse, egui::pos2(480.0, 40.0));
    let script = state.add_action(a);
    let effect = Effect::Morph { into: b, seconds: 0.5, curve: YuragiCurve::LINEAR };
    let kind = BlockKind::Do { target: a, effect };
    let block = state.add_block(Slot { script, within: None, index: 0 }, kind).unwrap();
    state.set_entrance(b, Some(Animation::new(Recipe::Drop, 1.5)));
    state.edit_curve(CurveTarget::Block(block), YuragiCurve::LINEAR);
    state.curve_editing_mut().unwrap().curve = YuragiCurve::OVERSHOOT;
    state.use_curve();
    let kind = &state.diagram().block(block).unwrap().kind;
    let BlockKind::Do { effect: Effect::Morph { curve, .. }, .. } = kind else {
        panic!("{kind:?}")
    };
    assert_eq!(*curve, YuragiCurve::OVERSHOOT);
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let file: DiagramFile = serde_json::from_str(&text).unwrap();
    assert_eq!(&file.into_draft().unwrap().diagram, state.diagram());
}
