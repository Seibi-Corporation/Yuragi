//! The drawings of the things of a system, made for the app. In their files the
//! colors are only numbers, and here they get the ones of the theme.

mod files;

use egui::Color32;

use super::super::models::{Diagram, Label};
use super::SvgReader;
use crate::core::theme::{YuragiSwatch, YuragiSwatchColors};

/// A drawing, and the color that says what it is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawnPicture {
    svg: &'static str,
    pub swatch: YuragiSwatch,
}

#[must_use]
pub const fn picture_of(label: Label) -> DrawnPicture {
    let (svg, swatch) = files::of(label);
    DrawnPicture { svg, swatch }
}

impl DrawnPicture {
    /// Its parts. `line` is for the edges, and `paper` for what is empty.
    #[must_use]
    pub fn draw(&self, line: Color32, colors: YuragiSwatchColors, paper: Color32) -> Diagram {
        let mut parts = SvgReader::read(self.svg).unwrap_or_default();
        let color = |was: [u8; 4]| match was[2] {
            1 => line.to_array(),
            2 => colors.outline.to_array(),
            3 => colors.fill.to_array(),
            _ => paper.to_array(),
        };
        let ids: Vec<_> = parts.shapes().iter().map(|shape| shape.id).collect();
        for id in ids {
            let Some(shape) = parts.shape_mut(id) else { continue };
            shape.drawing = shape.drawing.as_ref().map(|drawing| {
                let paint = drawing.paint().map(|mut paint| {
                    (paint.fill, paint.line) = (paint.fill.map(color), paint.line.map(color));
                    paint
                });
                drawing.painted(paint)
            });
        }
        parts
    }
}
