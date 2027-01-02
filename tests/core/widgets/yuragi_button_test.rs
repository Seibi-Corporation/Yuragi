use egui::Key;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use yuragi::core::theme::{YuragiSizes, YuragiTypography};
use yuragi::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiCheck};

fn counter(enabled: bool) -> Harness<'static, u32> {
    let mut harness =
        Harness::builder().with_context_setup(YuragiTypography::install).build_ui_state(
            move |ui, presses: &mut u32| {
                let button = YuragiButton::new("Save", YuragiButtonVariant::Primary);
                if button.enabled(enabled).show(ui).clicked() {
                    *presses += 1;
                }
            },
            0,
        );
    harness.run();
    harness
}

#[test]
fn answers_the_mouse_and_the_keyboard() {
    let mut harness = counter(true);
    harness.get_by_label("Save").click();
    harness.run();
    assert_eq!(*harness.state(), 1);
    for key in [Key::Enter, Key::Space] {
        harness.get_by_label("Save").focus();
        harness.run();
        harness.key_press(key);
        harness.run();
    }
    assert_eq!(*harness.state(), 3);
}

#[test]
fn a_disabled_button_does_nothing_and_says_so() {
    let mut harness = counter(false);
    harness.get_by_label("Save").click();
    harness.run();
    assert_eq!(*harness.state(), 0);
    assert!(harness.get_by_label("Save").accesskit_node().is_disabled());
}

#[test]
fn is_big_enough_to_hit() {
    let harness = counter(true);
    let rect = harness.get_by_label("Save").rect();
    assert!(rect.height() >= YuragiSizes::CONTROL && rect.width() >= YuragiSizes::CONTROL);
}

#[test]
fn long_words_go_on_below_and_stay_inside() {
    const LONG: &str = "Move every one of them to the nearest beat";
    const COLUMN: f32 = 180.0;
    let harness = Harness::builder().with_context_setup(YuragiTypography::install).build_ui(|ui| {
        ui.set_width(COLUMN);
        YuragiButton::new(LONG, YuragiButtonVariant::Secondary).show(ui);
        YuragiCheck::new("Mark all that cannot be late today", false).show(ui);
        ui.horizontal(|ui| YuragiButton::new("Save", YuragiButtonVariant::Secondary).show(ui));
    });
    for (words, is_tall) in
        [(LONG, true), ("Mark all that cannot be late today", true), ("Save", false)]
    {
        let size = harness.get_by_label(words).rect().size();
        assert!(size.x <= COLUMN, "{words}: {size:?}");
        assert_eq!(size.y > YuragiSizes::CONTROL, is_tall, "{words}: {size:?}");
    }
}
