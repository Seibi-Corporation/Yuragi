use super::super::super::data::models::{Diagram, ObjectId, Widget};
use super::super::super::data::repositories::WidgetRepository;
use crate::core::errors::Failure;

/// What just happened with the widgets.
#[derive(Debug, Clone, PartialEq)]
pub enum LibraryNotice {
    Saved(String),
    /// It can still come back, to the place it had.
    Removed(usize, Widget),
    Failed(Failure),
}

/// The name that is being written for a new widget.
#[derive(Debug, Default)]
struct NameDraft {
    selection: Vec<ObjectId>,
    name: String,
}

/// The widgets a person saved, for every diagram.
pub struct LibraryState {
    repository: Box<dyn WidgetRepository>,
    widgets: Vec<Widget>,
    /// The file could not be read. Writing now would erase what it has.
    unread: Option<Failure>,
    notice: Option<LibraryNotice>,
    draft: NameDraft,
}

impl LibraryState {
    #[must_use]
    pub fn load(repository: Box<dyn WidgetRepository>) -> Self {
        let (widgets, unread) = match repository.load() {
            Ok(widgets) => (widgets, None),
            Err(failure) => (Vec::new(), Some(failure)),
        };
        Self { repository, widgets, unread, notice: None, draft: NameDraft::default() }
    }

    #[must_use]
    pub fn widgets(&self) -> &[Widget] {
        &self.widgets
    }

    #[must_use]
    pub const fn notice(&self) -> Option<&LibraryNotice> {
        self.notice.as_ref()
    }

    pub fn close_notice(&mut self) {
        self.notice = None;
    }

    /// The name of the next widget. It starts as `proposed` on each selection.
    pub fn draft_name(&mut self, selection: &[ObjectId], proposed: &str) -> &mut String {
        if self.draft.selection != selection {
            self.draft = NameDraft { selection: selection.to_vec(), name: proposed.to_owned() };
        }
        &mut self.draft.name
    }

    /// Keeps a widget. The last one goes first, where it is seen.
    pub fn add(&mut self, name: &str, content: Diagram) {
        let name = name.trim().to_owned();
        if name.is_empty() || content.shapes().is_empty() {
            return;
        }
        self.widgets.insert(0, Widget { name: name.clone(), content });
        self.notice = Some(LibraryNotice::Saved(name));
        self.store();
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.widgets.len() {
            let widget = self.widgets.remove(index);
            self.notice = Some(LibraryNotice::Removed(index, widget));
            self.store();
        }
    }

    /// Brings back the one that was just removed.
    pub fn bring_back(&mut self) {
        if let Some(LibraryNotice::Removed(index, widget)) = self.notice.take() {
            self.widgets.insert(index.min(self.widgets.len()), widget);
            self.store();
        }
    }

    fn store(&mut self) {
        let stored = self.unread.map_or_else(|| self.repository.save(&self.widgets), Err);
        if let Err(failure) = stored {
            self.notice = Some(LibraryNotice::Failed(failure));
        }
    }
}
