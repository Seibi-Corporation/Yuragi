//! The studio: the editors on one side, and the canvas with its time on the
//! other.

use super::super::super::data::models::{Film, ObjectId};
use super::super::super::data::services::{FilmText, MotionProblem};
use super::{Change, EditorState};
use crate::core::l10n::YuragiTexts;

/// The editors of the studio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StudioTab {
    /// What moves and what answers, as code or as blocks.
    #[default]
    Rig,
    /// What can be drawn, and what is drawn.
    Model,
    /// The tracks, the movements and the sounds.
    Assets,
}

impl StudioTab {
    pub const ALL: [Self; 3] = [Self::Rig, Self::Model, Self::Assets];
}

/// The studio while it is open.
#[derive(Debug, Clone, Default)]
pub struct Studio {
    pub tab: StudioTab,
    /// The timeline as text, while a person writes it.
    code: String,
    problems: Vec<MotionProblem>,
    /// The film that the text says.
    film: Option<Film>,
}

impl Studio {
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    #[must_use]
    pub fn problems(&self) -> &[MotionProblem] {
        &self.problems
    }
}

impl EditorState {
    #[must_use]
    pub const fn studio(&self) -> Option<&Studio> {
        self.studio.as_ref()
    }

    pub fn toggle_studio(&mut self) {
        if self.studio.take().is_some() {
            return;
        }
        self.studio = Some(Studio::default());
        self.reel.is_open = true;
        self.fits_soon = true;
    }

    pub fn open_tab(&mut self, tab: StudioTab) {
        if self.studio.is_none() {
            self.toggle_studio();
        }
        if let Some(studio) = &mut self.studio {
            studio.tab = tab;
        }
    }

    /// Writes again the text when the film changed in another place.
    pub fn refresh_code(&mut self, names: &[(ObjectId, String)], texts: &YuragiTexts) {
        let film = self.diagram.film();
        let Some(studio) = &mut self.studio else { return };
        if studio.film.as_ref() != Some(film) {
            studio.code = FilmText::write(&self.diagram, names, texts);
            studio.film = Some(film.clone());
            studio.problems.clear();
        }
    }

    /// What a person wrote. When it is right it moves at once, and when it is
    /// not, the last film goes on.
    pub fn set_film_code(&mut self, code: String, names: &[(ObjectId, String)]) {
        let read = FilmText::read(&code, &self.diagram, names);
        let mut kept = None;
        let now = self.diagram.film().clone();
        let problems = match read {
            Ok(film) => {
                self.edit_film(Some(Change::Film), |now| *now = film);
                self.reel.selected = None;
                kept = Some(self.diagram.film().clone());
                Vec::new()
            }
            Err(problems) => problems,
        };
        if let Some(studio) = &mut self.studio {
            studio.code = code;
            studio.problems = problems;
            studio.film = Some(kept.unwrap_or(now));
        }
    }
}
