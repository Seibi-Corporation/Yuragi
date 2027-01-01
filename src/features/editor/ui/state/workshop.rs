use super::super::super::data::models::{Background, Diagram};
use super::{EditorState, LibraryState};

/// A widget on its own canvas, to be drawn part by part. The diagram waits
/// behind, as it was.
#[derive(Debug)]
pub struct Workshop {
    /// Its number in the library. `None` when it is new.
    index: Option<usize>,
    pub name: String,
    pub state: EditorState,
    /// How it was when it came.
    saved: Diagram,
    /// The person leaves, and there are changes.
    pub asks: bool,
}

impl Workshop {
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self::of(None, name.to_owned(), Diagram::default())
    }

    /// One of the library.
    #[must_use]
    pub fn open(library: &LibraryState, index: usize) -> Option<Self> {
        let widget = library.widgets().get(index)?;
        Some(Self::of(Some(index), widget.name.clone(), widget.content.clone()))
    }

    fn of(index: Option<usize>, name: String, content: Diagram) -> Self {
        let mut state = EditorState::default();
        state.replace(content.clone());
        state.is_piece = true;
        Self { index, name, state, saved: content, asks: false }
    }

    #[must_use]
    pub fn is_changed(&self) -> bool {
        *self.state.diagram() != self.saved
    }

    /// Keeps it in the library. Gives its number when it is new.
    pub fn save(&self, library: &mut LibraryState) -> Option<usize> {
        let mut content = self.state.diagram().clone();
        content.background = Background::default();
        match self.index {
            Some(index) => {
                library.redraw(index, content);
                None
            }
            None if content.shapes().is_empty() => None,
            None => {
                library.add(&self.name, content);
                Some(0)
            }
        }
    }
}
