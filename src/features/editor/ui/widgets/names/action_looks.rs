use super::super::super::state::EditorState;
use super::super::panels::editor_command::EditorCommand;
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::{YuragiIcon, YuragiIcons};

/// The icon of an action, in the finder and in the menu of the right button.
pub const fn action_icon(action: YuragiAction) -> YuragiIcon {
    match action {
        YuragiAction::Find | YuragiAction::Seek => YuragiIcons::SEARCH,
        YuragiAction::Menu => YuragiIcons::EXPAND,
        YuragiAction::New => YuragiIcons::NEW,
        YuragiAction::Open => YuragiIcons::OPEN,
        YuragiAction::Save | YuragiAction::SaveAs => YuragiIcons::SAVE,
        YuragiAction::Test => YuragiIcons::PLAY,
        YuragiAction::FullScreen => YuragiIcons::FULL_SCREEN,
        YuragiAction::Animations => YuragiIcons::ANIMATION,
        YuragiAction::Film => YuragiIcons::FILM,
        YuragiAction::Studio => YuragiIcons::STUDIO,
        YuragiAction::Present => YuragiIcons::PRESENT,
        YuragiAction::Video => YuragiIcons::VIDEO,
        YuragiAction::Export => YuragiIcons::EXPORT,
        YuragiAction::Record => YuragiIcons::RECORD,
        YuragiAction::FromText => YuragiIcons::FROM_TEXT,
        YuragiAction::Versions => YuragiIcons::UNDO,
        YuragiAction::Formula => YuragiIcons::FORMULA,
        YuragiAction::MindMap => YuragiIcons::MAP,
        YuragiAction::Arrange => YuragiIcons::GAPS_DOWN,
        YuragiAction::Blocks => YuragiIcons::BLOCKS,
        YuragiAction::Library => YuragiIcons::LIBRARY,
        YuragiAction::Learn => YuragiIcons::LEARN,
        YuragiAction::Shortcuts => YuragiIcons::KEYBOARD,
        YuragiAction::Undo => YuragiIcons::UNDO,
        YuragiAction::Redo => YuragiIcons::REDO,
        YuragiAction::Write => YuragiIcons::PEN,
        YuragiAction::Points => YuragiIcons::CURVE,
        YuragiAction::SelectAll => YuragiIcons::CHECK,
        YuragiAction::Duplicate => YuragiIcons::DUPLICATE,
        YuragiAction::Delete => YuragiIcons::DELETE,
        YuragiAction::Connect => YuragiIcons::CONNECT,
        YuragiAction::Group => YuragiIcons::JOIN,
        YuragiAction::Ungroup => YuragiIcons::CUT,
        YuragiAction::Front => YuragiIcons::FRONT,
        YuragiAction::SendBack => YuragiIcons::TO_BACK,
        YuragiAction::ZoomIn => YuragiIcons::PLUS,
        YuragiAction::ZoomOut => YuragiIcons::MINUS,
        YuragiAction::ZoomReset | YuragiAction::Fit => YuragiIcons::FIT,
        YuragiAction::NextPage | YuragiAction::PageBefore => YuragiIcons::PAGES,
        YuragiAction::Layers => YuragiIcons::EYE,
        YuragiAction::Map => YuragiIcons::MINI_MAP,
        YuragiAction::Review => YuragiIcons::SUCCESS,
        YuragiAction::Table => YuragiIcons::TABLE,
        YuragiAction::AsText => YuragiIcons::FROM_TEXT,
        YuragiAction::Lock => YuragiIcons::LOCK,
        YuragiAction::CopyLook | YuragiAction::PasteLook => YuragiIcons::BACKGROUND,
    }
}

/// Whether it would do something now. A row that does nothing says so before.
pub fn can_do(action: YuragiAction, state: &EditorState) -> bool {
    let commands = EditorCommand::EDIT.into_iter();
    let commands =
        commands.chain([EditorCommand::ZoomIn, EditorCommand::ZoomOut, EditorCommand::Fit]);
    let mut commands = commands.filter(|command| command.action() == action);
    if let Some(command) = commands.next() {
        return command.is_enabled(state);
    }
    match action {
        // They are of the whole document, and a widget is only a piece.
        YuragiAction::New
        | YuragiAction::Open
        | YuragiAction::Save
        | YuragiAction::SaveAs
        | YuragiAction::Present
        | YuragiAction::Record
        | YuragiAction::Library
        | YuragiAction::Learn => !state.is_piece,
        YuragiAction::Group => state.can_group(),
        YuragiAction::Ungroup => state.can_ungroup(),
        YuragiAction::Write => state.single_shape().is_some(),
        YuragiAction::Lock => state.selected_shapes().next().is_some(),
        YuragiAction::CopyLook => !state.selection().is_empty(),
        YuragiAction::PasteLook => state.can_paste_look(),
        YuragiAction::Arrange => state.can_arrange(),
        YuragiAction::SelectAll | YuragiAction::Seek | YuragiAction::Export => {
            !state.diagram().shapes().is_empty()
        }
        YuragiAction::NextPage | YuragiAction::PageBefore => state.diagram().pages().len() > 1,
        _ => true,
    }
}
