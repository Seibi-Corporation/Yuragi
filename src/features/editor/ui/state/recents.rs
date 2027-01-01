//! The last diagrams that were open.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::super::super::data::models::Diagram;
use super::DocumentState;

/// As many as are seen without looking for them.
const MOST: usize = 6;

/// One of the last diagrams. Its drawing comes a little later.
#[derive(Debug, Clone)]
pub struct Recent {
    pub path: PathBuf,
    /// Nothing until it is read. `Some(None)` when it cannot be.
    look: Option<Option<Arc<Diagram>>>,
}

impl Recent {
    pub(super) const fn new(path: PathBuf) -> Self {
        Self { path, look: None }
    }

    #[must_use]
    pub fn name(&self) -> String {
        self.path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
    }

    /// The name of its folder, to tell two that are called the same.
    #[must_use]
    pub fn folder(&self) -> String {
        let folder = self.path.parent().and_then(Path::file_name).unwrap_or_default();
        folder.to_string_lossy().into_owned()
    }

    #[must_use]
    pub fn content(&self) -> Option<&Arc<Diagram>> {
        self.look.as_ref()?.as_ref()
    }
}

impl DocumentState {
    /// The ones that can be opened, the last one first. One that is not there
    /// now, as in a disk that was taken out, waits without being seen.
    pub fn recents(&self) -> impl Iterator<Item = &Recent> {
        self.recents.iter().filter(|recent| !matches!(recent.look, Some(None)))
    }

    /// Reads one of the drawings that are missing. Says if there are more.
    pub fn look_at_recents(&mut self) -> bool {
        let Some(recent) = self.recents.iter_mut().find(|recent| recent.look.is_none()) else {
            return false;
        };
        recent.look = Some(self.repository.open(&recent.path).ok().map(Arc::new));
        true
    }

    /// Leaves it the first of all, and remembers it for the next time.
    pub(super) fn remember(&mut self, path: &Path, diagram: &Diagram) {
        self.recents.retain(|recent| recent.path != path);
        let look = Some(Some(Arc::new(diagram.clone())));
        self.recents.insert(0, Recent { path: path.to_owned(), look });
        self.recents.truncate(MOST);
        self.keep_recents();
    }

    /// Only the list. The files stay where they are.
    pub fn forget_recents(&mut self) {
        self.recents.clear();
        self.keep_recents();
    }

    fn keep_recents(&self) {
        let paths: Vec<_> = self.recents.iter().map(|recent| recent.path.clone()).collect();
        self.repository.keep_recents(&paths);
    }
}
