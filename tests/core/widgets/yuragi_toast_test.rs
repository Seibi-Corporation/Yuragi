use egui::{Event, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::theme::YuragiTypography;
use yuragi::core::widgets::{YuragiToast, YuragiTone};

const PLACE: Rect = Rect { min: Pos2::ZERO, max: pos2(800.0, 400.0) };
const MESSAGE: &str = "Your work is back";

/// A toast that stays until it says it is gone.
fn toast() -> Harness<'static, bool> {
    let mut harness = Harness::builder()
        .with_size(PLACE.size())
        .with_step_dt(1.0 / 30.0)
        .with_max_steps(200)
        .with_context_setup(YuragiTypography::install)
        .build_ui_state(
            |ui, is_gone: &mut bool| {
                if !*is_gone {
                    let toast = YuragiToast::new(MESSAGE, YuragiTone::Info, "Close");
                    *is_gone = toast.show(ui.ctx(), PLACE).is_some();
                }
            },
            false,
        );
    harness.run();
    harness
}

fn swipe(harness: &mut Harness<'static, bool>, by: f32) {
    let from = harness.get_by_label(MESSAGE).rect().center();
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    harness.hover_at(from);
    harness.step();
    harness.event(button(from, true));
    harness.step();
    for part in [0.3, 0.7, 1.0] {
        harness.hover_at(from + vec2(by * part, 0.0));
        harness.step();
    }
    harness.event(button(from + vec2(by, 0.0), false));
    harness.run();
}

#[test]
fn it_floats_in_the_middle_near_the_bottom() {
    let harness = toast();
    let message = harness.get_by_label(MESSAGE).rect();
    let close = harness.get_by_label("Close").rect();
    let middle = f32::midpoint(message.left(), close.right());
    assert!((middle - 400.0).abs() < 40.0, "{middle}");
    assert!(close.bottom() < 400.0 && message.top() > 300.0);
}

#[test]
fn a_swipe_to_any_side_takes_it_away() {
    for by in [-220.0, 220.0] {
        let mut harness = toast();
        swipe(&mut harness, by);
        assert!(*harness.state(), "{by}");
    }
}

#[test]
fn a_short_swipe_brings_it_back_to_the_middle() {
    let mut harness = toast();
    let before = harness.get_by_label(MESSAGE).rect();
    swipe(&mut harness, 50.0);
    assert!(!*harness.state());
    assert!((harness.get_by_label(MESSAGE).rect().left() - before.left()).abs() < 1.0);
}

#[test]
fn its_button_takes_it_away() {
    let mut harness = toast();
    harness.get_by_label("Close").click();
    harness.run();
    assert!(*harness.state());
}
