use egui::{Context, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2};

use super::super::super::state::LibraryAction;
use super::super::super::state::{LibraryPage, LibraryState};
use super::super::drawing::play_canvas::PlayCanvas;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiModal, YuragiText,
    YuragiTextField,
};

/// A widget on the table: it works, and its name and group can change.
pub struct LibraryDetail;

/// What the person did.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Use,
    Edit,
    Replay,
    Export,
    Remove,
    Close,
}

impl LibraryDetail {
    /// The widget to use in the diagram, or to draw again.
    pub fn show(
        ctx: &Context,
        texts: &YuragiTexts,
        page: &mut LibraryPage,
        library: &mut LibraryState,
    ) -> Option<LibraryAction> {
        let index = page.opened()?.index;
        let is_alive = library.widgets().get(index).is_some_and(|widget| widget.is_alive());
        let groups = library.groups();
        let width = YuragiSizes::LIBRARY_DETAIL;
        let table = |ui: &mut Ui| content(ui, texts, page, &groups, is_alive);
        let (answer, left) =
            YuragiModal::show(ctx, width, table, |ui| answers(ui, texts, is_alive));
        match answer.or_else(|| left.then_some(Answer::Close))? {
            Answer::Use => return page.close(library).map(LibraryAction::Use),
            Answer::Edit => return page.close(library).map(LibraryAction::Edit),
            Answer::Replay => {
                if let Some(open) = page.opened_mut() {
                    open.preview.start_test();
                }
            }
            Answer::Export => return page.close(library).map(LibraryAction::Export),
            Answer::Remove => {
                if let Some(index) = page.close(library) {
                    library.remove(index);
                }
            }
            Answer::Close => {
                page.close(library);
            }
        }
        None
    }
}

fn content(
    ui: &mut Ui,
    texts: &YuragiTexts,
    page: &mut LibraryPage,
    groups: &[String],
    is_alive: bool,
) {
    let Some(open) = page.opened_mut() else { return };
    let colors = YuragiColors::of(ui.ctx());
    let size = vec2(ui.available_width(), YuragiSizes::LIBRARY_PREVIEW);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let inside: Rect = area.shrink(YuragiBorders::THIN);
    let clip = inside.intersect(ui.clip_rect());
    let mut table = ui.new_child(UiBuilder::new().max_rect(inside));
    table.set_clip_rect(clip);
    PlayCanvas::show(&mut table, texts, &mut open.preview);
    let border = Stroke::new(YuragiBorders::THIN, colors.border);
    ui.painter().rect_stroke(area, YuragiRadius::CONTROL, border, StrokeKind::Inside);
    if is_alive {
        let hint = YuragiText::new(texts.library_try, YuragiTypography::CAPTION);
        hint.color(colors.muted).show(ui);
    }
    ui.add_space(YuragiSpacing::GAP_8);
    YuragiTextField::new(texts.library_name).show(ui, &mut open.name);
    YuragiTextField::new(texts.library_group).show(ui, &mut open.group);
    if !groups.is_empty() {
        let choices =
            groups.iter().map(|group| YuragiChoice { value: group.as_str(), label: group });
        let choices: Vec<_> = choices.collect();
        let chosen = open.group.clone();
        let list = YuragiChoiceGroup::new(texts.library_group_hint, &choices).without_title();
        if let Some(group) = list.show(ui, chosen.as_str()) {
            group.clone_into(&mut open.group);
        }
    }
}

fn answers(ui: &mut Ui, texts: &YuragiTexts, is_alive: bool) -> Option<Answer> {
    let mut answer = None;
    for (label, variant, value) in [
        (texts.library_use, YuragiButtonVariant::Primary, Answer::Use),
        (texts.library_edit, YuragiButtonVariant::Secondary, Answer::Edit),
        (texts.library_replay, YuragiButtonVariant::Text, Answer::Replay),
        (texts.export_title, YuragiButtonVariant::Text, Answer::Export),
        (texts.library_remove, YuragiButtonVariant::Text, Answer::Remove),
        (texts.common_close, YuragiButtonVariant::Text, Answer::Close),
    ] {
        // Nothing to see again in something that is still.
        if value == Answer::Replay && !is_alive {
            continue;
        }
        if YuragiButton::new(label, variant).show(ui).clicked() {
            answer = Some(value);
        }
    }
    answer
}
