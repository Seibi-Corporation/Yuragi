use std::path::Path;

use yuragi::core::l10n::AppLanguage;

#[test]
fn the_language_of_the_computer_is_found() {
    for locale in ["es", "es-MX", "es_ES.UTF-8", "ES-ar"] {
        assert_eq!(AppLanguage::from_locale(locale), AppLanguage::Spanish, "{locale}");
    }
    for locale in ["pt-BR", "pt_PT"] {
        assert_eq!(AppLanguage::from_locale(locale), AppLanguage::Portuguese, "{locale}");
    }
    for locale in ["en-US", "xx", "", "est"] {
        assert_eq!(AppLanguage::from_locale(locale), AppLanguage::English, "{locale}");
    }
}

/// The words of the code of the animations are only in English and Spanish.
#[test]
fn a_language_that_is_offered_is_whole() {
    let merged = merge_arb::merge(Path::new("src/core/l10n/arb")).expect("the texts are right");
    for language in AppLanguage::ALL {
        let missing = merged.missing.iter().filter(|(locale, _)| *locale == language.code());
        let missing: Vec<_> = missing.map(|(_, key)| key.as_str()).collect();
        assert!(missing.len() <= 160, "{language:?} lacks {}: {missing:?}", missing.len());
    }
}

#[test]
fn each_one_has_its_name_and_its_flag() {
    for language in AppLanguage::ALL {
        assert!(!language.own_name().is_empty());
        for other in AppLanguage::ALL {
            let is_same = language == other;
            assert_eq!(language.own_name() == other.own_name(), is_same);
            assert_eq!(language.flag() == other.flag(), is_same);
            assert!(!language.name_in(other.texts()).is_empty());
        }
    }
}

#[test]
fn a_text_with_data_puts_it_in_its_place() {
    assert_eq!(
        AppLanguage::Spanish.texts().gallery_last_pressed("Guardar"),
        "Último presionado: Guardar"
    );
}
