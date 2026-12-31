use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use yuragi::core::theme::YuragiTypography;
use yuragi::core::widgets::{YuragiChoice, YuragiChoiceGroup};

fn group(width: f32) -> Harness<'static, (u8, u32)> {
    let mut harness = Harness::builder()
        .with_size([width, 300.0])
        .with_context_setup(YuragiTypography::install)
        .build_ui_state(
            |ui, (chosen, changes): &mut (u8, u32)| {
                let choices = [(0, "Light"), (1, "Dark"), (2, "High contrast")]
                    .map(|(value, label)| YuragiChoice { value, label });
                if let Some(value) = YuragiChoiceGroup::new("Theme", &choices).show(ui, *chosen) {
                    *chosen = value;
                    *changes += 1;
                }
            },
            (0, 0),
        );
    harness.run();
    harness
}

#[test]
fn choosing_changes_the_value_once() {
    let mut harness = group(600.0);
    for _ in 0..2 {
        harness.get_by_label("Dark").click();
        harness.run();
    }
    assert_eq!(*harness.state(), (1, 1), "the chosen option is not a change");
}

#[test]
fn a_screen_reader_hears_which_one_is_chosen() {
    use egui::accesskit::Toggled;
    let harness = group(600.0);
    let toggled = |label| harness.get_by_label(label).accesskit_node().toggled();
    assert_eq!(toggled("Light"), Some(Toggled::True));
    assert_eq!(toggled("Dark"), Some(Toggled::False));
}

#[test]
fn options_wrap_instead_of_leaving_the_window() {
    let harness = group(200.0);
    for label in ["Light", "Dark", "High contrast"] {
        assert!(harness.get_by_label(label).rect().right() <= 200.0, "{label}");
    }
}
