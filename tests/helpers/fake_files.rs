use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use egui::Context;
use yuragi::core::errors::Failure;
use yuragi::core::platform::{Chosen, FileChooser, FileKind};
use yuragi::features::editor::{Diagram, DiagramRepository, WorkDraft};

/// A disk that lives in the test, and the window that chooses its files.
#[derive(Clone, Default)]
pub struct FakeFiles {
    pub files: Rc<RefCell<BTreeMap<PathBuf, Diagram>>>,
    pub draft: Rc<RefCell<Option<WorkDraft>>>,
    /// What the person will choose, in order.
    pub choices: Rc<RefCell<VecDeque<Chosen>>>,
    /// The names that were proposed to save.
    pub proposed: Rc<RefCell<Vec<String>>>,
    pub recents: Rc<RefCell<Vec<PathBuf>>>,
    pub asked: Rc<RefCell<bool>>,
    /// Of which file, when, and how it was.
    pub versions: Rc<RefCell<Vec<(PathBuf, SystemTime, Diagram)>>>,
    /// The disk is full.
    pub broken: bool,
}

impl FakeFiles {
    pub fn will_choose(&self, choice: Chosen) {
        self.choices.borrow_mut().push_back(choice);
    }

    pub fn will_choose_file(&self, path: &str) {
        self.will_choose(Chosen::File(path.into()));
    }
}

impl DiagramRepository for FakeFiles {
    fn open(&self, path: &Path) -> Result<Diagram, Failure> {
        self.files.borrow().get(path).cloned().ok_or(Failure::Unreadable)
    }

    fn save(&self, path: &Path, diagram: &Diagram) -> Result<(), Failure> {
        if self.broken {
            return Err(Failure::Storage);
        }
        self.files.borrow_mut().insert(path.to_owned(), diagram.clone());
        Ok(())
    }

    fn draft(&self) -> Option<WorkDraft> {
        self.draft.borrow().clone()
    }

    fn keep_draft(&self, draft: &WorkDraft) -> Result<(), Failure> {
        *self.draft.borrow_mut() = Some(draft.clone());
        Ok(())
    }

    fn forget_draft(&self) {
        *self.draft.borrow_mut() = None;
    }

    fn versions(&self, path: &Path) -> Vec<SystemTime> {
        let versions = self.versions.borrow();
        let own = versions.iter().filter(|(of, ..)| of == path);
        own.rev().map(|(_, when, _)| *when).collect()
    }

    fn version(&self, _path: &Path, when: SystemTime) -> Result<Diagram, Failure> {
        let versions = self.versions.borrow();
        let found = versions.iter().find(|(_, one, _)| *one == when);
        found.map(|(.., diagram)| diagram.clone()).ok_or(Failure::Storage)
    }

    fn recents(&self) -> Vec<PathBuf> {
        self.recents.borrow().clone()
    }

    fn keep_recents(&self, paths: &[PathBuf]) {
        *self.recents.borrow_mut() = paths.to_vec();
    }
}

impl FileChooser for FakeFiles {
    fn choose_to_open(&mut self, _ctx: &Context, _kind: FileKind) {
        *self.asked.borrow_mut() = true;
    }

    fn choose_to_save(&mut self, _ctx: &Context, _kind: FileKind, name: &str) {
        self.proposed.borrow_mut().push(name.to_owned());
        *self.asked.borrow_mut() = true;
    }

    fn answer(&mut self) -> Option<Chosen> {
        let asked = self.asked.replace(false);
        if asked { self.choices.borrow_mut().pop_front() } else { None }
    }
}
