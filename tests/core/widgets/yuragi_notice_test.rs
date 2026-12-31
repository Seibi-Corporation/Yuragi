use std::collections::BTreeSet;

use yuragi::core::widgets::YuragiTone;

#[test]
fn every_tone_has_its_own_icon() {
    let tones = [YuragiTone::Info, YuragiTone::Success, YuragiTone::Warning, YuragiTone::Error];
    let icons: BTreeSet<_> = tones.iter().map(|tone| tone.icon().name).collect();
    assert_eq!(icons.len(), tones.len());
}
