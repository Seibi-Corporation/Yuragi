//! A shape at any moment: at rest, in an animation, or turning into another.

use egui::epaint::{TextShape, WHITE_UV};
use egui::{Align2, Color32, Mesh, Painter, Pos2, Rect, Shape as Drawing, Stroke, Vec2};

use super::super::super::super::data::models::{Pose, Shape, ShapeKind};
use super::super::super::super::data::services::Outline;
use super::super::super::state::{Camera, Moment, Stage};
use super::super::drawing::canvas_text::{lay_out, paint_text};
use super::super::written::math_painter::MathPainter;
use super::super::written::plan_painter::PlanPainter;
use super::chip_painter::ChipPainter;
use super::cube_painter::CubePainter;
use super::drawing_painter::{DrawingPainter, Look, mixed_fade};
use super::fading_shape::FadingShape;
use super::hand_painter::HandPainter;
use super::liquid_shape::LiquidShape;
use super::photo_painter::{PhotoPainter, fan};
use super::pin_painter::PinPainter;
use super::shape_painter::ShapePainter;
use super::story_painter::StoryPainter;
use super::tech_painter::TechPainter;
use super::texture_painter::TexturePainter;
use super::trick_painter::TrickPainter;
use crate::core::motion::SoftBody;
use crate::core::theme::{YuragiCanvas, YuragiSwatchColors, YuragiTheme};

pub fn paint_moving(
    painter: &Painter,
    shape: &Shape,
    camera: &Camera,
    stage: &Stage,
    has_words: bool,
) {
    let moment = stage.moment(shape.id);
    if let Some(Moment::Morph { was, done }) = moment
        && FadingShape::fades(was, shape)
    {
        FadingShape { painter, camera, stage }.paint(was, shape, done);
        return;
    }
    let frame = camera.rect_to_screen(stage.frame(shape));
    let zoom = camera.zoom();
    let mut painter = painter.clone();
    painter.multiply_opacity(stage.part_of(shape));
    let painter = &painter;
    match moment {
        None => paint_in(painter, shape, frame, zoom, has_words),
        Some(Moment::Soft(body, arm)) => {
            paint_soft(painter, shape, frame, zoom, (body, arm * zoom), has_words);
        }
        Some(Moment::Pose(pose)) => paint_pose(painter, shape, frame, zoom, pose),
        Some(Moment::Morph { was, done }) => {
            paint_morph(painter, was, shape, camera, done);
        }
        Some(Moment::Split { from, done }) => {
            let from = camera.rect_to_screen(from);
            let here =
                Rect::from_center_size(from.center().lerp(frame.center(), done), frame.size());
            let grown = here.scale_from_center(egui::lerp(
                YuragiCanvas::LIQUID_DROP..=1.0,
                done.clamp(0.0, 1.0),
            ));
            LiquidShape { shape, zoom }.paint(painter, from, grown);
            if done > 0.5 {
                paint_text(painter, shape, grown, zoom);
            }
        }
    }
}

/// A shape that is not in the diagram any more, on its way out.
pub fn paint_leaving(painter: &Painter, shape: &Shape, camera: &Camera, pose: Pose) {
    paint_pose(painter, shape, camera.rect_to_screen(shape.frame), camera.zoom(), pose);
}

/// A shape in a frame of the screen.
pub fn paint_in(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32, has_words: bool) {
    let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
    let outline = YuragiCanvas::OUTLINE * zoom.max(0.5);
    PhotoPainter::paint(painter, shape, frame, zoom);
    DrawingPainter::paint(painter, shape, frame, zoom);
    let colors = look(shape, colors);
    if TexturePainter::covers(shape) && shape.drawing.is_none() {
        // Its color goes under, for the ones that let it be seen.
        let under = Outline::of(shape.kind, frame, zoom);
        painter.add(fan(under.points(), Mesh::default(), |_| (WHITE_UV, colors.fill)));
        TexturePainter::paint(painter, shape, frame, zoom);
        CubePainter::arm(painter, shape, frame);
    }
    let colors = uncovered(shape, colors);
    HandPainter { seed: shape.id.0, zoom }.over(painter, || {
        ShapePainter::paint(painter, shape.kind, frame, colors, outline, zoom, shape.level);
        PlanPainter::paint(painter, shape, frame, zoom);
    });
    ChipPainter::paint(painter, shape, frame, zoom);
    PinPainter::paint(painter, shape, frame, zoom);
    StoryPainter::paint(painter, shape, frame);
    TechPainter::paint(painter, shape, frame);
    if has_words {
        paint_text(painter, shape, frame, zoom);
    }
}

