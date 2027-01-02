use yuragi::core::errors::Failure;
use yuragi::core::theme::{YuragiBackdrop, YuragiDress};
use yuragi::features::editor::{Background, Diagram, DiagramFile, EditorState, Pattern, WorkDraft};

use crate::helpers::sample_diagram::draw_sample;

fn read(text: &str) -> Result<Diagram, Failure> {
    let file: DiagramFile = serde_json::from_str(text).map_err(|_| Failure::Unreadable)?;
    file.into_draft().map(|draft| draft.diagram)
}

#[test]
fn everything_that_is_drawn_comes_back() {
    let mut state = EditorState::default();
    draw_sample(&mut state);
    state.set_background(Background {
        color: YuragiBackdrop::Blue,
        pattern: Pattern::Lines,
        dress: YuragiDress::Neon,
        is_hand: true,
    });
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    assert_eq!(&read(&text).unwrap(), state.diagram());
}

#[test]
fn a_draft_remembers_its_file() {
    let draft = WorkDraft { path: Some("a.yuragi".into()), ..WorkDraft::default() };
    assert_eq!(DiagramFile::from_draft(&draft).into_draft(), Ok(draft));
}

/// A file as version 1 wrote it. It must open forever: never edit it.
#[test]
fn a_file_of_the_first_version_opens() {
    let diagram = read(
        r#"{"version":1,"background":{"color":"ink","pattern":"plain"},
        "shapes":[{"id":1,"kind":"rounded","x":8.0,"y":16.0,"width":160.0,"height":80.0,
        "text":"Hola","color":"green"},
        {"id":2,"kind":"text","x":300.0,"y":16.0,"width":160.0,"height":40.0}],
        "connectors":[{"id":3,"from":1,"to":2}]}"#,
    )
    .unwrap();
    assert_eq!(diagram.shapes()[0].text, "Hola");
    assert_eq!(diagram.connectors().len(), 1);
    assert_eq!(diagram.background.pattern, Pattern::Plain);
}

#[test]
fn a_file_that_makes_no_sense_is_refused() {
    let shape = |id: u32, width: &str| {
        format!(r#"{{"id":{id},"kind":"text","x":0,"y":0,"width":{width},"height":9}}"#)
    };
    let file = |shapes: &str, connectors: &str| {
        read(&format!(r#"{{"version":1,"shapes":[{shapes}],"connectors":[{connectors}]}}"#))
    };
    let (one, two) = (shape(1, "9"), shape(2, "9"));
    assert!(file(&format!("{one},{two}"), r#"{"id":3,"from":1,"to":2}"#).is_ok());
    for (what, result) in [
        ("a repeated number", file(&format!("{one},{one}"), "")),
        ("a loose connector", file(&one, r#"{"id":3,"from":1,"to":2}"#)),
        ("a line to itself", file(&one, r#"{"id":3,"from":1,"to":1,"from_pin":1,"to_pin":1}"#)),
        ("a width under zero", file(&shape(1, "-9"), "")),
        ("a width without end", file(&shape(1, "1e99"), "")),
        ("something else", read("[1, 2]")),
    ] {
        assert_eq!(result, Err(Failure::Unreadable), "{what}");
    }
}

#[test]
fn a_file_of_a_later_version_says_so() {
    assert_eq!(read(r#"{"version":9}"#), Err(Failure::TooNew));
}
