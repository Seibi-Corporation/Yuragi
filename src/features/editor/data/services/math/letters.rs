use std::collections::HashMap;
use std::sync::Arc;

use kurbo::{Affine, BezPath, Shape as _};
use ratex_font::{FontId, katex_ttf_glyph_char};
use ratex_katex_fonts::ttf_bytes;
use ratex_layout::FallbackGlyphMetrics;
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider as _};

use crate::core::theme::YuragiWeight;

/// The outline of a letter with size 1, over the line where it stands.
pub(super) fn letter(font: &str, code: u32) -> Option<BezPath> {
    let of_formulas = || {
        let file = ttf_bytes(&["KaTeX_", font, ".ttf"].concat())?;
        outline(&file, katex_ttf_glyph_char(FontId::parse(font)?, code)).map(|(path, _)| path)
    };
    of_formulas().or_else(|| own(char::from_u32(code)?).map(|(path, _)| path))
}

/// What the letters of `text` that no formula has measure, as the ones with an
/// accent: they are of the font of the app.
pub(super) fn others(text: &str) -> Arc<HashMap<char, FallbackGlyphMetrics>> {
    let letters = text.chars().filter(|letter| !letter.is_ascii());
    let sizes = letters.filter_map(|letter| {
        let (path, width) = own(letter)?;
        let bounds = path.bounding_box();
        let (height, depth) = ((-bounds.y0).max(0.0), bounds.y1.max(0.0));
        Some((letter, FallbackGlyphMetrics { width, height, depth }))
    });
    Arc::new(sizes.collect())
}

fn own(letter: char) -> Option<(BezPath, f64)> {
    outline(YuragiWeight::Regular.file(), letter)
}

/// A letter of a font, and how wide it is.
fn outline(file: &[u8], letter: char) -> Option<(BezPath, f64)> {
    let font = FontRef::new(file).ok()?;
    let glyph = font.charmap().map(letter)?;
    let units = f64::from(font.metrics(Size::unscaled(), LocationRef::default()).units_per_em);
    let metrics = font.glyph_metrics(Size::unscaled(), LocationRef::default());
    let width = f64::from(metrics.advance_width(glyph)?) / units;
    let mut pen = Pen(BezPath::new());
    let settings = DrawSettings::unhinted(Size::unscaled(), LocationRef::default());
    font.outline_glyphs().get(glyph)?.draw(settings, &mut pen).ok()?;
    // In a font, up is more.
    let scale = Affine::scale_non_uniform(units.recip(), -units.recip());
    Some((scale * pen.0, width))
}

struct Pen(BezPath);

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((f64::from(x), f64::from(y)));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((f64::from(x), f64::from(y)));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.0.quad_to((f64::from(cx0), f64::from(cy0)), (f64::from(x), f64::from(y)));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.curve_to(
            (f64::from(cx0), f64::from(cy0)),
            (f64::from(cx1), f64::from(cy1)),
            (f64::from(x), f64::from(y)),
        );
    }

    fn close(&mut self) {
        self.0.close_path();
    }
}
