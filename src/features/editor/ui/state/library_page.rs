use std::collections::BTreeMap;

use egui::{Context, Pos2, Vec2};

use super::super::super::data::models::Widget;
use super::{EditorState, LibraryState};
use crate::core::motion::Glide;
use crate::core::theme::YuragiMotion;

/// What the person asked for. The app decides where it leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryAction {
    Leave,
    /// The number of a widget to put in the diagram.
    Use(usize),
    /// The number of one to draw again.
    Edit(usize),
    /// The number of one that goes out of the app.
    Export(usize),
    /// A new one, from nothing.
    New,
}

/// What is seen of the library: the search, the group, and the widget that is
/// open.
#[derive(Debug, Default)]
pub struct LibraryPage {
    pub search: String,
    pub group: Option<String>,
    open: Option<OpenWidget>,
    /// Where each card goes, and what is left of its way.
    cards: BTreeMap<usize, (Pos2, Glide<2>)>,
}

/// A widget on the table. It works while it is looked at.
#[derive(Debug)]
pub struct OpenWidget {
    pub index: usize,
    pub name: String,
    pub group: String,
    pub preview: EditorState,
}

impl LibraryPage {
    pub fn open(&mut self, index: usize, widget: &Widget) {
        let mut preview = EditorState::default();
        preview.replace(widget.content.clone());
        preview.start_test();
        self.open = Some(OpenWidget {
            index,
            name: widget.name.clone(),
            group: widget.group.clone(),
            preview,
        });
    }

    #[must_use]
    pub const fn opened(&self) -> Option<&OpenWidget> {
        self.open.as_ref()
    }

    pub const fn opened_mut(&mut self) -> Option<&mut OpenWidget> {
        self.open.as_mut()
    }

    /// Keeps the name and the group, and closes it. Gives its number.
    pub fn close(&mut self, library: &mut LibraryState) -> Option<usize> {
        let open = self.open.take()?;
        library.rename(open.index, &open.name, &open.group);
        // Its group may have been the last of its kind.
        if self.group.as_ref().is_some_and(|group| !library.groups().contains(group)) {
            self.group = None;
        }
        Some(open.index)
    }

    /// Lets the cards go on to their places.
    pub fn go_on(&mut self, ctx: &Context, shown: &[usize]) {
        self.cards.retain(|index, _| shown.contains(index));
        let seconds = ctx.input(|input| input.stable_dt).min(YuragiMotion::FAST);
        let mut moves = false;
        for (_, way) in self.cards.values_mut() {
            way.go_on(seconds);
            moves |= !way.has_arrived();
        }
        if moves {
            ctx.request_repaint();
        }
    }

    /// Where a card is now, if it has to be in `goal`.
    pub fn place(&mut self, ctx: &Context, index: usize, goal: Pos2) -> Pos2 {
        let (was, way) = self.cards.entry(index).or_insert((goal, Glide::default()));
        if *was != goal {
            if !YuragiMotion::is_reduced(ctx) {
                way.push((*was - goal).into());
                ctx.request_repaint();
            }
            *was = goal;
        }
        goal + Vec2::from(way.away())
    }
}
