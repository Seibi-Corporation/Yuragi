use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::{YuragiCanvas, YuragiIcon, YuragiIcons};

/// An action with a button, a name and keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorCommand {
    Undo,
    Redo,
    Connect,
    Duplicate,
    Front,
    SendBack,
    Delete,
    ZoomOut,
    ZoomIn,
    Fit,
}

impl EditorCommand {
    pub const ORDER: [Self; 2] = [Self::Front, Self::SendBack];
    pub const EDIT: [Self; 7] = [
        Self::Undo,
        Self::Redo,
        Self::Connect,
        Self::Duplicate,
        Self::Front,
        Self::SendBack,
        Self::Delete,
    ];

    #[must_use]
    pub const fn icon(self) -> YuragiIcon {
        match self {
            Self::Undo => YuragiIcons::UNDO,
            Self::Redo => YuragiIcons::REDO,
            Self::Connect => YuragiIcons::CONNECT,
            Self::Duplicate => YuragiIcons::DUPLICATE,
            Self::Front => YuragiIcons::FRONT,
            Self::SendBack => YuragiIcons::TO_BACK,
            Self::Delete => YuragiIcons::DELETE,
            Self::ZoomOut => YuragiIcons::MINUS,
            Self::ZoomIn => YuragiIcons::PLUS,
            Self::Fit => YuragiIcons::FIT,
        }
    }

    #[must_use]
    pub const fn label(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Undo => texts.editor_undo,
            Self::Redo => texts.editor_redo,
            Self::Connect => texts.editor_connect,
            Self::Duplicate => texts.editor_duplicate,
            Self::Front => texts.editor_front,
            Self::SendBack => texts.editor_send_back,
            Self::Delete => texts.editor_delete,
            Self::ZoomOut => texts.editor_zoom_out,
            Self::ZoomIn => texts.editor_zoom_in,
            Self::Fit => texts.editor_fit,
        }
    }

    /// What has its keys.
    #[must_use]
    pub const fn action(self) -> YuragiAction {
        match self {
            Self::Undo => YuragiAction::Undo,
            Self::Redo => YuragiAction::Redo,
            Self::Connect => YuragiAction::Connect,
            Self::Duplicate => YuragiAction::Duplicate,
            Self::Front => YuragiAction::Front,
            Self::SendBack => YuragiAction::SendBack,
            Self::Delete => YuragiAction::Delete,
            Self::ZoomOut => YuragiAction::ZoomOut,
            Self::ZoomIn => YuragiAction::ZoomIn,
            Self::Fit => YuragiAction::Fit,
        }
    }

    #[must_use]
    pub fn is_enabled(self, state: &EditorState) -> bool {
        match self {
            Self::Undo => state.history().can_undo(),
            Self::Redo => state.history().can_redo(),
            Self::Connect => state.can_connect(),
            Self::Duplicate | Self::Front | Self::SendBack => {
                state.selected_shapes().next().is_some()
            }
            Self::Delete => !state.selection().is_empty(),
            Self::ZoomOut => state.camera.zoom() > YuragiCanvas::ZOOM_MIN,
            Self::ZoomIn => state.camera.zoom() < YuragiCanvas::ZOOM_MAX,
            Self::Fit => !state.diagram().shapes().is_empty(),
        }
    }

    pub fn run(self, state: &mut EditorState) {
        if !self.is_enabled(state) {
            return;
        }
        let middle = state.camera.view().center();
        match self {
            Self::Undo => state.undo(),
            Self::Redo => state.redo(),
            Self::Connect => state.connect_selection(),
            Self::Duplicate => state.duplicate_selection(),
            Self::Front => state.bring_to_front(),
            Self::SendBack => state.send_to_back(),
            Self::Delete => state.delete_selection(),
            Self::ZoomOut => {
                let step = YuragiCanvas::ZOOM_STEP.recip();
                state.camera.glide(|camera| camera.zoom_by(step, middle));
            }
            Self::ZoomIn => {
                state.camera.glide(|camera| camera.zoom_by(YuragiCanvas::ZOOM_STEP, middle));
            }
            Self::Fit => state.fit_all(),
        }
    }
}
