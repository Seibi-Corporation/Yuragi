use std::path::PathBuf;
use std::sync::Arc;

use egui::Context;

use super::super::super::data::models::{Diagram, Lesson};
use super::super::super::data::repositories::{DiagramRepository, FileDiagramRepository};
use super::recents::Recent;
use super::{EditorState, Versions, Wanted};
use crate::core::errors::Failure;
use crate::core::platform::{Chosen, FileChooser, FileKind};
use crate::core::widgets::YuragiDialogAnswer;

/// Something that would lose the changes that are not saved.
#[derive(Debug, Clone, PartialEq)]
pub enum DocumentAction {
    New,
    /// Asks which file.
    Open,
    OpenFile(PathBuf),
    /// One that is made, without a file yet.
    Begin(Arc<Diagram>),
    /// A lesson, on an empty sheet. With how many widgets are kept.
    Learn(Lesson, usize),
    Close,
}

/// A message that stays until the person closes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    Failed(Failure),
    Recovered,
}

/// Why the window of files is open.
#[derive(Debug, Clone, PartialEq)]
enum Waiting {
    Open,
    /// Once saved, it goes on with the action.
    Save(Option<DocumentAction>),
    Other(Wanted),
}

/// The file of the diagram: where it is, and whether it has the last changes.
pub struct DocumentState {
    pub(super) repository: Box<dyn DiagramRepository>,
    /// The last one first.
    pub(super) recents: Vec<Recent>,
    chooser: Box<dyn FileChooser>,
    pub(super) path: Option<PathBuf>,
    /// The diagram as it is in the file.
    pub(super) saved: Diagram,
    /// The one in the draft, and when it was written.
    pub(super) drafted: Option<Diagram>,
    pub(super) drafted_at: f64,
    waiting: Option<Waiting>,
    question: Option<DocumentAction>,
    /// The name of the file of another tool that it comes from.
    pub(super) born: Option<String>,
    /// The name that is proposed for a new file, in the language of the app.
    pub(super) untitled: String,
    pub(super) notice: Option<Notice>,
    pub(super) is_closing: bool,
    pub(super) versions: Option<Versions>,
}

impl DocumentState {
    #[must_use]
    pub fn new(repository: Box<dyn DiagramRepository>, chooser: Box<dyn FileChooser>) -> Self {
        let recents = repository.recents().into_iter().map(Recent::new).collect();
        Self {
            repository,
            recents,
            chooser,
            path: None,
            saved: Diagram::default(),
            drafted: None,
            drafted_at: 0.0,
            waiting: None,
            question: None,
            born: None,
            untitled: String::new(),
            notice: None,
            is_closing: false,
            versions: None,
        }
    }

    /// The name of the file without its ending, if it has one.
    #[must_use]
    pub fn name(&self) -> Option<String> {
        Some(self.path.as_deref()?.file_stem()?.to_string_lossy().into_owned())
    }

    #[must_use]
    pub fn is_saved(&self, state: &EditorState) -> bool {
        state.diagram().is_same_document(&self.saved)
    }

    #[must_use]
    pub const fn notice(&self) -> Option<Notice> {
        self.notice
    }

    pub const fn close_notice(&mut self) {
        self.notice = None;
    }

    /// What waits for the person to say if the changes are saved.
    #[must_use]
    pub const fn question(&self) -> Option<&DocumentAction> {
        self.question.as_ref()
    }

    /// The window can close: nothing is lost.
    #[must_use]
    pub const fn is_closing(&self) -> bool {
        self.is_closing
    }

    /// Does the action, after asking when it would lose changes.
    pub fn request(&mut self, ctx: &Context, state: &mut EditorState, action: DocumentAction) {
        if self.is_saved(state) {
            self.perform(ctx, state, action);
        } else {
            self.question = Some(action);
        }
    }

    pub fn answer(&mut self, ctx: &Context, state: &mut EditorState, answer: YuragiDialogAnswer) {
        let Some(action) = self.question.take() else { return };
        match answer {
            YuragiDialogAnswer::Accept => self.save_and(ctx, state, Some(action)),
            YuragiDialogAnswer::Decline => self.perform(ctx, state, action),
            YuragiDialogAnswer::Cancel => {}
        }
    }

    /// Saves in its file, or asks where the first time.
    pub fn save(&mut self, ctx: &Context, state: &mut EditorState) {
        self.save_and(ctx, state, None);
    }

