//! The pages of a document. A diagram is the page that is in use, and it takes the
//! others with it: so each step to undo knows in what page it was.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::{Diagram, PageWay};

/// One page of a document.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Page {
    pub id: u32,
    /// Empty until the person gives it one.
    pub name: String,
    /// What it has. The one in use has nothing here: it is the diagram itself.
    rest: Option<Arc<Diagram>>,
}

/// Nothing in it is a document with only one page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Book {
    pages: Vec<Page>,
}

/// Every page with what it has, out of the book.
type Loose = Vec<(u32, String, Arc<Diagram>)>;

impl Diagram {
    /// What is known of each page, in their order.
    #[must_use]
    pub fn pages(&self) -> Vec<Page> {
        if self.book.pages.is_empty() { vec![Page::default()] } else { self.book.pages.clone() }
    }

    /// The place of the page in use.
    #[must_use]
    pub fn page(&self) -> usize {
        self.book.pages.iter().position(|page| page.rest.is_none()).unwrap_or_default()
    }

    #[must_use]
    pub fn page_id(&self) -> u32 {
        self.book.pages.get(self.page()).map_or(0, |page| page.id)
    }

    /// Only this page.
    #[must_use]
    pub fn alone(&self) -> Self {
        Self { book: Arc::default(), ..self.clone() }
    }

    fn take_apart(&self) -> Loose {
        let own = Arc::new(self.alone());
        let pages = self.pages().into_iter().map(|page| {
            let content = page.rest.unwrap_or_else(|| Arc::clone(&own));
            (page.id, page.name, content)
        });
        pages.collect()
    }

    /// The document with these pages, and one of them in use.
    fn put_together(pages: &Loose, current: usize) -> Option<Self> {
        let (.., content) = pages.get(current)?;
        let list = pages.iter().enumerate().map(|(index, (id, name, content))| Page {
            id: *id,
            name: name.clone(),
            rest: (index != current).then(|| Arc::clone(content)),
        });
        let book = Book { pages: list.collect() };
        // One without a name says nothing that a diagram alone does not.
        let is_plain = matches!(book.pages.as_slice(), [page] if page.name.is_empty());
        let book = if is_plain { Arc::default() } else { Arc::new(book) };
        Some(Self { book, ..Self::clone(content) })
    }

    /// What is in each page, out of the book.
    #[must_use]
    pub fn contents(&self) -> Vec<(String, Arc<Self>)> {
        self.take_apart().into_iter().map(|(_, name, content)| (name, content)).collect()
    }

    /// The other way: for a file.
    #[must_use]
    pub fn from_contents(pages: Vec<(u32, String, Self)>, current: usize) -> Option<Self> {
        let ids: BTreeSet<_> = pages.iter().map(|(id, ..)| *id).collect();
        // The first files did not say which one is which.
        let is_right = ids.len() == pages.len();
        let pages = (0..).zip(pages).map(|(index, (id, name, one))| {
            (if is_right { id } else { index }, name, Arc::new(one.alone()))
        });
        Self::put_together(&pages.collect(), current)
    }

    /// Where a way leads from the page that is seen. Nowhere when there is no
    /// such page.
    #[must_use]
    pub fn page_of(&self, way: PageWay) -> Option<usize> {
        let (pages, here) = (self.pages(), self.page());
        let page = match way {
            PageWay::Next => Some(here + 1).filter(|page| *page < pages.len()),
            PageWay::Before => here.checked_sub(1),
            PageWay::To(id) => pages.iter().position(|page| page.id == id),
        };
        page.filter(|page| *page != here)
    }

    /// The same document, with another page in use.
    #[must_use]
    pub fn turned_to(&self, page: usize) -> Option<Self> {
        Self::put_together(&self.take_apart(), page)
    }

    /// With one more after this one, that is the one in use.
    #[must_use]
    pub fn with_page(&self, name: String, content: &Self) -> Self {
        let mut pages = self.take_apart();
        let id = pages.iter().map(|(id, ..)| *id).max().unwrap_or_default() + 1;
        let place = self.page() + 1;
        pages.insert(place, (id, name, Arc::new(content.alone())));
        Self::put_together(&pages, place).unwrap_or_else(|| self.clone())
    }

    /// Without one of them. The last one cannot go.
    #[must_use]
    pub fn without_page(&self, page: usize) -> Option<Self> {
        let mut pages = self.take_apart();
        if pages.len() < 2 || page >= pages.len() {
            return None;
        }
        pages.remove(page);
        let current = self.page();
        let current = if page < current { current - 1 } else { current.min(pages.len() - 1) };
        Self::put_together(&pages, current)
    }

    #[must_use]
    pub fn with_page_moved(&self, from: usize, to: usize) -> Option<Self> {
        let mut pages = self.take_apart();
        if from >= pages.len() || to >= pages.len() {
            return None;
        }
        let used = self.page_id();
        let page = pages.remove(from);
        pages.insert(to, page);
        let current = pages.iter().position(|(id, ..)| *id == used)?;
        Self::put_together(&pages, current)
    }

    #[must_use]
    pub fn with_page_named(&self, page: usize, name: String) -> Option<Self> {
        let mut pages = self.take_apart();
        pages.get_mut(page)?.1 = name;
        Self::put_together(&pages, self.page())
    }

    /// The same pages with the same things, whatever the one in use is.
    #[must_use]
    pub fn is_same_document(&self, other: &Self) -> bool {
        if self.page_id() == other.page_id() {
            return self == other;
        }
        let (one, two) = (self.take_apart(), other.take_apart());
        one.len() == two.len()
            && one.iter().zip(&two).all(|(one, two)| {
                (one.0, &one.1) == (two.0, &two.1)
                    && (Arc::ptr_eq(&one.2, &two.2) || one.2 == two.2)
            })
    }
}
