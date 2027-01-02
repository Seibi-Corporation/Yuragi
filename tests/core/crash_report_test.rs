use std::panic;

use yuragi::core::platform::CrashReport;

#[test]
fn an_error_is_written_with_the_version_and_its_place() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("not_yet").join("errors.txt");
    let before = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    CrashReport::watch(Some(file.clone()), "Yuragi 1.2.3");
    for words in ["the first one", "the second one"] {
        panic::catch_unwind(|| panic!("{words}")).unwrap_err();
    }
    panic::set_hook(before);
    let said = std::fs::read_to_string(file).unwrap();
    for words in ["Yuragi 1.2.3", "the first one", "the second one", "crash_report_test.rs"] {
        assert!(said.contains(words), "{said}");
    }
}
