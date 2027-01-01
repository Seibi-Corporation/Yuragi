use egui::{Rect, StrokeKind, Ui};

use super::super::super::super::data::models::{Shape, ShapeKind, Skin, Texture};
use super::super::super::super::data::services::Outline;
use super::super::super::state::EditorState;
use super::super::painters::texture_painter::TexturePainter;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiBorders, YuragiColors, YuragiSpacing};
use crate::core::widgets::{YuragiChoice, YuragiNumberField, YuragiSelect};

/// The texture of the selected figures, and how large it is.
pub struct TextureFields;

impl TextureFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let can =
            |shape: &&Shape| Outline::is_whole(shape.kind) || shape.kind == ShapeKind::Drawing;
        let Some(first) = state.selected_shapes().find(can).cloned() else { return };
        let mut choices = vec![YuragiChoice { value: None, label: texts.editor_no_texture }];
        if first.picture.is_some() {
            choices.push(YuragiChoice { value: Some(Skin::Photo), label: Skin::Photo.name(texts) });
        }
        if first.kind != ShapeKind::Picture {
            let skins = Skin::ALL.into_iter();
            choices.extend(
                skins.map(|skin| YuragiChoice { value: Some(skin), label: skin.name(texts) }),
            );
        }
        if choices.len() < 2 {
            return;
        }
        ui.add_space(YuragiSpacing::GAP_4);
        let swatch = first.swatch;
        let picture = |ui: &Ui, place: Rect, skin: Option<Skin>| {
            let Some(skin) = skin else { return };
            let mut shape = Shape::sample(ShapeKind::Rounded, place, swatch);
            shape.texture = Some(Texture::new(skin));
            shape.picture.clone_from(&first.picture);
            let border = egui::Stroke::new(YuragiBorders::THIN, YuragiColors::of(ui.ctx()).border);
            TexturePainter::paint(ui.painter(), &shape, place, 0.5);
            ui.painter().rect_stroke(place, 0.0, border, StrokeKind::Outside);
        };
        let now = first.texture;
        let select = YuragiSelect::new(texts.editor_texture, &choices).pictures(&picture);
        if let Some(skin) = select.show(ui, now.map(|texture| texture.skin)) {
            let size = now.map_or(Texture::USUAL, |texture| texture.size);
            state.set_texture(skin.map(|skin| Texture { skin, size }));
        } else if let Some(texture) = now {
            let mut size = texture.size;
            let field = YuragiNumberField::new(texts.editor_texture_size, ui.available_width());
            field.least(Texture::SMALLEST).most(Texture::LARGEST).show(ui, &mut size);
            if (size - texture.size).abs() > f32::EPSILON {
                state.set_texture(Some(Texture { size, ..texture }));
            }
        }
    }
}
