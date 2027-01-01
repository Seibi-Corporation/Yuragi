//! The logos of the cards: a whole pack, from a file or from the internet, or
//! one by one.

use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use egui::Context;

use super::super::super::data::services::{ImageTracer, LogoPack};
use super::{LibraryNotice, LibraryState, Wanted};
use crate::core::constants::WebPlaces;
use crate::core::errors::Failure;
use crate::core::platform::Downloader;

/// What is asked for, and who brings it.
#[derive(Default)]
pub struct LogoDesk {
    /// Without one, the app has no internet.
    downloader: Option<Box<dyn Downloader>>,
    /// The technology that waits for its logo.
    name: Option<String>,
    is_wanted: bool,
}

impl LogoDesk {
    #[must_use]
    pub fn new(downloader: Box<dyn Downloader>) -> Self {
        Self { downloader: Some(downloader), ..Self::default() }
    }

    /// The person wants to choose the logo of one technology.
    pub fn want(&mut self, name: &str) {
        self.name = Some(name.to_owned());
        self.is_wanted = true;
    }

    #[must_use]
    pub fn is_busy(&self) -> bool {
        self.downloader.as_ref().is_some_and(|one| one.is_busy())
    }
}

impl LibraryState {
    /// Brings an open library of logos. The person asked for it.
    pub fn download_logos(&mut self, ctx: &Context) {
        match &mut self.logo_desk.downloader {
            Some(downloader) => downloader.start(ctx, WebPlaces::LOGOS),
            None => self.notice = Some(LibraryNotice::Failed(Failure::NoInternet)),
        }
    }

    /// Uses the logos of a file for the cards, from now on.
    pub fn bring_logos(&mut self, path: &Path) {
        let brought = self.logos.read(path);
        self.use_logos(brought);
    }

    /// One picture, as the logo of the technology that waits for it.
    pub fn bring_logo(&mut self, path: &Path) {
        let Some(name) = self.logo_desk.name.take() else { return };
        let bytes = fs::read(path).map_err(|_| Failure::Storage);
        let traced = bytes.and_then(|bytes| ImageTracer::read(&bytes));
        let done = traced.and_then(|text| {
            let mut pack = self.logos.pack().map_or_else(LogoPack::default, |pack| (*pack).clone());
            pack.put(&name, text);
            self.logos.keep(Arc::new(pack))
        });
        self.notice = Some(match done {
            Ok(()) => LibraryNotice::Logo(name),
            Err(failure) => LibraryNotice::Failed(failure),
        });
    }

    fn use_logos(&mut self, brought: Result<LogoPack, Failure>) {
        let was = self.logos.pack();
        let done = brought.and_then(|pack| {
            let pack = match &was {
                Some(was) => pack.after(was),
                None => pack,
            };
            let count = pack.count();
            self.logos.keep(Arc::new(pack)).map(|()| count)
        });
        self.notice = Some(match done {
            Ok(count) => LibraryNotice::Logos(count),
            Err(failure) => LibraryNotice::Failed(failure),
        });
    }

    /// Goes on with what comes from the internet, and says which file the
    /// person wants to choose, once.
    pub fn go_on(&mut self) -> Option<Wanted> {
        let answer = self.logo_desk.downloader.as_mut().and_then(|one| one.answer());
        if let Some(answer) = answer {
            self.use_logos(answer.and_then(|bytes| LogoPack::read(Cursor::new(bytes))));
        }
        if std::mem::take(&mut self.logo_desk.is_wanted) {
            return Some(Wanted::Logo);
        }
        if self.textures.take_wish() {
            return Some(Wanted::Textures);
        }
        self.logos.take_wish().then_some(Wanted::Logos)
    }
}
