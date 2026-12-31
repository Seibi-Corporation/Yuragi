use yuragi::core::theme::YuragiTheme;
use yuragi::features::settings::{AppSettings, Appearance};

#[test]
fn system_follows_the_computer_and_the_rest_do_not() {
    assert_eq!(Appearance::System.theme(true), YuragiTheme::Dark);
    assert_eq!(Appearance::System.theme(false), YuragiTheme::Light);
    for dark in [true, false] {
        assert_eq!(Appearance::Light.theme(dark), YuragiTheme::Light);
        assert_eq!(Appearance::Dark.theme(dark), YuragiTheme::Dark);
        assert_eq!(Appearance::HighContrast.theme(dark), YuragiTheme::HighContrast);
    }
}

#[test]
fn a_file_from_another_version_still_opens() {
    let read: AppSettings = serde_json::from_str(r#"{"appearance":"dark","new":1}"#).unwrap();
    assert_eq!(read, AppSettings { appearance: Appearance::Dark, ..AppSettings::default() });
}
