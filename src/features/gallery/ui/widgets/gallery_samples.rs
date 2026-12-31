use egui::{Sense, Ui, vec2};

use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBrand, YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{YuragiIconView, YuragiLogo, YuragiNotice, YuragiText, YuragiTone};

/// The pieces with nothing to press.
pub struct GallerySamples;

impl GallerySamples {
    pub fn notices(ui: &mut Ui, texts: &YuragiTexts) {
        for (message, tone) in [
            (texts.gallery_notice_info, YuragiTone::Info),
            (texts.gallery_notice_success, YuragiTone::Success),
            (texts.gallery_notice_warning, YuragiTone::Warning),
            (texts.gallery_notice_error, YuragiTone::Error),
        ] {
            YuragiNotice::new(message, tone).show(ui);
        }
    }

    pub fn icons(ui: &mut Ui) {
        let color = YuragiColors::of(ui.ctx()).text;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_16;
            for icon in YuragiIcons::ALL {
                let square = vec2(YuragiSizes::ICON_LARGE, YuragiSizes::ICON_LARGE);
                let (place, response) = ui.allocate_exact_size(square, Sense::hover());
                YuragiIconView::paint(ui.painter(), *icon, place, color);
                response.on_hover_text(icon.name);
            }
        });
    }

    pub fn typography(ui: &mut Ui) {
        for style in [
            YuragiTypography::DISPLAY,
            YuragiTypography::TITLE_1,
            YuragiTypography::TITLE_2,
            YuragiTypography::TITLE_3,
            YuragiTypography::BODY,
            YuragiTypography::LABEL,
            YuragiTypography::CAPTION,
        ] {
            YuragiText::new(YuragiBrand::NAME, style).show(ui);
        }
    }

    pub fn brand(ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_32;
            YuragiLogo::horizontal(YuragiSizes::LOGO_SMALL).show(ui);
            YuragiLogo::symbol(YuragiSizes::ICON_LARGE).show(ui);
        });
    }
}
