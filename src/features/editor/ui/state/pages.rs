//! The pages of the document: to go from one to another, and to change them.

use super::super::super::data::models::Diagram;
use super::EditorState;

/// The name of a page while it is written, and its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageDraft {
    pub page: usize,
    pub name: String,
    pub is_new: bool,
}

impl EditorState {
    /// Goes to another page. It is not a step to undo.
    pub fn turn_to(&mut self, page: usize) {
        if page == self.diagram.page() {
            return;
        }
        if let Some(turned) = self.diagram.turned_to(page) {
            self.see_page(turned);
        }
    }

    /// The next one, or the one before with -1. After the last comes the first.
    pub fn turn_page(&mut self, by: isize) {
        let count = self.diagram.pages().len();
        let page = self.diagram.page().checked_add_signed(by).unwrap_or(count - 1);
        self.turn_to(page % count);
    }

    /// Shows a document whose page in use can be another.
    fn see_page(&mut self, diagram: Diagram) {
        self.stop_acting();
        self.cancel_gesture();
        self.history.close_step();
        self.keep_view();
        self.diagram = diagram;
        self.arrive_at_page();
    }

    /// Remembers what was seen of this page, to come back to it.
    pub(super) fn keep_view(&mut self) {
        self.page_views.insert(self.diagram.page_id(), self.camera);
    }

    /// Something of one page means nothing in another.
    pub(super) fn arrive_at_page(&mut self) {
        self.selection.clear();
        (self.draft, self.points, self.pen) = (None, None, None);
        self.stage.clear();
        self.sees_page = true;
        let view = self.camera.view();
        match self.page_views.get(&self.diagram.page_id()) {
            Some(seen) => {
                self.camera = *seen;
                self.camera.set_view(view);
            }
            None => self.fits_soon = true,
        }
    }

    /// Changes the pages in one step, and goes to the one that is in use then.
    fn change_pages(&mut self, new: Option<Diagram>) {
        let Some(new) = new.filter(|new| *new != self.diagram) else { return };
        let before = self.diagram.clone();
        let is_other = new.page_id() != before.page_id();
        if is_other {
            self.see_page(new);
        } else {
            self.diagram = new;
        }
        self.history.record(before, None);
    }

    pub fn add_page(&mut self) {
        // With the same sheet: what goes together looks alike.
        let mut content = Diagram::default();
        content.background = self.diagram.background;
        self.change_pages(Some(self.diagram.with_page(String::new(), &content)));
    }

    /// One more with the same things. `name` is the one for the copy.
    pub fn copy_page(&mut self, page: usize, name: String) {
        let Some(turned) = self.diagram.turned_to(page) else { return };
        self.change_pages(Some(turned.with_page(name, &turned)));
    }

    pub fn remove_page(&mut self, page: usize) {
        self.change_pages(self.diagram.without_page(page));
    }

    pub fn move_page(&mut self, page: usize, to: usize) {
        self.change_pages(self.diagram.with_page_moved(page, to));
    }

    pub fn name_page(&mut self, page: usize, name: &str) {
        self.change_pages(self.diagram.with_page_named(page, name.trim().to_owned()));
    }
}
