//! The stories of computing, and the technologies, in the editor.

use egui::Pos2;

use super::super::super::data::models::{ObjectId, Shape, ShapeKind, Story, StoryKind, Tech};
use super::{Change, EditorState};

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

    pub fn add_tech(&mut self, tech: Tech, center: Pos2) -> ObjectId {
        let id = self.add_shape(ShapeKind::Tech, center);
        self.set_tech(id, tech);
        id
    }

    pub fn set_tech(&mut self, id: ObjectId, tech: Tech) {
        self.change(Some(Change::Chip(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.tech = Some(tech);
            }
        });
    }
}
