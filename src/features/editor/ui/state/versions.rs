//! How the file was each time that it was saved.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use super::super::super::data::models::Diagram;
use super::{DocumentState, EditorState};

/// The window of the versions, and the one that is looked at.
#[derive(Debug, Clone, Default)]
pub struct Versions {
    /// The last one first.
    pub all: Vec<SystemTime>,
    chosen: Option<SystemTime>,
    /// Nothing when it cannot be read any more.
    seen: Option<Arc<Diagram>>,
}

/// How long ago something was, in the largest measure that says something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ago {
    Now,
    Minutes(u64),
    Hours(u64),
    Days(u64),
}

impl Ago {
    #[must_use]
    pub fn of(when: SystemTime, now: SystemTime) -> Self {
        // A clock that was put back says the future: it is now.
        let seconds = now.duration_since(when).unwrap_or(Duration::ZERO).as_secs();
        match seconds / 60 {
            0 => Self::Now,
            minutes @ ..60 => Self::Minutes(minutes),
            minutes @ ..1440 => Self::Hours(minutes / 60),
            minutes => Self::Days(minutes / 1440),
        }
    }
}

impl Versions {
    #[must_use]
    pub const fn chosen(&self) -> Option<SystemTime> {
        self.chosen
    }

    #[must_use]
    pub const fn seen(&self) -> Option<&Arc<Diagram>> {
        self.seen.as_ref()
    }
}

impl DocumentState {
    #[must_use]
    pub const fn versions(&self) -> Option<&Versions> {
        self.versions.as_ref()
    }

    pub fn open_versions(&mut self) {
        let all = self.path.as_deref().map(|path| self.repository.versions(path));
        let all = all.unwrap_or_default();
        self.versions = Some(Versions { all: all.clone(), ..Versions::default() });
        if let Some(last) = all.first() {
            self.choose_version(*last);
        }
    }

    pub fn close_versions(&mut self) {
        self.versions = None;
    }

    /// Shows one of them, without touching the diagram.
    pub fn choose_version(&mut self, when: SystemTime) {
        let Some(path) = self.path.as_deref() else { return };
        let seen = self.repository.version(path, when).ok().map(Arc::new);
        if let Some(versions) = &mut self.versions {
            (versions.chosen, versions.seen) = (Some(when), seen);
        }
    }

    /// The diagram is as it was then. It is one more change, that can be undone.
    pub fn bring_version(&mut self, state: &mut EditorState) {
        let seen = self.versions.take().and_then(|versions| versions.seen);
        if let Some(seen) = seen {
            state.become_other(Diagram::clone(&seen));
        }
    }
}
