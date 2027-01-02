//! Finding widgets, putting them in order, and sharing them in a file.

use std::collections::BTreeSet;
use std::path::Path;

use super::super::super::data::models::{Diagram, Library, Widget};
use super::{LibraryNotice, LibraryState};
use crate::core::l10n::YuragiSearch;

impl LibraryState {
    pub fn tell_copied(&mut self, is_some: bool) {
        self.notice = Some(LibraryNotice::CopiedText(is_some));
    }

    /// The numbers of the widgets with those words in their name or group.
    #[must_use]
    pub fn found(&self, search: &str, group: Option<&str>) -> Vec<usize> {
        let is_found = |widget: &Widget| {
            group.is_none_or(|group| widget.group == group)
                && YuragiSearch::finds(&[widget.name.as_str(), &widget.group].join("\n"), search)
        };
        let all = self.widgets().iter().enumerate();
        all.filter(|(_, widget)| is_found(widget)).map(|(index, _)| index).collect()
    }

    /// The groups that have something, in order.
    #[must_use]
    pub fn groups(&self) -> Vec<String> {
        let groups = self.widgets().iter().map(|widget| widget.group.clone());
        let groups: BTreeSet<_> = groups.filter(|group| !group.is_empty()).collect();
        groups.into_iter().collect()
    }

    /// Changes the name and the group. Without a name it keeps the one it had.
    pub fn rename(&mut self, index: usize, name: &str, group: &str) {
        let Some(widget) = self.library.widgets.get_mut(index) else { return };
        let was = widget.clone();
        if !name.trim().is_empty() {
            name.trim().clone_into(&mut widget.name);
        }
        group.trim().clone_into(&mut widget.group);
        if *widget != was {
            self.store();
        }
    }

    /// Changes what is drawn in a widget. An empty one keeps what it had.
    pub fn redraw(&mut self, index: usize, content: Diagram) {
        let widget = self.library.widgets.get_mut(index);
        if let Some(widget) = widget.filter(|_| !content.shapes().is_empty()) {
            widget.content = content;
            self.notice = Some(LibraryNotice::Saved(widget.name.clone()));
            self.store();
        }
    }

    /// Adds what a shared file has and is not here yet.
    pub fn bring(&mut self, path: &Path) {
        let shared = match self.repository.bring(path) {
            Ok(shared) => shared,
            Err(failure) => {
                self.notice = Some(LibraryNotice::Failed(failure));
                return;
            }
        };
        let library = &mut self.library;
        let is_new = |widget: &Widget| !library.widgets.contains(widget);
        let widgets: Vec<_> = shared.widgets.into_iter().filter(is_new).collect();
        let count = widgets.len();
        library.widgets.splice(0..0, widgets);
        // Its own curves and animations stay when they have the same name.
        for curve in shared.curves {
            if library.curves.iter().all(|mine| mine.name != curve.name) {
                library.curves.push(curve);
            }
        }
        for animation in shared.animations {
            if library.animations.iter().all(|mine| mine.name != animation.name) {
                library.animations.push(animation);
            }
        }
        self.notice = Some(LibraryNotice::Brought(count));
        self.store();
    }

    /// Writes some widgets to a file for somebody else. With all of them go
    /// the curves and the animations too.
    pub fn share(&mut self, path: &Path, chosen: &[usize]) {
        let widgets = chosen.iter().filter_map(|index| self.widgets().get(*index).cloned());
        let widgets: Vec<_> = widgets.collect();
        let count = widgets.len();
        let mut shared = Library { widgets, ..Library::default() };
        if count == self.widgets().len() {
            shared.curves.clone_from(&self.library.curves);
            shared.animations.clone_from(&self.library.animations);
        }
        self.notice = Some(match self.repository.share(path, &shared) {
            Ok(()) => LibraryNotice::Shared(count),
            Err(failure) => LibraryNotice::Failed(failure),
        });
    }
}
