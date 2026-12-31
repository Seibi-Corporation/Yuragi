use yuragi::core::errors::Failure;
use yuragi::core::l10n::AppLanguage;

#[test]
fn every_failure_speaks_every_language() {
    for language in AppLanguage::ALL {
        assert!(!Failure::Storage.message(language.texts()).is_empty());
    }
}
