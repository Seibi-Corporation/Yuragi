//! The file of the diagram, without a window.

use egui::{Context, RawInput, pos2};
use yuragi::core::errors::Failure;
use yuragi::core::platform::Chosen;
use yuragi::core::widgets::YuragiDialogAnswer;
use yuragi::features::editor::{
    DocumentAction, DocumentState, EditorState, Notice, ShapeKind, WorkDraft,
};

use crate::helpers::fake_files::FakeFiles;

struct Desk {
    ctx: Context,
    files: FakeFiles,
    state: EditorState,
    document: DocumentState,
}

impl Desk {
    fn new(files: FakeFiles) -> Self {
        let document = DocumentState::new(Box::new(files.clone()), Box::new(files.clone()));
        Self { ctx: Context::default(), files, state: EditorState::default(), document }
    }

    fn draw(&mut self) {
        self.state.add_shape(ShapeKind::Ellipse, pos2(80.0, 40.0));
    }

    fn save(&mut self) {
        self.document.save(&self.ctx, &mut self.state);
        self.update();
    }

    fn update(&mut self) {
        self.document.update(&self.ctx, &mut self.state, "Untitled");
    }

    fn request(&mut self, action: DocumentAction) {
        self.document.request(&self.ctx, &mut self.state, action);
        self.update();
    }

    fn answer(&mut self, answer: YuragiDialogAnswer) {
        self.document.answer(&self.ctx, &mut self.state, answer);
        self.update();
    }

    /// Lets the clock run to this second.
    fn at(&mut self, seconds: f64) {
        let input = RawInput { time: Some(seconds), ..RawInput::default() };
        self.ctx.run_ui(input, |_| {}).textures_delta.clear();
        self.update();
    }
}

#[test]
fn the_first_time_it_asks_where_and_then_no_more() {
    let mut desk = Desk::new(FakeFiles::default());
    desk.update();
    desk.draw();
    assert!(!desk.document.is_saved(&desk.state));
    desk.files.will_choose_file("home/Lamp.yuragi");
    desk.save();
    assert!(desk.document.is_saved(&desk.state));
    assert_eq!(desk.document.name().as_deref(), Some("Lamp"));
    desk.draw();
    desk.save();
    assert_eq!(*desk.files.proposed.borrow(), ["Untitled"]);
    assert_eq!(desk.files.files.borrow().values().next(), Some(desk.state.diagram()));
}

#[test]
fn nothing_is_lost_without_asking() {
    for action in [DocumentAction::New, DocumentAction::Open, DocumentAction::Close] {
        let mut desk = Desk::new(FakeFiles::default());
        desk.draw();
        let drawn = desk.state.diagram().clone();
        desk.request(action.clone());
        assert_eq!(desk.document.question(), Some(&action));
        desk.answer(YuragiDialogAnswer::Cancel);
        assert_eq!(desk.state.diagram(), &drawn);
        assert!(!desk.document.is_closing());
    }
}

#[test]
fn saving_from_the_question_goes_on_with_what_was_asked() {
    let mut desk = Desk::new(FakeFiles::default());
    desk.draw();
    desk.request(DocumentAction::Close);
    desk.files.will_choose_file("a.yuragi");
    desk.answer(YuragiDialogAnswer::Accept);
    assert!(desk.document.is_closing());
    assert_eq!(desk.files.files.borrow().len(), 1);
}

#[test]
fn a_person_who_does_not_choose_a_file_stays() {
    let mut desk = Desk::new(FakeFiles::default());
    desk.draw();
    desk.request(DocumentAction::Close);
    desk.files.will_choose(Chosen::Nothing);
    desk.answer(YuragiDialogAnswer::Accept);
    assert!(!desk.document.is_closing() && !desk.document.is_saved(&desk.state));
}

#[test]
fn a_disk_that_fails_does_not_close_the_app() {
    let mut desk = Desk::new(FakeFiles { broken: true, ..FakeFiles::default() });
    desk.draw();
    desk.request(DocumentAction::Close);
    desk.files.will_choose_file("a.yuragi");
    desk.answer(YuragiDialogAnswer::Accept);
    assert!(!desk.document.is_closing());
    assert_eq!(desk.document.notice(), Some(Notice::Failed(Failure::Storage)));
}

#[test]
fn a_file_that_does_not_open_leaves_the_work_alone() {
    let mut desk = Desk::new(FakeFiles::default());
    desk.files.will_choose_file("photo.png");
    desk.request(DocumentAction::Open);
    assert_eq!(desk.document.notice(), Some(Notice::Failed(Failure::Unreadable)));
    assert_eq!(desk.document.name(), None);
}

#[test]
fn unsaved_work_goes_to_a_draft_and_leaves_with_a_save() {
    let mut desk = Desk::new(FakeFiles::default());
    desk.at(10.0);
    assert!(desk.files.draft.borrow().is_none());
    desk.draw();
    desk.at(11.0);
    assert_eq!(&desk.files.draft.borrow().as_ref().unwrap().diagram, desk.state.diagram());
    desk.state.undo();
    desk.at(12.0);
    assert!(desk.files.draft.borrow().is_none(), "back to what was saved");
    desk.draw();
    desk.at(20.0);
    desk.files.will_choose_file("a.yuragi");
    desk.save();
    assert!(desk.files.draft.borrow().is_none());
}

#[test]
fn a_surprise_close_brings_the_work_back() {
    let mut before = Desk::new(FakeFiles::default());
    before.files.will_choose_file("a.yuragi");
    before.save();
    before.draw();
    before.at(10.0);
    let mut after = Desk::new(before.files.clone());
    assert!(after.document.recover(&mut after.state));
    assert_eq!(after.state.diagram(), before.state.diagram());
    assert_eq!(after.document.name().as_deref(), Some("a"));
    assert!(!after.document.is_saved(&after.state));
    assert_eq!(after.document.notice(), Some(Notice::Recovered));
}

#[test]
fn with_no_draft_nothing_comes_back() {
    let mut desk = Desk::new(FakeFiles::default());
    assert!(!desk.document.recover(&mut desk.state));
    *desk.files.draft.borrow_mut() = Some(WorkDraft::default());
    assert!(desk.document.recover(&mut desk.state));
}
