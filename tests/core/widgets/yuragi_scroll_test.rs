use egui::{Color32, Rect, ScrollArea, pos2, vec2};
use egui_kittest::Harness;
use yuragi::core::theme::{YuragiColors, YuragiTheme, YuragiTypography};
use yuragi::core::widgets::YuragiScroll;

const TALL: f32 = 200.0;
const ALL: f32 = 600.0;

/// How dark the middle of the top edge, of the middle and of the bottom are.
fn edges(offset: f32, content: f32) -> [u8; 3] {
    let mut harness = Harness::builder()
        .with_size(vec2(TALL, TALL))
        .with_context_setup(YuragiTypography::install)
        .build_ui(move |ui| {
            egui::Area::new(egui::Id::unique("scroll")).fixed_pos(pos2(0.0, 0.0)).show(
                ui.ctx(),
                |ui| {
                    ui.painter().rect_filled(Rect::EVERYTHING, 0.0, Color32::WHITE);
                    ui.set_width(TALL);
                    let area =
                        ScrollArea::vertical().max_height(TALL).vertical_scroll_offset(offset);
                    YuragiScroll::show(area, ui, |ui| ui.allocate_space(vec2(TALL, content)));
                },
            );
        });
    harness.run_steps(8);
    let picture = harness.render().unwrap();
    [1, 100, 198].map(|y| picture.get_pixel(50, y).0[0])
}

#[test]
fn an_edge_with_something_behind_it_has_a_shadow() {
    let [top, middle, bottom] = edges(0.0, ALL);
    assert!(top == 255 && middle == 255 && bottom < 235, "{top} {middle} {bottom}");
    let [top, middle, bottom] = edges(ALL / 3.0, ALL);
    assert!(top < 235 && middle == 255 && bottom < 235, "{top} {middle} {bottom}");
    let [top, middle, bottom] = edges(ALL, ALL);
    assert!(top < 235 && middle == 255 && bottom == 255, "{top} {middle} {bottom}");
}

#[test]
fn what_fits_has_no_shadow() {
    assert_eq!(edges(0.0, TALL / 2.0), [255; 3]);
}

#[test]
fn the_shadow_is_light_over_a_dark_panel_and_dark_over_a_light_one() {
    for theme in [YuragiTheme::Light, YuragiTheme::Dark, YuragiTheme::HighContrast] {
        let colors = YuragiColors::for_theme(theme);
        let edge = colors.surface.blend(colors.shade);
        assert!(YuragiColors::contrast(edge, colors.surface) > 1.2, "{theme:?}");
        assert!(YuragiColors::contrast(edge, colors.text) > 4.5, "{theme:?}");
    }
}
