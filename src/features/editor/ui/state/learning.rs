use super::super::super::data::models::{Lesson, LessonStep, Shape, ShapeKind};
use super::EditorState;
use crate::core::theme::YuragiSwatch;

/// A lesson while it is followed.
#[derive(Debug, Clone, PartialEq)]
pub struct Learning {
    pub lesson: Lesson,
    step: usize,
    /// How all was when this step began.
    before: Count,
}

/// What there is, to know when something is new.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Count {
    shapes: usize,
    written: usize,
    painted: usize,
    connectors: usize,
    tracks: usize,
    clips: usize,
    widgets: usize,
}

impl Learning {
    /// Nothing when it is over.
    #[must_use]
    pub fn step(&self) -> Option<LessonStep> {
        self.lesson.steps().get(self.step).copied()
    }

    /// Which one it is, counted from one, and how many there are.
    #[must_use]
    pub const fn place(&self) -> [usize; 2] {
        [self.step + 1, self.lesson.steps().len()]
    }
}

impl EditorState {
    #[must_use]
    pub const fn learning(&self) -> Option<&Learning> {
        self.learning.as_ref()
    }

    /// Starts a lesson with what is drawn now.
    pub fn learn(&mut self, lesson: Lesson, widgets: usize) {
        self.learning = Some(Learning { lesson, step: 0, before: self.count(widgets) });
    }

    pub fn stop_learning(&mut self) {
        self.learning = None;
    }

    /// Goes to the next step without doing this one.
    pub fn skip_step(&mut self, widgets: usize) {
        let before = self.count(widgets);
        if let Some(learning) = &mut self.learning {
            learning.step += 1;
            learning.before = before;
        }
    }

    /// Looks if the person did what the step asks. `widgets` is how many are
    /// kept.
    pub fn go_on_learning(&mut self, widgets: usize) {
        let Some(learning) = &self.learning else { return };
        if learning.step().is_some_and(|step| self.did(step, learning.before, widgets)) {
            self.skip_step(widgets);
        }
    }

    fn count(&self, widgets: usize) -> Count {
        let count = |what: fn(&Shape) -> bool| {
            self.diagram.shapes().iter().filter(|shape| what(shape)).count()
        };
        let tracks = &self.diagram.film().tracks;
        Count {
            shapes: self.diagram.shapes().len(),
            written: count(|shape| !shape.text.is_empty()),
            painted: count(|shape| shape.swatch != YuragiSwatch::Paper),
            connectors: self.diagram.connectors().len(),
            tracks: tracks.len(),
            clips: tracks.iter().map(|track| track.clips.len()).sum(),
            widgets,
        }
    }

    fn did(&self, step: LessonStep, before: Count, widgets: usize) -> bool {
        let now = self.count(widgets);
        let has = |kind| self.diagram.shapes().iter().any(|shape| shape.kind == kind);
        let chosen = self.selection.ids().len();
        match step {
            LessonStep::AddFigure | LessonStep::AddAnother | LessonStep::UseWidget => {
                now.shapes > before.shapes
            }
            LessonStep::Write => now.written > before.written && self.draft.is_none(),
            LessonStep::SelectBoth => chosen > 1,
            LessonStep::Connect => now.connectors > before.connectors,
            LessonStep::Paint => now.painted > before.painted,
            LessonStep::OpenText => self.from_text.is_some(),
            LessonStep::WriteText => {
                self.from_text.as_ref().is_some_and(|open| open.is_ready())
                    || now.shapes > before.shapes
            }
            LessonStep::InsertText => now.shapes > before.shapes,
            LessonStep::OpenFilm => self.reel.is_open,
            LessonStep::AddTrack => now.tracks > before.tracks,
            LessonStep::AddMove => now.clips > before.clips,
            LessonStep::Play => self.reel.is_playing,
            LessonStep::OpenVideo => self.video.is_open,
            LessonStep::ChooseVideo => !self.video.is_open,
            LessonStep::AddSwitch => has(ShapeKind::Switch),
            LessonStep::AddLamp => has(ShapeKind::Lamp),
            LessonStep::Test => self.player.is_some(),
            LessonStep::Press => self.player.as_ref().is_some_and(|player| {
                let shapes = player.diagram().shapes();
                shapes.iter().any(|shape| shape.kind == ShapeKind::Lamp && shape.is_on())
            }),
            LessonStep::Stop => self.player.is_none(),
            LessonStep::Group => {
                self.diagram.shapes().iter().any(|shape| self.diagram.group_of(shape.id).len() > 1)
            }
            LessonStep::SaveWidget => now.widgets > before.widgets,
        }
    }
}
