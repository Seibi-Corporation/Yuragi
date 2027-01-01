//! Looks for words in the whole document, and changes them.

use std::collections::BTreeMap;

use super::super::super::data::models::{Diagram, ObjectId};
use super::super::super::data::services::{Found, Seeking};
use super::EditorState;

/// What is looked for, while its bar is open.
#[derive(Debug, Clone, Default)]
pub struct Seeker {
    pub words: String,
    pub with: String,
    pub is_new: bool,
    found: Vec<Found>,
    /// The place of the one that is seen.
    at: Option<usize>,
    /// What was read, to read it again only when it changes.
    read: Option<(String, Diagram)>,
}

impl Seeker {
    #[must_use]
    pub fn count(&self) -> usize {
        self.found.len()
    }

    /// The one that is seen, from one.
    #[must_use]
    pub fn number(&self) -> Option<usize> {
        self.at.map(|at| at + 1)
    }
}

impl EditorState {
    #[must_use]
    pub const fn seeker(&self) -> Option<&Seeker> {
        self.seeker.as_ref()
    }

    pub const fn seeker_mut(&mut self) -> Option<&mut Seeker> {
        self.seeker.as_mut()
    }

    /// Opens the bar, or goes back to it.
    pub fn start_seeking(&mut self) {
        let seeker = self.seeker.get_or_insert_with(Seeker::default);
        seeker.is_new = true;
    }

    pub fn stop_seeking(&mut self) {
        self.seeker = None;
    }

    /// Looks again when the words or the document changed.
    pub fn seek(&mut self) {
        let Some(seeker) = &mut self.seeker else { return };
        let is_read = seeker.read.as_ref().is_some_and(|(words, diagram)| {
            *words == seeker.words && diagram.is_same_document(&self.diagram)
        });
        if is_read {
            return;
        }
        let seen = seeker.at.and_then(|at| seeker.found.get(at)).copied();
        seeker.found = Seeking::all(&self.diagram, &seeker.words);
        // The same one while it is still there.
        seeker.at = seen.and_then(|seen| seeker.found.iter().position(|one| *one == seen));
        seeker.read = Some((seeker.words.clone(), self.diagram.clone()));
    }

    /// Goes to the next one, or back. After the last comes the first.
    pub fn seek_next(&mut self, is_back: bool) {
        self.seek();
        let Some(seeker) = &mut self.seeker else { return };
        let count = seeker.found.len();
        if count == 0 {
            return;
        }
        let at = match (seeker.at, is_back) {
            (None, false) => 0,
            (None, true) => count - 1,
            (Some(at), false) => (at + 1) % count,
            (Some(at), true) => (at + count - 1) % count,
        };
        seeker.at = Some(at);
        let found = seeker.found[at];
        self.turn_to(found.page);
        self.select([found.id]);
        self.reveal_found(found.id);
    }

    fn reveal_found(&mut self, id: ObjectId) {
        let frame = self.diagram.shape(id).map(|shape| shape.frame).or_else(|| {
            let one = self.diagram.connector(id)?;
            let [from, to] = [one.from, one.to].map(|end| self.diagram.shape(end));
            Some(from?.frame.union(to?.frame))
        });
        // A page that was never seen is fitted first.
        if let Some(frame) = frame.filter(|_| !self.fits_soon) {
            self.camera.glide(|camera| camera.reveal(frame));
        }
    }

    /// Changes the one that is seen, and goes to the next. With none seen, it
    /// only goes to the first: nobody changes what they did not see.
    pub fn replace_one(&mut self) {
        self.seek();
        let Some(seeker) = &self.seeker else { return };
        if let Some(found) = seeker.at.and_then(|at| seeker.found.get(at)).copied() {
            let (words, with) = (seeker.words.clone(), seeker.with.clone());
            self.turn_to(found.page);
            self.change(None, |diagram| Seeking::replace(diagram, &[found.id], &words, &with));
            self.seek();
            // The next one has now the place of this one.
            if let Some(seeker) = &mut self.seeker
                && seeker.at.is_none()
            {
                let next = seeker.found.iter().position(|one| one.page >= found.page);
                seeker.at = next.unwrap_or_default().checked_sub(1);
            }
        }
        self.seek_next(false);
    }

    /// Changes all of them, in every page, in one step. Says how many.
    pub fn replace_all(&mut self) -> usize {
        self.seek();
        let Some(seeker) = &self.seeker else { return 0 };
        let (words, with) = (seeker.words.clone(), seeker.with.clone());
        let mut pages: BTreeMap<usize, Vec<ObjectId>> = BTreeMap::new();
        for found in &seeker.found {
            pages.entry(found.page).or_default().push(found.id);
        }
        let count = seeker.found.len();
        let page = self.diagram.page();
        self.change(None, |diagram| {
            let mut all = diagram.clone();
            for (page, ids) in pages {
                let Some(mut turned) = all.turned_to(page) else { continue };
                let before = turned.clone();
                Seeking::replace(&mut turned, &ids, &words, &with);
                // What is locked says the same.
                turned.settle(&before, 0);
                all = turned;
            }
            if let Some(back) = all.turned_to(page) {
                *diagram = back;
            }
        });
        count
    }
}
