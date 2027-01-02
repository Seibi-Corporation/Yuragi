//! The fonts of the computer, for the letters that the ones of the app do not
//! have: the ones of Russia, Japan, China and Korea.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use egui::epaint::text::{FallbackRequest, FontProvider};
use egui::{Context, FontFamily, Id};
use egui_system_font_provider::SystemFontProvider;

/// One for each language. To look for the fonts takes its time, so it is done
/// only once.
static KNOWN: Mutex<BTreeMap<String, Arc<SystemFontProvider>>> = Mutex::new(BTreeMap::new());

/// A font of the computer.
pub struct FoundFont {
    pub name: String,
    pub file: Vec<u8>,
    /// Its place, when the file has more than one.
    pub index: u32,
}

pub struct YuragiFonts;

impl YuragiFonts {
    fn of(language: &str) -> Arc<SystemFontProvider> {
        let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
        let new = || Arc::new(SystemFontProvider::new().with_locale(Some(language)));
        Arc::clone(known.entry(language.to_owned()).or_insert_with(new))
    }

    /// From now on, what this window lacks is looked for as this language
    /// draws it: Japan and China do not draw the same letter in the same way.
    pub fn use_in(ctx: &Context, language: &'static str) {
        let id = Id::unique("yuragi_fonts");
        if ctx.data(|data| data.get_temp::<&'static str>(id)) == Some(language) {
            return;
        }
        ctx.data_mut(|data| data.insert_temp(id, language));
        ctx.set_font_providers(vec![Self::of(language)]);
    }

    /// One that has a letter.
    #[must_use]
    pub fn find(sign: char, language: &str) -> Option<FoundFont> {
        let mut cluster = [0; 4];
        let cluster = sign.encode_utf8(&mut cluster);
        let request = FallbackRequest { cluster, family: &FontFamily::Proportional };
        let found = Self::of(language).font_for(&request)?;
        let file = found.data.font.as_ref().as_ref().to_vec();
        Some(FoundFont { name: found.name, file, index: found.data.index })
    }
}
