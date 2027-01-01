use std::sync::Arc;

use egui::{Color32, Id, Painter, Rect};

use super::super::super::super::data::models::{Diagram, Label};
use super::super::super::super::data::services::picture_of;
use super::super::drawing::canvas_overlay::picture;
use crate::core::theme::{YuragiSwatch, YuragiTheme};

/// The colors of a drawing: its own, the ones of what happens to it, or none
/// when it does not count any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThingLook {
    Own,
    Tinted(YuragiSwatch),
    Faint { line: Color32, paper: Color32 },
}

/// Paints the drawing of a thing of a system.
pub struct ThingPainter;

impl ThingPainter {
    pub fn paint(painter: &Painter, label: Label, place: Rect, look: ThingLook) {
        let ctx = painter.ctx();
        let theme = YuragiTheme::current(ctx);
        let id = Id::unique(("yuragi_thing", label, look, theme));
        let kept = ctx.data(|data| data.get_temp::<Arc<Diagram>>(id));
        let drawn = kept.unwrap_or_else(|| {
            let drawn = Arc::new(Self::draw(label, look, theme));
            ctx.data_mut(|data| data.insert_temp(id, Arc::clone(&drawn)));
            drawn
        });
        picture(painter, &drawn, place, theme);
    }

    pub fn draw(label: Label, look: ThingLook, theme: YuragiTheme) -> Diagram {
        let file = picture_of(label);
        let paper = YuragiSwatch::Paper.colors(theme);
        let (line, colors, paper) = match look {
            ThingLook::Own => (paper.outline, file.swatch.colors(theme), paper.fill),
            ThingLook::Tinted(swatch) => {
                let colors = swatch.colors(theme);
                (colors.outline, colors, paper.fill)
            }
            ThingLook::Faint { line, paper: behind } => {
                let mut colors = paper;
                (colors.outline, colors.fill) = (line, behind);
                (line, colors, behind)
            }
        };
        file.draw(line, colors, paper)
    }
}
