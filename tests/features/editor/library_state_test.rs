use yuragi::core::errors::Failure;
use yuragi::core::motion::YuragiCurve;
use yuragi::features::editor::{Diagram, EditorState, LibraryNotice, LibraryState};

use crate::helpers::fake_widgets::FakeWidgets;
use crate::helpers::sample_diagram::draw_sample;

fn sample() -> Diagram {
    let mut state = EditorState::default();
    draw_sample(&mut state);
    state.diagram().clone()
}

fn names(library: &LibraryState) -> Vec<&str> {
    library.widgets().iter().map(|widget| widget.name.as_str()).collect()
}

#[test]
fn the_last_one_goes_first_and_all_are_stored() {
    let repository = FakeWidgets::default();
    let mut library = LibraryState::load(Box::new(repository.clone()));
    library.add(" Lamp ", sample());
    library.add("Switch", sample());
    assert_eq!(names(&library), ["Switch", "Lamp"]);
    assert_eq!(library.notice(), Some(&LibraryNotice::Saved("Switch".into())));
    assert_eq!(names(&LibraryState::load(Box::new(repository))), ["Switch", "Lamp"]);
}

#[test]
fn a_widget_needs_a_name_and_something_drawn() {
    let mut library = LibraryState::load(Box::new(FakeWidgets::default()));
    library.add("  ", sample());
    library.add("Nothing", Diagram::default());
    assert!(library.widgets().is_empty() && library.notice().is_none());
}

#[test]
fn one_that_was_removed_comes_back_to_its_place() {
    let repository = FakeWidgets::default();
    let mut library = LibraryState::load(Box::new(repository.clone()));
    for name in ["C", "B", "A"] {
        library.add(name, sample());
    }
    library.remove(1);
    assert_eq!(repository.stored.borrow().widgets.len(), 2);
    library.bring_back();
    assert_eq!(names(&library), ["A", "B", "C"]);
    assert_eq!(repository.stored.borrow().widgets.len(), 3);
}

#[test]
fn a_file_that_cannot_be_read_is_never_erased() {
    let repository = FakeWidgets { unreadable: true, ..FakeWidgets::default() };
    let mut library = LibraryState::load(Box::new(repository.clone()));
    library.add("Lamp", sample());
    assert_eq!(library.notice(), Some(&LibraryNotice::Failed(Failure::Unreadable)));
    assert!(repository.stored.borrow().widgets.is_empty());
}

#[test]
fn the_name_starts_again_with_each_selection() {
    let mut library = LibraryState::load(Box::new(FakeWidgets::default()));
    let ids: Vec<_> = sample().shapes().iter().map(|shape| shape.id).collect();
    library.draft_name(&ids[..1], "Switch").push_str(" 2");
    assert_eq!(library.draft_name(&ids[..1], "Switch"), "Switch 2");
    assert_eq!(library.draft_name(&ids[1..], "Lamp"), "Lamp");
}

#[test]
fn a_curve_is_kept_by_its_name() {
    let repository = FakeWidgets::default();
    let mut library = LibraryState::load(Box::new(repository.clone()));
    library.add_curve(" Mine ", YuragiCurve::EASE_IN);
    library.add_curve("Mine", YuragiCurve::OVERSHOOT);
    library.add_curve("  ", YuragiCurve::LINEAR);
    let curves = LibraryState::load(Box::new(repository)).curves().to_vec();
    assert_eq!(curves.len(), 1, "the same name is the same curve");
    assert_eq!((curves[0].name.as_str(), curves[0].curve), ("Mine", YuragiCurve::OVERSHOOT));
}
