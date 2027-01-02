use egui::{Response, Ui};

use super::super::painters::demo_painter::DemoPainter;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiIcon, YuragiSpacing};
use crate::core::widgets::YuragiIconButton;

/// The button of a tool. Its help has its name, its keys, what it does in a
/// line, and a small film of it.
#[must_use]
pub struct ToolButton<'a> {
    pub icon: YuragiIcon,
    pub label: &'a str,
    pub action: YuragiAction,
    pub is_enabled: bool,
    pub selected: Option<bool>,
}

impl<'a> ToolButton<'a> {
    pub const fn new(icon: YuragiIcon, label: &'a str, action: YuragiAction) -> Self {
        Self { icon, label, action, is_enabled: true, selected: None }
    }

    pub const fn enabled(self, is_enabled: bool) -> Self {
        Self { is_enabled, ..self }
    }

    pub const fn selected(self, is_on: bool) -> Self {
        Self { selected: Some(is_on), ..self }
    }

    pub fn show(self, ui: &mut Ui, texts: &YuragiTexts) -> Response {
        let name = tip(ui, texts, self.label, self.action);
        let about = about(self.action, texts);
        let film = |ui: &mut Ui| {
            ui.add_space(YuragiSpacing::GAP_4);
            DemoPainter::show(ui, self.action);
        };
        let mut button = YuragiIconButton::new(self.icon, self.label).tip(&name);
        if let Some(about) = about {
            button = button.about(about, &film);
        }
        if let Some(is_on) = self.selected {
            button = button.selected(is_on);
        }
        button.enabled(self.is_enabled).show(ui)
    }
}

/// The name of an action and its keys.
pub fn tip(ui: &Ui, texts: &YuragiTexts, label: &str, action: YuragiAction) -> String {
    texts.editor_tip(label, &YuragiKeys::words(ui.ctx(), &YuragiKeys::now(ui.ctx(), action)))
}

/// What a tool does, in a line.
#[must_use]
pub const fn about(action: YuragiAction, texts: &YuragiTexts) -> Option<&'static str> {
    Some(match action {
        YuragiAction::Find => texts.finder_about,
        YuragiAction::Menu => texts.finder_menu_about,
        YuragiAction::New => texts.learn_about_new,
        YuragiAction::Open => texts.learn_about_open,
        YuragiAction::Save => texts.learn_about_save,
        YuragiAction::Undo => texts.learn_about_undo,
        YuragiAction::Redo => texts.learn_about_redo,
        YuragiAction::Connect => texts.learn_about_connect,
        YuragiAction::Duplicate => texts.learn_about_duplicate,
        YuragiAction::Delete => texts.learn_about_delete,
        YuragiAction::Front => texts.learn_about_front,
        YuragiAction::SendBack => texts.learn_about_send_back,
        YuragiAction::Group => texts.learn_about_group,
        YuragiAction::Ungroup => texts.learn_about_ungroup,
        YuragiAction::Arrange => texts.learn_about_arrange,
        YuragiAction::FromText => texts.learn_about_from_text,
        YuragiAction::Versions => texts.versions_about,
        YuragiAction::Formula => texts.math_about,
        YuragiAction::MindMap => texts.ideas_about,
        YuragiAction::Map => texts.editor_map_about,
        YuragiAction::Review => texts.review_about,
        YuragiAction::Table => texts.live_about,
        YuragiAction::AsText => texts.reading_as_text_about,
        YuragiAction::ZoomIn => texts.learn_about_zoom_in,
        YuragiAction::ZoomOut => texts.learn_about_zoom_out,
        YuragiAction::Fit => texts.learn_about_fit,
        YuragiAction::Test => texts.learn_about_test,
        YuragiAction::FullScreen => texts.learn_about_full_screen,
        YuragiAction::Film => texts.learn_about_film,
        YuragiAction::Studio => texts.learn_about_studio,
        YuragiAction::Animations => texts.learn_about_animations,
        YuragiAction::Present => texts.learn_about_present,
        YuragiAction::Record => texts.record_about,
        YuragiAction::Export => texts.export_about,
        YuragiAction::Video => texts.learn_about_video,
        YuragiAction::Blocks => texts.learn_about_blocks,
        YuragiAction::Library => texts.learn_about_library,
        _ => return None,
    })
}