/// Out of shape by a movement. The words stay straight, to be read.
fn paint_soft(
    painter: &Painter,
    shape: &Shape,
    frame: Rect,
    zoom: f32,
    (body, arm): (SoftBody, Vec2),
    has_words: bool,
) {
    // All that is carried bends around the same middle.
    let center = frame.center() + arm;
    let bent = center + body.moved(-arm);
    let words = Rect::from_center_size(bent, frame.size());
    if shape.drawing.is_some() {
        let look = Look::of(shape, painter, zoom);
        let bend = |place: Pos2| center + body.moved(place - center);
        DrawingPainter::paint_with(painter, shape, frame, look, bend);
        if has_words {
            paint_text(painter, shape, words, zoom);
        }
        return;
    }
    if !Outline::is_whole(shape.kind) {
        // A part has knobs and lids inside, which cannot lean.
        let here = Rect::from_center_size(bent, frame.size() * body.scale());
        paint_in(painter, shape, here, zoom, has_words);
        return;
    }
    let colors = look(shape, shape.swatch.colors(YuragiTheme::current(painter.ctx())));
    let stroke = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5), colors.outline);
    let rest = Outline::of(shape.kind, frame, zoom);
    let outline = rest.each(|point| center + body.moved(point - center));
    PhotoPainter::paint_in(painter, shape, frame, &rest, &outline, 1.0);
    covered(painter, shape, frame, zoom, (&rest, &outline), colors);
    paint_outline(painter, &outline, uncovered(shape, colors).fill, stroke);
    if has_words {
        paint_text(painter, shape, words, zoom);
    }
}

/// A shape in a pose. `frame` is where it rests, in the screen.
pub fn paint_pose(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32, pose: Pose) {
    let mut painter = painter.clone();
    painter.multiply_opacity(pose.opacity);
    let size = frame.size() * pose.scale;
    let center = frame.center() + pose.offset * frame.size();
    let moved = Rect::from_center_size(center, size);
    if let Some(trick) = pose.trick {
        let zoom = zoom * pose.scale.min_elem();
        TrickPainter { painter: &painter, shape, frame: moved, zoom }.paint(trick);
        return;
    }
    // The legs of a part do not turn: they would let go of their lines.
    if pose.turn.abs() < f32::EPSILON || shape.chip.is_some() {
        paint_in(&painter, shape, moved, zoom * pose.scale.min_elem(), true);
        return;
    }
    let colors = look(shape, shape.swatch.colors(YuragiTheme::current(painter.ctx())));
    let stroke = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5), colors.outline);
    if shape.drawing.is_some() {
        let turn = egui::emath::Rot2::from_angle(pose.turn);
        let look = Look::of(shape, &painter, zoom);
        let turned = |place: Pos2| center + turn * (place - center);
        DrawingPainter::paint_with(&painter, shape, moved, look, turned);
    } else if shape.kind != ShapeKind::Text {
        let rest = Outline::of(shape.kind, moved, zoom);
        let outline = rest.turned(center, pose.turn);
        PhotoPainter::paint_in(&painter, shape, moved, &rest, &outline, 1.0);
        covered(&painter, shape, moved, zoom, (&rest, &outline), colors);
        paint_outline(&painter, &outline, uncovered(shape, colors).fill, stroke);
    }
    if !shape.text.is_empty() {
        let galley = lay_out(&painter, shape, &shape.text, zoom);
        // The words turn around the middle of the shape, as if printed on it.
        let corner = Align2::CENTER_CENTER.anchor_size(Pos2::ZERO, galley.size()).min;
        let corner = Vec2::new(0.0, corner.y);
        let place = center + egui::emath::Rot2::from_angle(pose.turn) * corner;
        painter.add(TextShape::new(place, galley, colors.text).with_angle(pose.turn));
    }
}

/// Over a texture, only the line is left to paint.
pub fn uncovered(shape: &Shape, colors: YuragiSwatchColors) -> YuragiSwatchColors {
    let fill = if TexturePainter::covers(shape) { Color32::TRANSPARENT } else { colors.fill };
    YuragiSwatchColors { fill, ..colors }
}

/// The colors under a photo: nothing fills it, and only a figure has a line.
pub fn look(shape: &Shape, colors: YuragiSwatchColors) -> YuragiSwatchColors {
    let is_bare = shape.tech.as_ref().is_some_and(|tech| !tech.has_card);
    if shape.cube.is_some() || is_bare {
        // Its texture, or its own drawing, is all there is.
        let nothing = Color32::TRANSPARENT;
        return YuragiSwatchColors { fill: nothing, outline: nothing, ..colors };
    }
    if shape.picture.is_none() {
        return colors;
    }
    let has_line = shape.kind != ShapeKind::Picture;
    let outline = if has_line { colors.outline } else { Color32::TRANSPARENT };
    YuragiSwatchColors { fill: Color32::TRANSPARENT, outline, ..colors }
}

