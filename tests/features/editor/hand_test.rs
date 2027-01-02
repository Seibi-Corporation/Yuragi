//! What is drawn by hand: in the window, in its file, and in what is exported.

use egui::pos2;
use yuragi::core::theme::{YuragiHand, YuragiTypography, YuragiWeight};
use yuragi::features::editor::{Background, DiagramFile, EditorState, ShapeKind};

#[test]
fn only_its_letters_change_and_the_ones_of_code_do_not() {
    let ctx = egui::Context::default();
    let [body, code] = [YuragiTypography::BODY, YuragiTypography::CODE].map(|one| one.font());
    assert_eq!(YuragiHand::font(&ctx, body.clone()), body);
    YuragiHand::scope(true, &ctx, || {
        let found = YuragiHand::font(&ctx, body.clone());
        assert_eq!(YuragiWeight::of(&found.family), YuragiWeight::Hand);
        assert_eq!(YuragiHand::font(&ctx, code.clone()), code);
        // A page inside of another one has its own style.
        YuragiHand::scope(false, &ctx, || assert!(!YuragiHand::is_on(&ctx)));
        assert!(YuragiHand::is_on(&ctx));
    });
    assert!(!YuragiHand::is_on(&ctx));
}

#[test]
fn it_goes_in_the_file_only_when_it_is_on() {
    let mut state = EditorState::default();
    state.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    let write = |state: &EditorState| {
        serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap()
    };
    assert!(!write(&state).contains("is_hand"));
    state.set_background(Background { is_hand: true, ..Background::default() });
    let text = write(&state);
    let read = serde_json::from_str::<DiagramFile>(&text).unwrap().into_draft().unwrap();
    assert!(read.diagram.background.is_hand);
    assert_eq!(&read.diagram, state.diagram());
    state.undo();
    assert!(!state.diagram().background.is_hand);
}
