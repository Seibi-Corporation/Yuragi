use krilla::text::{Font, GlyphId, KrillaGlyph};
use skrifa::{FontRef, MetadataProvider as _};

use super::mark::Words;
use crate::core::theme::{YuragiTypography, YuragiWeight};

/// The fonts of the app inside a PDF, which only keeps the letters that it uses.
pub(super) struct PdfFonts {
    /// One for each weight, and the ones of the letters that they do not have.
    fonts: Vec<(Option<YuragiWeight>, Vec<u8>, Font)>,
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
    pub fn new() -> Self {
        let own = YuragiWeight::ALL.map(|weight| (Some(weight), weight.file().to_vec()));
        let others = YuragiTypography::others().into_iter().map(|file| (None, file));
        let fonts = own.into_iter().chain(others).filter_map(|(weight, file)| {
            let font = Font::new(file.clone().into(), 0)?;
            Some((weight, file, font))
        });
        Self { fonts: fonts.collect() }
    }

    /// The letters that no font has are left out, as in the window.
    pub fn runs(&self, words: &Words) -> Vec<Run<'_>> {
        let mut runs: Vec<(usize, Run<'_>)> = Vec::new();
        let ends = words.letters.iter().skip(1).map(|next| next.at);
        for (letter, end) in words.letters.iter().zip(ends.chain([words.width])) {
            let Some((index, glyph_id)) = self.find(words.weight, letter.sign) else { continue };
            let Some((_, _, font)) = self.fonts.get(index) else { continue };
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

    fn find(&self, weight: YuragiWeight, sign: char) -> Option<(usize, GlyphId)> {
        let fonts = self.fonts.iter().enumerate();
        let mut fonts = fonts.filter(|(_, (own, ..))| own.is_none_or(|own| own == weight));
        fonts.find_map(|(index, (_, file, _))| {
            let font = FontRef::new(file).ok()?;
            Some((index, GlyphId::new(font.charmap().map(sign)?.to_u32())))
        })
    }
}
