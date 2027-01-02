use egui::{Color32, Sense, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::theme::{YuragiIcons, YuragiTypography};
use yuragi::core::widgets::{YuragiIconButton, YuragiMenu};

const FILL: Color32 = Color32::from_rgb(200, 0, 0);

/// The color at the bottom edge of a menu with a solid block this tall.
fn bottom_edge(tall: f32) -> Color32 {
    let mut harness = Harness::builder()
        .with_size([400.0, 300.0])
        .with_context_setup(YuragiTypography::install)
        .wgpu()
        .build_ui(move |ui| {
            let button = YuragiIconButton::new(YuragiIcons::SETTINGS, "Menu").show(ui);
            YuragiMenu::show(&button, |ui| {
                let (block, response) =
                    ui.allocate_exact_size(vec2(200.0, tall), Sense::focusable_noninteractive());
                response
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Block"));
                ui.painter().rect_filled(block, 0.0, FILL);
            });
        });
    harness.run();
    harness.get_by_label("Menu").click();
    harness.run();
    let block = harness.get_by_label("Block").rect();
    let bottom = block.bottom().min(300.0) - 1.0;
    let picture = harness.render().unwrap();
    // The last row that shows any red.
    let x = block.center().x as u32;
    let red = |y: &u32| {
        let [r, g, ..] = picture.get_pixel(x, *y).0;
        r > g.saturating_add(8)
    };
    let last = (0..=bottom as u32).rev().find(red).unwrap();
    let [r, g, b, _] = picture.get_pixel(x, last).0;
    Color32::from_rgb(r, g, b)
}

#[test]
fn its_edge_fades_only_when_there_is_more_below() {
    assert_eq!(bottom_edge(100.0), FILL, "everything is in view");
    assert_ne!(bottom_edge(900.0), FILL, "there is more");
}

#[test]
fn a_menu_with_little_is_small() {
    let mut harness =
        Harness::builder().with_context_setup(YuragiTypography::install).build_ui(|ui| {
            let button = YuragiIconButton::new(YuragiIcons::SETTINGS, "Menu").show(ui);
            YuragiMenu::show(&button, |ui| {
                ui.allocate_exact_size(vec2(200.0, 80.0), Sense::hover());
                let menu = ui.ctx().memory(|memory| memory.area_rect(ui.layer_id().id));
                assert!(menu.is_none_or(|menu| menu.height() < 130.0), "{menu:?}");
            });
        });
    harness.get_by_label("Menu").click();
    harness.run();
    harness.run();
}
