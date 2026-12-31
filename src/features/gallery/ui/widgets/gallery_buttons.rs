use egui::Ui;

use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiIcons, YuragiSpacing};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiText};

/// Every button, and the name of the last one that was pressed.
#[derive(Default)]
pub struct GalleryButtons {
    last_pressed: Option<String>,
}

impl GalleryButtons {
    pub fn show(&mut self, ui: &mut Ui, texts: &YuragiTexts) {
        let samples = [
            (texts.gallery_save, YuragiButtonVariant::Primary, Some(YuragiIcons::SAVE)),
            (texts.gallery_animate, YuragiButtonVariant::Accent, Some(YuragiIcons::PLAY)),
            (texts.gallery_cancel, YuragiButtonVariant::Secondary, None),
            (texts.gallery_learn, YuragiButtonVariant::Text, None),
            (texts.gallery_delete, YuragiButtonVariant::Destructive, Some(YuragiIcons::DELETE)),
        ];
        ui.horizontal_wrapped(|ui| {
            for (label, variant, icon) in samples {
                let mut button = YuragiButton::new(label, variant);
                if let Some(icon) = icon {
                    button = button.icon(icon);
                }
                if button.show(ui).clicked() {
                    self.last_pressed = Some(label.to_owned());
                }
            }
            YuragiButton::new(texts.gallery_unavailable, YuragiButtonVariant::Primary)
                .enabled(false)
                .show(ui);
        });
        if let Some(name) = &self.last_pressed {
            ui.add_space(YuragiSpacing::GAP_4);
            YuragiText::body(&texts.gallery_last_pressed(name)).show(ui);
        }
    }
}
