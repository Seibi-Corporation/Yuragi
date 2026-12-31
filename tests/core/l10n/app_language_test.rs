use yuragi::core::l10n::AppLanguage;

#[test]
fn any_spanish_is_ours_and_the_rest_reads_english() {
    for locale in ["es", "es-MX", "es_ES", "ES-ar"] {
        assert_eq!(AppLanguage::from_locale(locale), AppLanguage::Spanish, "{locale}");
    }
    for locale in ["en-US", "fr", "", "est"] {
        assert_eq!(AppLanguage::from_locale(locale), AppLanguage::English, "{locale}");
    }
}

#[test]
fn a_text_with_data_puts_it_in_its_place() {
    assert_eq!(
        AppLanguage::Spanish.texts().gallery_last_pressed("Guardar"),
        "Último presionado: Guardar"
    );
}
