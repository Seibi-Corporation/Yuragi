//! WCAG 2.2 AA: 4.5:1 for text (1.4.3), 3:1 for outlines and icons (1.4.11).

use egui::Color32;
use yuragi::core::theme::{YuragiBackdrop, YuragiColors, YuragiSwatch, YuragiTheme};

use crate::helpers::contrast::contrast;

const TEXT: f32 = 4.5;
const GRAPHIC: f32 = 3.0;

fn check(theme: YuragiTheme, name: &str, front: Color32, back: Color32, least: f32) {
    let found = contrast(front, back);
    assert!(found >= least, "{theme:?}, {name}: {found:.2} is under {least}");
}

#[test]
fn text_reads_on_every_page_and_panel() {
    for theme in YuragiTheme::ALL {
        let colors = YuragiColors::for_theme(theme);
        for back in [colors.background, colors.surface] {
            check(theme, "text", colors.text, back, TEXT);
            check(theme, "muted", colors.muted, back, TEXT);
            check(theme, "link", colors.link, back, TEXT);
            check(theme, "border", colors.border, back, GRAPHIC);
            check(theme, "selection", colors.selection, back, GRAPHIC);
            check(theme, "focus ring", colors.focus_ring, back, GRAPHIC);
        }
        for back in [colors.hover, colors.pressed] {
            check(theme, "text of an open button", colors.text, back, TEXT);
        }
    }
}

#[test]
fn buttons_read_in_every_state() {
    for theme in YuragiTheme::ALL {
        let colors = YuragiColors::for_theme(theme);
        for (name, fill) in
            [("primary", colors.primary), ("accent", colors.accent), ("danger", colors.danger)]
        {
            for back in [fill.rest, fill.hover, fill.pressed] {
                check(theme, name, fill.text, back, TEXT);
            }
            assert_ne!(fill.rest, fill.hover, "{theme:?}, {name}: hover does not show");
            assert_ne!(fill.hover, fill.pressed, "{theme:?}, {name}: pressed does not show");
        }
    }
}

#[test]
fn notices_read_and_their_outline_shows() {
    for theme in YuragiTheme::ALL {
        let colors = YuragiColors::for_theme(theme);
        for (name, tint) in [
            ("info", colors.info),
            ("success", colors.success),
            ("warning", colors.warning),
            ("error", colors.error),
        ] {
            check(theme, name, tint.text, tint.fill, TEXT);
            check(theme, name, tint.text, colors.background, GRAPHIC);
            check(theme, name, tint.text, colors.surface, GRAPHIC);
        }
    }
}

#[test]
fn every_color_of_a_shape_reads_in_every_theme() {
    for theme in YuragiTheme::ALL {
        let canvas = YuragiColors::for_theme(theme).background;
        for swatch in YuragiSwatch::ALL {
            let name = format!("{swatch:?}");
            let colors = swatch.colors(theme);
            check(theme, &name, colors.text, colors.fill, TEXT);
            check(theme, &name, colors.outline, canvas, GRAPHIC);
        }
    }
}

#[test]
fn a_diagram_reads_on_every_background() {
    for app in YuragiTheme::ALL {
        for backdrop in YuragiBackdrop::ALL {
            let (theme, back) = (backdrop.theme(app), backdrop.color(app));
            let colors = YuragiColors::for_theme(theme);
            let name = format!("{backdrop:?} in {app:?}");
            check(theme, &name, colors.text, back, TEXT);
            check(theme, &name, colors.muted, back, TEXT);
            check(theme, &name, colors.selection, back, GRAPHIC);
            check(theme, &name, colors.focus_ring, back, GRAPHIC);
            for swatch in YuragiSwatch::ALL {
                check(
                    theme,
                    &format!("{swatch:?} on {name}"),
                    swatch.colors(theme).outline,
                    back,
                    GRAPHIC,
                );
            }
        }
    }
}

#[test]
fn words_are_read_over_any_color() {
    for red in (0..=255).step_by(15) {
        for green in (0..=255).step_by(15) {
            for blue in (0..=255).step_by(15) {
                let fill = Color32::from_rgb(red, green, blue);
                let found = contrast(YuragiColors::over(fill), fill);
                assert!(found >= 4.0, "{fill:?}: {found}");
            }
        }
    }
}
