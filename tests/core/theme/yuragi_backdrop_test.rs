use yuragi::core::theme::{YuragiBackdrop, YuragiColors, YuragiTheme};

#[test]
fn its_colors_are_only_for_what_is_drawn_inside() {
    let ctx = egui::Context::default();
    YuragiTheme::Light.apply(&ctx);
    let outside = YuragiColors::of(&ctx);
    let inside = YuragiBackdrop::Ink.scope(&ctx, || YuragiColors::of(&ctx));
    assert_eq!(inside.background, YuragiBackdrop::Ink.color(YuragiTheme::Light));
    assert_eq!(inside.text, YuragiColors::for_theme(YuragiTheme::Dark).text);
    assert_eq!(YuragiColors::of(&ctx), outside);
}
