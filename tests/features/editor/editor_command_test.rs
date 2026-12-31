use std::collections::BTreeSet;

use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{EditorCommand, EditorState};

fn all() -> impl Iterator<Item = EditorCommand> {
    let view = [EditorCommand::ZoomOut, EditorCommand::ZoomIn, EditorCommand::Fit];
    EditorCommand::EDIT.into_iter().chain(view)
}

#[test]
fn every_command_has_its_own_name_icon_and_keys() {
    let texts = AppLanguage::English.texts();
    let names: BTreeSet<_> = all().map(|command| command.label(texts)).collect();
    let icons: BTreeSet<_> = all().map(|command| command.icon().name).collect();
    let keys: BTreeSet<_> =
        all().map(|command| format!("{:?}", command.action().first_keys())).collect();
    assert_eq!([names.len(), icons.len(), keys.len()], [all().count(); 3]);
}

#[test]
fn on_an_empty_canvas_only_the_zoom_works() {
    let mut state = EditorState::default();
    let enabled: Vec<_> = all().filter(|command| command.is_enabled(&state)).collect();
    assert_eq!(enabled, [EditorCommand::ZoomOut, EditorCommand::ZoomIn]);
    for command in EditorCommand::EDIT {
        command.run(&mut state);
    }
    assert!(!state.history().can_undo());
}
