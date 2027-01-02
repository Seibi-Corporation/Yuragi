use yuragi::features::updates::{Reminder, Version};

#[test]
fn a_later_version_is_larger() {
    let read = |text| Version::read(text).unwrap();
    assert!(read("1.0.10") > read("1.0.9"));
    assert!(read("1.2.0") > read("1.1.9") && read("2.0.0") > read("1.9.9"));
    assert_eq!(read(" 1.0.0\n"), read("1.0.0"));
    for wrong in ["", "1", "1.0", "1.0.0.0", "v1.0.0", "1.0.x", "1.0.0-beta"] {
        assert_eq!(Version::read(wrong), None, "{wrong}");
    }
}

#[test]
fn a_reminder_is_for_the_next_day() {
    let now = 1_000_000;
    let day = 24 * 60 * 60;
    let tomorrow = Reminder::tomorrow(now);
    assert!(!tomorrow.is_time(now) && !tomorrow.is_time(now + day - 1));
    assert!(tomorrow.is_time(now + day));
    assert!(tomorrow.is_time(now - day), "the clock of the computer was wrong");
    assert!(Reminder::default().is_time(now));
}
