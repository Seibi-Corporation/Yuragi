use std::sync::Arc;

use egui::{Align2, Color32, FontId, Id, Painter, Rect, Shape as Drawing, Stroke, pos2};

use super::super::super::super::data::models::{Shape, Story};
use super::super::super::super::data::services::{Scene, scenes, story_place};
use super::super::cameras::darkroom::Darkroom;
use super::super::names::story_names::{line_words, story_name};
use super::scene_painter::ScenePainter;
use super::story_places::StoryPlaces;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiCanvas, YuragiIcons, YuragiMotion, YuragiTheme, YuragiTypography};
use crate::core::widgets::YuragiIconView;

/// The scenes of a story, that are made once.
type Told = Arc<(Story, Vec<Scene>)>;

/// Paints a story of computing at the step of its level.
pub struct StoryPainter;

impl StoryPainter {
    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect) {
        let Some(story) = &shape.story else { return };
        let places = StoryPlaces::of(frame);
        let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
        let told = Self::told(painter, shape, story);
        let steps = told.1.len().saturating_sub(1).max(1);
        let (index, part) = Self::place(painter, shape.level, steps);
        ScenePainter { painter, room: places.room, background: colors.fill }
            .paint(&told.1, index, part);

        let font = |font: FontId| FontId { size: font.size * places.zoom, ..font };
        if font(YuragiTypography::CAPTION.font()).size < YuragiCanvas::TEXT_VISIBLE {
            return;
        }
        let texts = YuragiTexts::of(painter.ctx());
        // Outside of the app there is nothing to press, and only the story goes.
        let is_used = !Darkroom::is_here(painter.ctx());
        if is_used {
            let name = places.name.left_center();
            let style = font(YuragiTypography::LABEL.font());
            let words = story_name(story.kind, texts);
            painter.text(name, Align2::LEFT_CENTER, words, style, colors.text);
            let count = texts.stories_count(&index.to_string(), &steps.to_string());
            let style = font(YuragiTypography::CAPTION.font());
            let end = places.name.right_center();
            painter.text(end, Align2::RIGHT_CENTER, count, style, colors.text);
        }
        // While it moves, it says what is coming.
        let now = if part > 0.0 { index + 1 } else { index };
        if let Some(scene) = told.1.get(now) {
            let words = line_words(&scene.line, story.kind, texts);
            line(painter, places.line, &words, font(YuragiTypography::BODY.font()), colors.text);
        }
        if !is_used {
            return;
        }
        let icons = [YuragiIcons::STEP_BACK, YuragiIcons::PLAY, YuragiIcons::STEP];
        let line = Stroke::new(places.zoom, colors.outline);
        for (icon, place) in icons.into_iter().zip(places.buttons) {
            // The one that is used is painted by who uses it.
            painter.add(Drawing::circle_stroke(place.center(), place.width() / 2.0, line));
            YuragiIconView::paint(painter, icon, place.scale_from_center(0.5), colors.text);
        }
    }

    /// Only the tokens in the middle of it, for a small sample.
    pub fn sample(painter: &Painter, shape: &Shape, room: Rect) {
        let Some(story) = &shape.story else { return };
        let told = Self::told(painter, shape, story);
        let background = shape.swatch.colors(YuragiTheme::current(painter.ctx())).fill;
        ScenePainter { painter, room, background }.paint(&told.1, told.1.len() / 2, 0.0);
    }

    /// Which step is seen, and how far the next one is. With less motion, it
    /// goes from step to step.
    fn place(painter: &Painter, level: f32, steps: usize) -> (usize, f32) {
        let (index, part) = story_place(level, steps);
        (index, if YuragiMotion::is_reduced(painter.ctx()) { 0.0 } else { part })
    }

    /// What happens now, for who hears it.
    pub fn words(ctx: &egui::Context, shape: &Shape) -> Option<String> {
        let story = shape.story.as_ref()?;
        let told = scenes(story);
        let (index, _) = story_place(shape.level, told.len().saturating_sub(1).max(1));
        Some(line_words(&told.get(index)?.line, story.kind, YuragiTexts::of(ctx)))
    }

    fn told(painter: &Painter, shape: &Shape, story: &Story) -> Told {
        let id = Id::unique(("yuragi_story", shape.id.0, story.kind));
        let kept = painter.ctx().data(|data| data.get_temp::<Told>(id));
        if let Some(kept) = kept.filter(|kept| kept.0 == *story) {
            return kept;
        }
        let new = Arc::new((story.clone(), scenes(story)));
        painter.ctx().data_mut(|data| data.insert_temp(id, Arc::clone(&new)));
        new
    }
}

/// What happens, in the middle and in as many rows as it needs.
fn line(painter: &Painter, place: Rect, words: &str, font: FontId, color: Color32) {
    let galley = painter.layout(words.to_owned(), font, color, place.width());
    let size = galley.size();
    let corner = pos2(place.center().x - size.x / 2.0, place.center().y - size.y / 2.0);
    painter.galley(corner, galley, color);
}
