use yuragi::core::theme::{YuragiColors, YuragiTheme};

#[test]
fn applying_a_theme_changes_the_colors_screens_read() {
    let ctx = egui::Context::default();
    for theme in YuragiTheme::ALL {
        theme.apply(&ctx);
        assert_eq!(YuragiTheme::current(&ctx), theme);
        assert_eq!(YuragiColors::of(&ctx), YuragiColors::for_theme(theme));
        assert_eq!(ctx.global_style().visuals.panel_fill, YuragiColors::of(&ctx).background);
    }
}