    pub fn save_as(&mut self, ctx: &Context) {
        let name = self.proposed();
        self.waiting = Some(Waiting::Save(None));
        self.chooser.choose_to_save(ctx, FileKind::Diagram, &name);
    }

    fn save_and(&mut self, ctx: &Context, state: &mut EditorState, next: Option<DocumentAction>) {
        if let Some(path) = self.path.clone() {
            self.write(ctx, state, path, next);
        } else {
            self.waiting = Some(Waiting::Save(next));
            self.chooser.choose_to_save(ctx, FileKind::Diagram, &self.proposed());
        }
    }

    fn write(
        &mut self,
        ctx: &Context,
        state: &mut EditorState,
        path: PathBuf,
        next: Option<DocumentAction>,
    ) {
        match self.repository.save(&path, state.diagram()) {
            Ok(()) => {
                self.settle(state.diagram().clone(), Some(path));
                if let Some(next) = next {
                    self.perform(ctx, state, next);
                }
            }
            Err(failure) => self.notice = Some(Notice::Failed(failure)),
        }
    }

    fn perform(&mut self, ctx: &Context, state: &mut EditorState, action: DocumentAction) {
        match action {
            DocumentAction::New => {
                state.replace(Diagram::default());
                self.settle(Diagram::default(), None);
            }
            DocumentAction::Begin(diagram) => {
                state.replace(Diagram::clone(&diagram));
                self.settle(Arc::unwrap_or_clone(diagram), None);
                state.fit_all();
            }
            DocumentAction::Open => {
                self.waiting = Some(Waiting::Open);
                self.chooser.choose_to_open(ctx, FileKind::Diagram);
            }
            DocumentAction::OpenFile(path) => match self.repository.open(&path) {
                Ok(diagram) => {
                    state.replace(diagram.clone());
                    if FileDiagramRepository::is_own(&path) {
                        self.settle(diagram, Some(path));
                    } else {
                        // The file of the other tool stays as it is.
                        self.settle(diagram, None);
                        state.fit_all();
                        self.born = path.file_stem().map(|name| name.to_string_lossy().into());
                    }
                }
                Err(failure) => self.notice = Some(Notice::Failed(failure)),
            },
            DocumentAction::Learn(lesson, widgets) => {
                state.replace(Diagram::default());
                self.settle(Diagram::default(), None);
                state.learn(lesson, widgets);
            }
            DocumentAction::Close => {
                self.repository.forget_draft();
                self.is_closing = true;
            }
        }
    }

    /// The file and the screen are the same now.
    fn settle(&mut self, diagram: Diagram, path: Option<PathBuf>) {
        if let Some(path) = &path {
            self.remember(path, &diagram);
        }
        (self.saved, self.path) = (diagram, path);
        (self.notice, self.drafted, self.born) = (None, None, None);
        self.repository.forget_draft();
    }

    /// Asks for a file that is not the diagram. `update` gives it back.
    pub fn ask(&mut self, ctx: &Context, wanted: Wanted, name: &str) {
        self.waiting = Some(Waiting::Other(wanted));
        let (kind, is_new) = wanted.kind();
        if is_new {
            self.chooser.choose_to_save(ctx, kind, name);
        } else {
            self.chooser.choose_to_open(ctx, kind);
        }
    }

    /// Tells the person that something went wrong.
    pub const fn fail(&mut self, failure: Failure) {
        self.notice = Some(Notice::Failed(failure));
    }

    /// Goes on with what does not end at once. Called on every frame. Gives
    /// the file that somebody else asked for.
    pub fn update(
        &mut self,
        ctx: &Context,
        state: &mut EditorState,
        untitled: &str,
    ) -> Option<(Wanted, PathBuf)> {
        untitled.clone_into(&mut self.untitled);
        let mut found = None;
        if let Some(chosen) = self.chooser.answer() {
            match (self.waiting.take(), chosen) {
                (Some(Waiting::Open), Chosen::File(path)) => {
                    self.perform(ctx, state, DocumentAction::OpenFile(path));
                }
                (Some(Waiting::Save(next)), Chosen::File(path)) => {
                    self.write(ctx, state, path, next);
                }
                (Some(Waiting::Other(wanted)), Chosen::File(path)) => {
                    found = Some((wanted, path));
                }
                (_, Chosen::Nothing) | (None, _) => {}
            }
        }
        self.keep_draft(ctx, state);
        found
    }
}
