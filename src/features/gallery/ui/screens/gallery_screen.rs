use egui::{Align, Layout, Ui};

use super::super::widgets::{GalleryButtons, GallerySamples};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiPage, YuragiSection, YuragiText,
};

/// What the person asked for. The app decides where it leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GalleryAction {
    Leave,
}

#[derive(Default)]
pub struct GalleryScreen {
    buttons: GalleryButtons,
}

impl GalleryScreen {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        texts: &YuragiTexts,
        settings: impl FnOnce(&mut Ui),
    ) -> Option<GalleryAction> {
        YuragiPage::show(ui, "gallery", |ui| {
            let back = ui.horizontal(|ui| {
                let back = YuragiButton::new(texts.common_back, YuragiButtonVariant::Text);
                let back = back.icon(YuragiIcons::BACK).show(ui);
                ui.with_layout(Layout::right_to_left(Align::Center), settings);
                back
            });
            ui.add_space(YuragiSpacing::GAP_8);
            YuragiText::new(texts.gallery_title, YuragiTypography::TITLE_1).show(ui);
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::body(texts.gallery_intro).color(muted).show(ui);
            ui.add_space(YuragiSpacing::GAP_24);

            YuragiSection::show(ui, texts.gallery_buttons, |ui| self.buttons.show(ui, texts));
            YuragiSection::show(ui, texts.gallery_notices, |ui| GallerySamples::notices(ui, texts));
            YuragiSection::show(ui, texts.gallery_icons, GallerySamples::icons);
            YuragiSection::show(ui, texts.gallery_typography, GallerySamples::typography);
            YuragiSection::show(ui, texts.gallery_brand, GallerySamples::brand);
            back.inner.clicked().then_some(GalleryAction::Leave)
        })
    }
}
