use egui::{Align, Align2, Layout, Rect, Ui, UiBuilder, Vec2, pos2};

use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBrand, YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiLivingDrops, YuragiLogo, YuragiPage, YuragiText,
};

/// What the person asked for. The app decides where it leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WelcomeAction {
    Start,
    Open,
    OpenLibrary,
    Learn,
    OpenGallery,
}

pub struct WelcomeScreen;

impl WelcomeScreen {
    /// `settings` draws the buttons of the settings, and `below` what there is
    /// to open: they are other features.
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        has_gallery: bool,
        settings: impl FnOnce(&mut Ui),
        below: impl FnOnce(&mut Ui),
    ) -> Option<WelcomeAction> {
        YuragiPage::show(ui, "welcome", |ui| {
            let mut action = None;
            YuragiLivingDrops::paint(ui, drops_area(ui));
            let mut corner = ui.max_rect();
            corner.min.y = ui.cursor().top();
            corner.max.y = corner.min.y + YuragiSizes::CONTROL;
            let from_right = Layout::right_to_left(Align::Center);
            settings(&mut ui.new_child(UiBuilder::new().max_rect(corner).layout(from_right)));
            ui.add_space(YuragiSpacing::GAP_32);
            YuragiLogo::horizontal(YuragiSizes::LOGO).show(ui);
            ui.add_space(YuragiSpacing::GAP_48);
            ui.scope(|ui| {
                ui.set_max_width(ui.available_width().min(YuragiSizes::TEXT_MAX));
                YuragiText::new(texts.welcome_title, YuragiTypography::TITLE_1).show(ui);
                let muted = YuragiColors::of(ui.ctx()).muted;
                YuragiText::body(texts.welcome_message).color(muted).show(ui);
            });
            ui.add_space(YuragiSpacing::GAP_32);
            let buttons = |ui: &mut Ui| {
                // Never as far as the drops.
                ui.set_max_width(ui.available_width().min(YuragiSizes::TEXT_MAX));
                ui.horizontal_wrapped(|ui| {
                    let start =
                        YuragiButton::new(texts.welcome_start, YuragiButtonVariant::Primary);
                    if start.icon(YuragiIcons::ARROW).show(ui).clicked() {
                        action = Some(WelcomeAction::Start);
                    }
                    let open =
                        YuragiButton::new(texts.welcome_open, YuragiButtonVariant::Secondary);
                    if open.icon(YuragiIcons::OPEN).show(ui).clicked() {
                        action = Some(WelcomeAction::Open);
                    }
                    let library =
                        YuragiButton::new(texts.library_title, YuragiButtonVariant::Secondary);
                    if library.icon(YuragiIcons::LIBRARY).show(ui).clicked() {
                        action = Some(WelcomeAction::OpenLibrary);
                    }
                    let learn =
                        YuragiButton::new(texts.learn_title, YuragiButtonVariant::Secondary);
                    if learn.icon(YuragiIcons::LEARN).show(ui).clicked() {
                        action = Some(WelcomeAction::Learn);
                    }
                    if has_gallery {
                        let label = texts.welcome_open_gallery;
                        let open = YuragiButton::new(label, YuragiButtonVariant::Text);
                        if open.icon(YuragiIcons::GALLERY).show(ui).clicked() {
                            action = Some(WelcomeAction::OpenGallery);
                        }
                    }
                });
            };
            ui.scope(buttons);
            ui.add_space(YuragiSpacing::GAP_48);
            below(ui);
            ui.add_space(YuragiSpacing::GAP_32);
            let name = [YuragiBrand::NAME, YuragiBrand::VERSION].join(" ");
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::new(&name, YuragiTypography::CAPTION).color(muted).show(ui);
            action
        })
    }
}

/// Where the drops float: beside the words, or beside the logo when there is
/// little room. They never go under a text.
fn drops_area(ui: &Ui) -> Rect {
    let content = ui.available_rect_before_wrap();
    let view = ui.clip_rect();
    let left = content.left() + YuragiSizes::TEXT_MAX + YuragiSpacing::GAP_24;
    if view.right() - left >= YuragiSizes::DROPS_MIN {
        // Under the button of the corner.
        let top = content.top() + YuragiSizes::CONTROL + YuragiSpacing::GAP_24;
        // What there is to open goes below.
        let bottom = view.height().min(YuragiSizes::HERO);
        let bottom = content.top() - YuragiSpacing::GAP_32 + bottom;
        return Rect::from_min_max(pos2(left, top), pos2(view.right(), bottom));
    }
    let corner = content.right_top() + Vec2::DOWN * YuragiSpacing::GAP_48;
    Align2::RIGHT_TOP.anchor_size(corner, YuragiSizes::DROPS_SMALL.into())
}
