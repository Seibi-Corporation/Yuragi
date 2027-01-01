//! The stories of computing, and the technologies, in the editor.

use egui::{Pos2, pos2};

use super::super::super::data::models::{
    Diagram, ObjectId, Reach, Shape, ShapeKind, Story, StoryKind, Tech,
};
use super::super::super::data::services::{Snapping, UnfoldWords, open_drawing, unfold};
use super::{Change, EditorState};
use crate::core::theme::YuragiSwatch;

impl EditorState {
    pub fn add_story(&mut self, kind: StoryKind, center: Pos2) -> ObjectId {
        let id = self.add_shape(ShapeKind::Story, center);
        self.set_story(id, Story::new(kind));
        id
    }

    /// Changes how it is told. With other numbers it begins again.
    pub fn set_story(&mut self, id: ObjectId, story: Story) {
        self.change(Some(Change::Chip(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                let tells = |one: &Story| (one.kind, one.values.clone(), one.target);
                if shape.story.as_ref().map(tells) != Some(tells(&story)) {
                    shape.level = 0.0;
                }
                shape.story = Some(story);
            }
        });
    }

    /// The step that is seen while it is drawn.
    pub fn set_story_step(&mut self, id: ObjectId, step: usize, steps: usize) {
        let level = step as f32 / steps.max(1) as f32 * Shape::FULL;
        self.set_level(id, level);
    }

    /// A story becomes loose pieces, that a person can change. They go around
    /// its place, and they stay selected.
    pub fn take_apart(&mut self, id: ObjectId, words: &UnfoldWords<'_>) {
        let Some(shape) = self.diagram.shape(id) else { return };
        let (Some(story), center) = (shape.story.clone(), shape.frame.center()) else { return };
        let pieces = unfold(&story, words);
        let by = pos2(Snapping::on_grid(center.x), Snapping::on_grid(center.y)).to_vec2();
        let ids = self.change(None, |diagram| {
            diagram.remove(&[id]);
            diagram.insert(&pieces, by)
        });
        self.select(ids);
        // A piece that is added or put somewhere is there in all the states.
        self.reach = Reach::All;
        if let Some(bounds) = pieces.bounds() {
            self.camera.glide(|camera| camera.fit(bounds.translate(by)));
        }
    }

    pub fn add_tech(&mut self, tech: Tech, center: Pos2) -> ObjectId {
        let id = self.add_shape(ShapeKind::Tech, center);
        self.set_tech(id, tech);
        id
    }

    /// Its drawing becomes figures, that can be pulled and painted one by one.
    pub fn open_drawing(&mut self, id: ObjectId, parts: impl Fn(YuragiSwatch) -> Diagram) {
        let ids = self.change(None, |diagram| open_drawing(diagram, id, parts));
        if !ids.is_empty() {
            self.select(ids);
        }
    }

    pub fn set_tech(&mut self, id: ObjectId, tech: Tech) {
        self.change(Some(Change::Chip(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.tech = Some(tech);
            }
        });
    }
}
