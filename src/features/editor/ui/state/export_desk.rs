use std::sync::mpsc::{Receiver, TryRecvError, channel};

use egui::{ColorImage, Context};

use super::super::super::data::models::Diagram;
use super::EditorState;
use crate::core::errors::Failure;
use crate::core::platform::FileKind;
use crate::core::theme::YuragiSizes;

/// What the drawing goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportKind {
    #[default]
    Png,
    Svg,
    Pdf,
    Gif,
    /// A page of the internet, that moves and answers.
    Web,
}

impl ExportKind {
    pub const ALL: [Self; 5] = [Self::Png, Self::Svg, Self::Pdf, Self::Gif, Self::Web];

    #[must_use]
    pub const fn file(self) -> FileKind {
        match self {
            Self::Png => FileKind::Png,
            Self::Svg => FileKind::Svg,
            Self::Pdf => FileKind::Pdf,
            Self::Gif => FileKind::Gif,
            Self::Web => FileKind::Web,
        }
    }

    /// The choices of how large it is. Lines have no size.
    #[must_use]
    pub const fn sizes(self) -> Option<[f32; 3]> {
        match self {
            Self::Png => Some(YuragiSizes::PICTURE_SCALES),
            Self::Gif => Some(YuragiSizes::GIF_SIDES),
            Self::Svg | Self::Pdf | Self::Web => None,
        }
    }
}

/// How much of it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportPart {
    #[default]
    Page,
    Selection,
    /// Every page, one after another. Only a PDF and the internet have room.
    Book,
}

/// What was asked for, as it was in that moment.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExportOrder {
    pub kind: ExportKind,
    /// Each drawing with its name.
    pub pages: Vec<(String, Diagram)>,
    /// The pixels of each point, or the longest side.
    pub size: f32,
    pub is_clear: bool,
    /// What each page is called by the scripts, and the one that is seen first.
    pub ids: Vec<u32>,
    pub first: usize,
}

/// The window that exports, and what was asked for in it.
#[derive(Debug, Default)]
pub struct ExportDesk {
    pub is_open: bool,
    pub kind: ExportKind,
    pub part: ExportPart,
    /// Which of the three sizes.
    pub chosen_size: usize,
    /// Without its background.
    pub is_clear: bool,
    /// A template that is exported, and not the drawing.
    template: Option<(String, Diagram)>,
    /// The one of the document, when it has a file.
    pub name: Option<String>,
    wanted: Option<ExportOrder>,
    is_asked: bool,
    is_copied: bool,
    copying: Option<Receiver<Result<ColorImage, Failure>>>,
    copied: Option<Result<(), Failure>>,
}

impl ExportDesk {
    /// The middle one of the sizes.
    const USUAL: usize = 1;

    /// What is selected goes alone, as a person expects.
    pub fn open(&mut self, has_selection: bool) {
        self.start(None, if has_selection { ExportPart::Selection } else { ExportPart::Page });
    }

    pub fn open_template(&mut self, name: String, content: Diagram) {
        self.start(Some((name, content)), ExportPart::Page);
    }

    fn start(&mut self, template: Option<(String, Diagram)>, part: ExportPart) {
        let (kind, is_clear) = (self.kind, self.is_clear);
        let (copying, copied) = (self.copying.take(), self.copied.take());
        let chosen_size = Self::USUAL;
        *self = Self {
            is_open: true,
            kind,
            part,
            chosen_size,
            is_clear,
            template,
            copying,
            copied,
            ..Self::default()
        };
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.template = None;
    }

    #[must_use]
    pub const fn template(&self) -> Option<&(String, Diagram)> {
        self.template.as_ref()
    }

    /// The person knows how they want it, and has to say where.
    pub fn want(&mut self, order: ExportOrder) {
        self.close();
        self.wanted = Some(order);
        self.is_asked = true;
    }

    /// The same, for the clipboard.
    pub fn want_copy(&mut self, order: ExportOrder) {
        self.close();
        self.wanted = Some(order);
        self.is_copied = true;
    }

    /// Says it once, to who makes the copy.
    pub fn take_copy(&mut self) -> Option<ExportOrder> {
        std::mem::take(&mut self.is_copied).then(|| self.wanted.take())?
    }

    /// The pixels of each point, or the longest side.
    #[must_use]
    pub fn size(&self) -> f32 {
        let sizes = self.kind.sizes().unwrap_or(YuragiSizes::PICTURE_SCALES);
        sizes.get(self.chosen_size).copied().unwrap_or(1.0)
    }

    /// Says it once, to who opens the window of files.
    pub fn take_wish(&mut self) -> Option<(ExportKind, String)> {
        std::mem::take(&mut self.is_asked).then_some(())?;
        let order = self.wanted.as_ref()?;
        // Some signs cannot be in the name of a file.
        let name =
            order.pages.first()?.0.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " ");
        Some((order.kind, name))
    }

    /// There is a place for it.
    pub const fn take_order(&mut self) -> Option<ExportOrder> {
        self.wanted.take()
    }

    /// Makes the picture in another thread, for the clipboard.
    pub fn copy(
        &mut self,
        ctx: &Context,
        make: impl FnOnce() -> Result<ColorImage, Failure> + Send + 'static,
    ) {
        let (sender, answer) = channel();
        self.copying = Some(answer);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            // It only fails when the app has closed: there is nobody to tell.
            let _ = sender.send(make());
            ctx.request_repaint();
        });
    }

    /// Looks if the copy is ready.
    pub fn go_on(&mut self, ctx: &Context) {
        let Some(answer) = &self.copying else { return };
        let made = match answer.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(Failure::ExportFailed),
            Ok(made) => made,
        };
        self.copying = None;
        self.copied = Some(made.map(|image| ctx.copy_image(image)));
    }

    /// How the last copy went.
    #[must_use]
    pub const fn copied(&self) -> Option<Result<(), Failure>> {
        self.copied
    }

    pub const fn forget(&mut self) {
        self.copied = None;
    }
}

impl EditorState {
    pub fn open_export(&mut self) {
        // One at a time.
        if self.video.work.is_none() {
            self.exporting.open(!self.selection.ids().is_empty());
        }
    }

    /// What the scripts call each page, and the one that is seen first.
    #[must_use]
    pub fn exported_ids(&self) -> (Vec<u32>, usize) {
        let pages = self.diagram.pages().into_iter().map(|page| page.id);
        if self.exporting.template().is_none() && self.exporting.part == ExportPart::Book {
            (pages.collect(), self.diagram.page())
        } else {
            (vec![self.diagram.page_id()], 0)
        }
    }

    /// The drawings that would go out now. `name` is the one of the document.
    #[must_use]
    pub fn exported(&self, name: &str) -> Vec<(String, Diagram)> {
        if let Some((name, content)) = self.exporting.template() {
            return vec![(name.clone(), content.shared())];
        }
        if self.exporting.part == ExportPart::Selection && !self.selection.ids().is_empty() {
            let mut content = self.selection_content();
            content.background = self.diagram.background;
            return vec![(name.to_owned(), content.shared())];
        }
        let pages = self.diagram.contents();
        let is_book = self.exporting.part == ExportPart::Book;
        let (is_only, here) = (pages.len() < 2, self.diagram.page());
        let pages = pages.into_iter().enumerate();
        let pages = pages.filter(|(index, _)| is_book || *index == here);
        let named = pages.map(|(index, (page, content))| {
            let name = match page.trim() {
                _ if is_only => name.to_owned(),
                "" => format!("{} {}", name, index + 1),
                page => format!("{} - {}", name, page),
            };
            (name, content.shared())
        });
        named.collect()
    }
}
