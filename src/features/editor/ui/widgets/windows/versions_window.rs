use std::time::SystemTime;

use egui::{Context, ScrollArea, Ui, vec2};

use super::super::super::state::{Ago, DocumentState, EditorState, Versions};
use super::super::drawing::canvas_overlay::picture_with_words;
use super::two_sides::two_sides;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTheme, YuragiTypography,
};
use crate::core::widgets::YuragiScroll;
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiMenuRow, YuragiModal, YuragiText, YuragiView,
};

/// How the file was each time it was saved: when at one side, and how it looked
/// at the other.
pub struct VersionsWindow;

/// What is looked at, and what the person chose now.
struct Looking {
    versions: Versions,
    wanted: Option<SystemTime>,
}

impl VersionsWindow {
    pub fn show(
        ctx: &Context,
        texts: &YuragiTexts,
        document: &mut DocumentState,
        state: &mut EditorState,
    ) {
        let Some(versions) = document.versions().cloned() else { return };
        let can_go = versions.seen().is_some();
        let mut looking = Looking { versions, wanted: None };
        let content = |ui: &mut Ui| {
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::new(texts.versions_title, YuragiTypography::TITLE_2).show(ui);
            YuragiText::body(texts.versions_hint).color(muted).show(ui);
            ui.add_space(YuragiSpacing::GAP_8);
            if looking.versions.all.is_empty() {
                YuragiText::body(texts.versions_none).show(ui);
            } else {
                two_sides(ui, texts, &mut looking, [list, seeing]);
            }
        };
        let (answer, left) = YuragiModal::show(ctx, YuragiSizes::FROM_TEXT, content, |ui| {
            let back = YuragiButton::new(texts.versions_back, YuragiButtonVariant::Primary);
            let goes = back.enabled(can_go).show(ui).clicked();
            let close = YuragiButton::new(texts.common_close, YuragiButtonVariant::Text);
            (goes, close.show(ui).clicked())
        });
        if let Some(wanted) = looking.wanted {
            document.choose_version(wanted);
        }
        match answer {
            (true, _) => document.bring_version(state),
            (_, true) => document.close_versions(),
            _ if left => document.close_versions(),
            _ => {}
        }
    }
}

fn said(when: SystemTime, texts: &YuragiTexts) -> String {
    match Ago::of(when, SystemTime::now()) {
        Ago::Now => texts.versions_now.to_owned(),
        Ago::Minutes(count) => texts.versions_minutes(&count.to_string()),
        Ago::Hours(count) => texts.versions_hours(&count.to_string()),
        Ago::Days(count) => texts.versions_days(&count.to_string()),
    }
}

fn list(ui: &mut Ui, texts: &YuragiTexts, looking: &mut Looking, height: f32) {
    YuragiScroll::show(
        ScrollArea::vertical().max_height(height).min_scrolled_height(height),
        ui,
        |ui| {
            // Room for the focus ring, which the edge would cut.
            egui::Frame::new().inner_margin(YuragiSpacing::GAP_4).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
                for (index, when) in looking.versions.all.iter().enumerate() {
                    let is_chosen = looking.versions.chosen() == Some(*when);
                    let words = said(*when, texts);
                    let row =
                        YuragiMenuRow::new(&words).icon(YuragiIcons::UNDO).selected(is_chosen);
                    if ui.push_id(index, |ui| row.show(ui)).inner.clicked() && !is_chosen {
                        looking.wanted = Some(*when);
                    }
                }
            });
        },
    );
}

fn seeing(ui: &mut Ui, texts: &YuragiTexts, looking: &mut Looking, height: f32) {
    let when = looking.versions.chosen().map(|when| said(when, texts)).unwrap_or_default();
    let about = texts.versions_seen(&when);
    let size = vec2(ui.available_width(), height);
    let seen = looking.versions.seen();
    YuragiView::new("versions", &about).show(ui, size, |ui| {
        let Some((seen, bounds)) = seen.and_then(|seen| Some((seen, seen.bounds()?))) else {
            return;
        };
        let fits = (ui.available_size() / bounds.size().max(vec2(1.0, 1.0))).min_elem().min(1.0);
        let place = YuragiView::middle(ui, bounds.size() * fits);
        picture_with_words(ui.painter(), seen, place, YuragiTheme::current(ui.ctx()));
    });
    let count = seen.map_or(0, |seen| seen.shapes().len()).to_string();
    let muted = YuragiColors::of(ui.ctx()).muted;
    let count = texts.versions_count(&count);
    YuragiText::new(&count, YuragiTypography::CAPTION).color(muted).show(ui);
}
