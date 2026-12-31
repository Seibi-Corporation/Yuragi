use std::collections::BTreeSet;

use yuragi::core::theme::{YuragiBrand, YuragiTheme};

#[test]
fn every_logo_file_opens() {
    for theme in YuragiTheme::ALL {
        for file in [YuragiBrand::horizontal(theme), YuragiBrand::symbol(theme)] {
            assert!(image::load_from_memory(file.png).is_ok(), "{}", file.name);
        }
    }
    assert!(image::load_from_memory(YuragiBrand::WINDOW_ICON).is_ok());
}

#[test]
fn dark_uses_the_logo_made_for_dark() {
    let names: BTreeSet<_> =
        YuragiTheme::ALL.map(|theme| YuragiBrand::symbol(theme).name).into_iter().collect();
    assert_eq!(names.len(), 2);
    assert_eq!(YuragiBrand::symbol(YuragiTheme::Dark).name, "symbol_on_ink");
}
