//! The widgets that come ready to use.

use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Cue, EditorState, Example, FileWidgetRepository, LibraryState, Player,
};

fn play(player: &mut Player, clock: &mut f64, seconds: f64) -> Vec<Cue> {
    let mut cues = Vec::new();
    for _ in 0..(seconds * 60.0) as u32 {
        *clock += 1.0 / 60.0;
        player.go_on(*clock);
        cues.extend(player.take_cues());
    }
    cues
}

#[test]
fn the_lever_of_the_examples_goes_to_the_other_side_and_back() {
    let texts = AppLanguage::Spanish.texts();
    let widget = Example::Lever.widget(texts);
    let mut state = EditorState::default();
    state.use_widget(&widget.content);
    let ids: Vec<_> = state.diagram().shapes().iter().map(|shape| shape.id).collect();
    let mut player = Player::start(state.diagram());
    let stick = ids[0];
    let look = |player: &Player| player.diagram().shape(stick).unwrap().drawing.clone().unwrap();
    let first = look(&player);
    let mut clock = 0.0;
    player.go_on(clock);
    // From the base too: all of it is one.
    for (press, is_first) in [(ids[3], false), (ids[0], true), (ids[1], false)] {
        player.press(press);
        let cues = play(&mut player, &mut clock, 0.6);
        assert!(!cues.is_empty());
        assert_eq!(look(&player) == first, is_first);
    }
    for id in &ids {
        assert!(player.is_movable(*id));
    }
}

#[test]
fn the_examples_come_once() {
    let texts = AppLanguage::Spanish.texts();
    let mut library = LibraryState::load(Box::new(FileWidgetRepository::new(None)));
    for _ in 0..2 {
        library.bring_examples(texts);
        assert_eq!(library.widgets().len(), Example::ALL.len());
    }
}
