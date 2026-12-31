use crate::core::l10n::AppLanguage;

/// The language of the computer, or English when it does not say.
#[must_use]
pub fn system_language() -> AppLanguage {
    AppLanguage::from_locale(&sys_locale::get_locale().unwrap_or_default())
}
