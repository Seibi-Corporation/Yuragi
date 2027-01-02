use super::super::super::data::models::{
    Diagram, Gestures, Library, ObjectId, OwnAnimation, SavedCurve, Widget,
};
use super::super::super::data::repositories::WidgetRepository;
use super::super::super::data::services::{CubePack, Example, LogoPack};
use super::{LogoDesk, PackShelf};
use crate::core::errors::Failure;
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;

/// What just happened with the widgets.
#[derive(Debug, Clone, PartialEq)]
pub enum LibraryNotice {
    Saved(String),
    /// It can still come back, to the place it had.
    Removed(usize, Widget),
    /// How many came from a file, and how many went to one.
    Brought(usize),
    Shared(usize),
    /// How many textures a pack has for the blocks.
    Textures(usize),
    /// How many logos a pack has for the cards.
    Logos(usize),
    /// A technology has its own logo now.
    Logo(String),
    Failed(Failure),
    /// The diagram went to the clipboard as a text, or there was nothing.
    CopiedText(bool),
}

/// The name that is being written for a new widget.
#[derive(Debug, Default)]
struct NameDraft {
    selection: Vec<ObjectId>,
    name: String,
}

/// The widgets a person saved, for every diagram.
pub struct LibraryState {
    pub(super) repository: Box<dyn WidgetRepository>,
    pub(super) library: Library,
    /// The file could not be read. Writing now would erase what it has.
    unread: Option<Failure>,
    pub(super) notice: Option<LibraryNotice>,
    draft: NameDraft,
    pub textures: PackShelf<CubePack>,
    pub logos: PackShelf<LogoPack>,
    pub logo_desk: LogoDesk,
}

impl LibraryState {
    #[must_use]
    pub fn load(repository: Box<dyn WidgetRepository>) -> Self {
        let (library, unread) = match repository.load() {
            Ok(library) => (library, None),
            Err(failure) => (Library::default(), Some(failure)),
        };
        Self {
            repository,
            library,
            unread,
            notice: None,
            draft: NameDraft::default(),
            textures: PackShelf::default(),
            logos: PackShelf::default(),
            logo_desk: LogoDesk::default(),
        }
    }

    #[must_use]
    pub fn widgets(&self) -> &[Widget] {
        &self.library.widgets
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
        self.library
            .widgets
            .insert(0, Widget { name: name.clone(), group: String::new(), content });
        self.notice = Some(LibraryNotice::Saved(name));
        self.store();
    }

    /// Brings the examples that are not here yet.
    pub fn bring_examples(&mut self, texts: &YuragiTexts) {
        let all = Example::ALL.map(|example| example.widget(texts));
        let is_new = |one: &Widget| self.library.widgets.iter().all(|kept| kept.name != one.name);
        let new: Vec<_> = all.into_iter().filter(is_new).collect();
        self.notice = Some(LibraryNotice::Brought(new.len()));
        if !new.is_empty() {
            self.library.widgets.splice(0..0, new);
            self.store();
        }
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.library.widgets.len() {
            let widget = self.library.widgets.remove(index);
            self.notice = Some(LibraryNotice::Removed(index, widget));
            self.store();
        }
    }

    /// Brings back the one that was just removed.
    pub fn bring_back(&mut self) {
        if let Some(LibraryNotice::Removed(index, widget)) = self.notice.take() {
            self.library.widgets.insert(index.min(self.library.widgets.len()), widget);
            self.store();
        }
    }

    #[must_use]
    pub fn curves(&self) -> &[SavedCurve] {
        &self.library.curves
    }

    /// Keeps a curve. One with the same name is replaced.
    pub fn add_curve(&mut self, name: &str, curve: YuragiCurve) {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        self.library.curves.retain(|saved| saved.name != name);
        self.library.curves.push(SavedCurve { name, curve });
        self.store();
    }

    #[must_use]
    pub fn animations(&self) -> &[OwnAnimation] {
        &self.library.animations
    }

    /// Keeps an animation. One with the same name becomes this one.
    pub fn add_animation(&mut self, animation: &OwnAnimation) {
        let all = &mut self.library.animations;
        match all.iter_mut().find(|kept| kept.name == animation.name) {
            Some(kept) => kept.clone_from(animation),
            None => all.push(animation.clone()),
        }
        self.store();
    }

    #[must_use]
    pub const fn gestures(&self) -> &Gestures {
        &self.library.gestures
    }

    pub fn set_gestures(&mut self, gestures: Gestures) {
        self.library.gestures = gestures;
        self.store();
    }

    pub fn remove_animation(&mut self, name: &str) {
        self.library.animations.retain(|kept| kept.name != name);
        self.store();
    }

    pub(super) fn store(&mut self) {
        let stored = self.unread.map_or_else(|| self.repository.save(&self.library), Err);
        if let Err(failure) = stored {
            self.notice = Some(LibraryNotice::Failed(failure));
        }
    }
}
