use yuragi::core::theme::{YuragiBackdrop, YuragiColors, YuragiDress, YuragiSwatch, YuragiTheme};

use crate::helpers::contrast::contrast;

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

#[test]
fn every_dress_is_read_well() {
    for app in YuragiTheme::ALL {
        for dress in YuragiDress::ALL {
            let paper = YuragiBackdrop::default();
            let (theme, back) = (dress.theme(paper, app), dress.color(paper, app));
            let colors = YuragiColors::for_theme(theme);
            assert!(contrast(colors.text, back) >= 4.5, "{dress:?}");
            let marks = [colors.selection, colors.focus_ring];
            assert!(marks.iter().all(|mark| contrast(*mark, back) >= 3.0), "{dress:?}");
            let mut seen = Vec::new();
            for swatch in YuragiSwatch::ALL {
                let one = swatch.colors(theme);
                let found = [contrast(one.text, one.fill), contrast(one.outline, back)];
                assert!(found[0] >= 4.5 && found[1] >= 3.0, "{dress:?} {swatch:?} {found:?}");
                // Two of them are never the same.
                let look = (one.fill, one.outline);
                assert!(!seen.contains(&look), "{dress:?} {swatch:?}");
                seen.push(look);
            }
        }
    }
}

#[test]
fn who_needs_contrast_has_it_in_any_dress() {
    for dress in YuragiDress::ALL {
        let theme = dress.theme(YuragiBackdrop::default(), YuragiTheme::HighContrast);
        assert_eq!(theme, YuragiTheme::HighContrast);
    }
}
