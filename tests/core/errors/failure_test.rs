use yuragi::core::errors::Failure;
use yuragi::core::l10n::AppLanguage;

#[test]
fn every_failure_speaks_every_language() {
    for language in AppLanguage::ALL {
        let failures = [Failure::Storage, Failure::Unreadable, Failure::TooNew];
        let messages = failures.map(|failure| failure.message(language.texts()));
        assert!(messages[0] != messages[1] && messages[1] != messages[2]);
    }
}
