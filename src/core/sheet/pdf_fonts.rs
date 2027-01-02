use std::collections::HashSet;

use krilla::text::{Font, GlyphId, KrillaGlyph};
use skrifa::{FontRef, MetadataProvider as _};

use super::mark::Words;
use crate::core::theme::{YuragiFonts, YuragiTypography, YuragiWeight};

/// The fonts of the app inside a PDF, which only keeps the letters that it uses.
pub(super) struct PdfFonts {
    /// One for each weight, and the ones of the letters that they do not have.
    fonts: Vec<OneFont>,
    language: String,
    /// The letters that were looked for in the computer, and are in no font.
    lost: HashSet<char>,
}

struct OneFont {
    /// Without one, it goes with all of them.
    weight: Option<YuragiWeight>,
    file: Vec<u8>,
    index: u32,
    font: Font,
}

impl OneFont {
    fn of(weight: Option<YuragiWeight>, file: Vec<u8>, index: u32) -> Option<Self> {
        let font = Font::new(file.clone().into(), index)?;
        Some(Self { weight, file, index, font })
    }
}

/// Some letters that go together, all in one font.
pub(super) struct Run<'a> {
    pub font: &'a Font,
    pub text: String,
    pub glyphs: Vec<KrillaGlyph>,
    /// How far it is from the start of its line.
    pub at: f32,
}

impl PdfFonts {
    pub fn new(language: &str) -> Self {
        let own = YuragiWeight::ALL.map(|weight| (Some(weight), weight.file().to_vec()));
        let others = YuragiTypography::others().into_iter().map(|file| (None, file));
        let fonts =
            own.into_iter().chain(others).filter_map(|(weight, file)| OneFont::of(weight, file, 0));
        Self { fonts: fonts.collect(), language: language.to_owned(), lost: HashSet::new() }
    }

    /// The letters that no font has are left out, as in the window.
    pub fn runs(&mut self, words: &Words) -> Vec<Run<'_>> {
        self.look_for(words);
        let mut runs: Vec<(usize, Run<'_>)> = Vec::new();
        let ends = words.letters.iter().skip(1).map(|next| next.at);
        for (letter, end) in words.letters.iter().zip(ends.chain([words.width])) {
            let Some((index, glyph_id)) = self.find(words.weight, letter.sign) else { continue };
            let Some(OneFont { font, .. }) = self.fonts.get(index) else { continue };
            if runs.last().is_none_or(|(last, _)| *last != index) {
                let run = Run { font, text: String::new(), glyphs: Vec::new(), at: letter.at };
                runs.push((index, run));
            }
            let Some((_, run)) = runs.last_mut() else { continue };
            let start = run.text.len();
            run.text.push(letter.sign);
            run.glyphs.push(KrillaGlyph {
                glyph_id,
                text_range: start..run.text.len(),
                x_advance: (end - letter.at) / words.size,
                x_offset: 0.0,
                y_offset: 0.0,
                y_advance: 0.0,
                location: None,
            });
        }
        runs.into_iter().map(|(_, run)| run).collect()
    }

    /// What the fonts of the app do not have, as the letters of Japan, is
    /// brought from the ones of the computer.
    fn look_for(&mut self, words: &Words) {
        for sign in words.letters.iter().map(|letter| letter.sign) {
            if self.lost.contains(&sign) || self.find(words.weight, sign).is_some() {
                continue;
            }
            let found = YuragiFonts::find(sign, &self.language);
            match found.and_then(|one| OneFont::of(None, one.file, one.index)) {
                Some(font) => self.fonts.push(font),
                None => {
                    self.lost.insert(sign);
                }
            }
        }
    }

    fn find(&self, weight: YuragiWeight, sign: char) -> Option<(usize, GlyphId)> {
        let fonts = self.fonts.iter().enumerate();
        let mut fonts = fonts.filter(|(_, one)| one.weight.is_none_or(|own| own == weight));
        fonts.find_map(|(index, one)| {
            let font = FontRef::from_index(&one.file, one.index).ok()?;
            Some((index, GlyphId::new(font.charmap().map(sign)?.to_u32())))
        })
    }
}
