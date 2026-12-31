use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use yuragi::core::theme::YuragiTypography;
use yuragi::core::widgets::{YuragiChoice, YuragiSelect};

fn select() -> Harness<'static, u8> {
    let mut harness =
        Harness::builder().with_context_setup(YuragiTypography::install).build_ui_state(
            |ui, chosen: &mut u8| {
                let choices = [(0, "it is pressed"), (1, "it turns on"), (2, "it turns off")]
                    .map(|(value, label)| YuragiChoice { value, label });
                if let Some(value) = YuragiSelect::new("When", &choices).show(ui, *chosen) {
                    *chosen = value;
                }
            },
            0,
        );
    harness.run();
    harness
}

#[test]
fn it_opens_changes_and_closes_with_the_keyboard() {
    let mut harness = select();
    assert!(harness.query_by_label("it turns off").is_none(), "it starts closed");
    harness.get_by_role_and_label(Role::ComboBox, "When").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    harness.get_by_label("it turns off").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(*harness.state(), 2);
    assert!(harness.query_by_label("it turns off").is_none(), "it closes by itself");
}

#[test]
fn a_screen_reader_hears_what_is_chosen() {
    let harness = select();
    let value = harness.get_by_role_and_label(Role::ComboBox, "When").accesskit_node().value();
    assert_eq!(value.as_deref(), Some("it is pressed"));
}
