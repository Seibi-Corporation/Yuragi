use std::collections::BTreeSet;

use yuragi::core::theme::YuragiIcons;

#[test]
fn icons_have_their_own_name_and_stay_inside_the_grid() {
    let names: BTreeSet<_> = YuragiIcons::ALL.iter().map(|icon| icon.name).collect();
    assert_eq!(names.len(), YuragiIcons::ALL.len(), "two icons share a name");
    for icon in YuragiIcons::ALL {
        assert!(!icon.lines.is_empty() || !icon.circles.is_empty(), "{} is empty", icon.name);
        for (x, y) in icon.lines.iter().copied().flatten() {
            assert!((2.0..=22.0).contains(x) && (2.0..=22.0).contains(y), "{}", icon.name);
        }
    }
}