fn paint_morph(painter: &Painter, was: &Shape, now: &Shape, camera: &Camera, done: f32) {
    let old = Look::of(was, painter, camera.zoom());
    let new = Look::of(now, painter, camera.zoom());
    // A curve can go past the end; the colors cannot.
    let part = done.clamp(0.0, 1.0);
    let mix = |from: Color32, to: Color32| from.lerp_to_gamma(to, part);
    let clear = |shape: &Shape, color| {
        if shape.picture.is_some() { Color32::TRANSPARENT } else { color }
    };
    let fill = mix(clear(was, old.fill), clear(now, new.fill));
    let line = Stroke::new(
        egui::lerp(old.line.width..=new.line.width, part),
        mix(old.line.color, new.line.color),
    );
    let zoom = camera.zoom();
    let frames = [was.frame, now.frame].map(|frame| camera.rect_to_screen(frame));
    let [one, two] = [(was, old, frames[0]), (now, new, frames[1])].map(|(shape, look, frame)| {
        shape.drawing.as_ref().and_then(|one| MathPainter::of(painter, one, frame, look))
    });
    if let (Some(was), Some(now)) = (one, two) {
        was.become_other(&now, done);
        return;
    }
    let like = was.drawing.as_ref().zip(now.drawing.as_ref());
    if let Some(drawing) = like.and_then(|(was, now)| was.toward(now, done)) {
        // Point by point, with its holes.
        let shape = Shape { drawing: Some(drawing), ..now.clone() };
        let frame = frames[0].lerp_towards(&frames[1], done);
        let look = Look { fill, line, fade: mixed_fade(old, new, part) };
        DrawingPainter::paint_with(painter, &shape, frame, look, |place| place);
        paint_text(painter, now, frame, zoom);
        return;
    }
    let ends = [Outline::of_shape(was, frames[0], zoom), Outline::of_shape(now, frames[1], zoom)];
    let outline = ends[0].toward(&ends[1], done);
    painter.add(fan(outline.points(), Mesh::default(), |_| (WHITE_UV, fill)));
    for (index, shape, opacity) in [(0, was, 1.0 - part), (1, now, part)] {
        // The new texture comes over the old one, so nothing is seen through.
        let is_kept = was.texture == now.texture || (index == 0 && now.texture.is_some());
        let mut painter = painter.clone();
        painter.multiply_opacity(if is_kept { 1.0 } else { opacity });
        TexturePainter::paint_in(&painter, shape, frames[index], zoom, &ends[index], &outline);
    }
    paint_outline(painter, &outline, Color32::TRANSPARENT, line);
    for (index, shape, opacity) in [(0, was, 1.0 - part), (1, now, part)] {
        // The same photo in another figure does not fade.
        let is_same = was.picture == now.picture;
        let opacity = if is_same { f32::from(index == 1) } else { opacity };
        PhotoPainter::paint_in(painter, shape, frames[index], &ends[index], &outline, opacity);
    }
    // The old words leave before the new ones come.
    let here =
        Rect::from_center_size(frames[0].center().lerp(frames[1].center(), done), frames[1].size());
    let (shape, opacity) = match part {
        _ if was.text == now.text => (now, 1.0),
        part if part < 0.5 => (was, 1.0 - 2.0 * part),
        part => (now, 2.0 * part - 1.0),
    };
    let mut painter = painter.clone();
    painter.multiply_opacity(opacity);
    paint_text(&painter, shape, here, zoom);
}

/// A texture out of shape, with its color under it.
fn covered(
    painter: &Painter,
    shape: &Shape,
    frame: Rect,
    zoom: f32,
    (rest, now): (&Outline, &Outline),
    colors: YuragiSwatchColors,
) {
    if TexturePainter::covers(shape) {
        painter.add(fan(now.points(), Mesh::default(), |_| (WHITE_UV, colors.fill)));
        TexturePainter::paint_in(painter, shape, frame, zoom, rest, now);
    }
}

fn paint_outline(painter: &Painter, outline: &Outline, fill: Color32, stroke: Stroke) {
    painter.add(fan(outline.points(), Mesh::default(), |_| (WHITE_UV, fill)));
    painter.add(Drawing::closed_line(outline.points().to_vec(), stroke));
}
