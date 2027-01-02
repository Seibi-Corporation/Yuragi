use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Shape as Drawing, Stroke, StrokeKind, pos2, vec2,
};

use super::super::super::super::data::models::{Plan, Shape, Task};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiHand, YuragiSwatch, YuragiTheme, YuragiTypography,
};

/// Paints a plan up to the day of its level: the names at the left, and the
/// days of each task at the right.
pub struct PlanPainter<'a> {
    painter: &'a Painter,
    plan: &'a Plan,
    zoom: f32,
    /// Where the days are.
    days: Rect,
    /// How high a row is, and how wide a day.
    row: f32,
    day: f32,
    line: Color32,
    text: Color32,
    /// The color of a bar that is not done.
    faint: Color32,
}

impl PlanPainter<'_> {
    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) {
        let Some(plan) = &shape.plan else { return };
        let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
        let head = YuragiCanvas::PLAN_HEAD * zoom;
        let edge = YuragiCanvas::PLAN_EDGE * zoom;
        let left = frame.left() + frame.width() * YuragiCanvas::PLAN_NAMES;
        let days = Rect::from_min_max(
            pos2(left, frame.top() + head),
            frame.right_bottom() - vec2(2.0 * edge, edge),
        );
        if plan.tasks.is_empty() || !days.is_positive() {
            return;
        }
        let one = PlanPainter {
            painter,
            plan,
            zoom,
            days,
            row: days.height() / plan.tasks.len() as f32,
            day: days.width() / plan.days() as f32,
            line: colors.outline,
            text: colors.text,
            faint: colors.fill.lerp_to_gamma(colors.outline, YuragiCanvas::PLAN_FAINT),
        };
        one.head(frame);
        one.names(frame.left() + edge);
        one.bars(shape.level / Shape::FULL);
    }

    /// The days that are written above, never one over another.
    fn head(&self, frame: Rect) {
        let step = STEPS
            .into_iter()
            .find(|step| *step as f32 * self.day >= YuragiCanvas::PLAN_TICK * self.zoom);
        let step = step.unwrap_or(STEPS[STEPS.len() - 1]);
        let font = self.font(1.0);
        let y = f32::midpoint(frame.top(), self.days.top());
        let quiet = Stroke::new(self.zoom, self.faint);
        for day in (0..self.plan.days()).step_by(step as usize) {
            let x = self.days.left() + day as f32 * self.day;
            self.painter.vline(x, self.days.y_range(), quiet);
            if font.size >= YuragiCanvas::TEXT_VISIBLE {
                let place = pos2(x + YuragiCanvas::TEXT_LEAST_ROOM * self.zoom, y);
                let words = (day + 1).to_string();
                self.painter.text(place, Align2::LEFT_CENTER, words, font.clone(), self.text);
            }
        }
        if font.size >= YuragiCanvas::TEXT_VISIBLE {
            let words =
                YuragiTexts::of(self.painter.ctx()).plans_days(&self.plan.days().to_string());
            let place = pos2(frame.left() + YuragiCanvas::PLAN_EDGE * self.zoom, y);
            self.name(&words, place, font);
        }
        self.painter.hline(frame.x_range(), self.days.top(), Stroke::new(self.zoom, self.line));
    }

    /// As large as the row lets it be.
    fn font(&self, part: f32) -> FontId {
        let mut font = YuragiHand::font(self.painter.ctx(), YuragiTypography::LABEL.font());
        font.size = (font.size * self.zoom).min(self.row * YuragiCanvas::PLAN_BAR) * part;
        font
    }

    fn name(&self, words: &str, place: Pos2, font: FontId) {
        let mut job = LayoutJob::simple_singleline(words.to_owned(), font, self.text);
        let room = self.days.left() - place.x - YuragiCanvas::PLAN_EDGE * self.zoom;
        job.wrap = TextWrapping::truncate_at_width(room.max(0.0));
        let words = self.painter.layout_job(job);
        self.painter.galley(place - vec2(0.0, words.size().y / 2.0), words, self.text);
    }

    fn names(&self, left: f32) {
        let font = self.font(1.0);
        if font.size < YuragiCanvas::TEXT_VISIBLE {
            return;
        }
        for (index, task) in self.plan.tasks.iter().enumerate() {
            self.name(&task.name, pos2(left, self.middle(index)), font.clone());
        }
    }

    fn middle(&self, index: usize) -> f32 {
        self.days.top() + (index as f32 + 0.5) * self.row
    }

    fn bar(&self, index: usize, start: u32, task: &Task) -> Rect {
        let x = self.days.left() + start as f32 * self.day;
        let size = vec2(f32::from(task.days) * self.day, self.row * YuragiCanvas::PLAN_BAR);
        let bar = Rect::from_min_size(pos2(x, self.middle(index) - size.y / 2.0), size);
        // A moment goes around its day.
        if task.days == 0 { bar.expand2(vec2(size.y / 2.0, 0.0)) } else { bar }
    }

    fn bars(&self, part: f32) {
        let now = egui::lerp(self.days.x_range(), part.clamp(0.0, 1.0));
        let is_whole = part >= 1.0;
        // What comes later is not seen yet. A moment goes a little over its day.
        let room = self.painter.clip_rect();
        let seen = if is_whole { room } else { room.with_max_x(room.right().min(now)) };
        let painter = self.painter.with_clip_rect(seen);
        let (starts, urgent) = (self.plan.starts(), self.plan.urgent());
        let all: Vec<_> = self.plan.tasks.iter().zip(starts).enumerate().collect();
        let bars: Vec<_> =
            all.iter().map(|(index, (task, start))| self.bar(*index, *start, task)).collect();
        for (index, (task, _)) in &all {
            if let Some(from) = task.after.and_then(|after| bars.get(after)) {
                self.arrow(&painter, *from, bars[*index]);
            }
        }
        for (index, (task, _)) in &all {
            let is_urgent = self.plan.is_marked && urgent[*index];
            self.task(&painter, task, bars[*index], is_urgent);
        }
        if !is_whole && part > 0.0 {
            let line = Stroke::new(YuragiCanvas::OUTLINE * self.zoom, self.text);
            self.painter.vline(now, self.days.y_range(), line);
        }
    }

    fn task(&self, painter: &Painter, task: &Task, bar: Rect, is_urgent: bool) {
        let theme = YuragiTheme::current(painter.ctx());
        // Its line is also thicker: not everybody sees the color.
        let (wide, color) = if is_urgent {
            (YuragiCanvas::PLAN_URGENT, self.urgent_color(theme))
        } else {
            (YuragiCanvas::OUTLINE, self.line)
        };
        let stroke = Stroke::new(wide * self.zoom, color);
        if task.days == 0 {
            let side = bar.height() / 2.0;
            let center = bar.center();
            let corners = [vec2(0.0, -side), vec2(side, 0.0), vec2(0.0, side), vec2(-side, 0.0)];
            let corners = corners.map(|by| center + by).to_vec();
            let fill = if task.done >= Plan::DONE { self.line } else { self.faint };
            painter.add(Drawing::convex_polygon(corners, fill, stroke));
            return;
        }
        let round = bar.height() * YuragiCanvas::PLAN_ROUND;
        painter.rect_filled(bar, round, self.faint);
        if task.done > 0 {
            let part = f32::from(task.done) / f32::from(Plan::DONE);
            let done = bar.with_max_x(egui::lerp(bar.x_range(), part));
            painter
                .with_clip_rect(done.intersect(painter.clip_rect()))
                .rect_filled(bar, round, self.line);
        }
        painter.rect_stroke(bar, round, stroke, StrokeKind::Inside);
    }

    /// The one of an error, or the one of the words when it is not seen well.
    fn urgent_color(&self, theme: YuragiTheme) -> Color32 {
        let wanted = YuragiSwatch::Vermilion.colors(theme).outline;
        let is_seen = YuragiColors::contrast(wanted, self.faint) >= YuragiCanvas::PLAN_SEEN;
        if is_seen { wanted } else { self.text }
    }

    /// From the end of a task to the beginning of the next one.
    fn arrow(&self, painter: &Painter, from: Rect, to: Rect) {
        let stroke = Stroke::new(YuragiCanvas::OUTLINE * self.zoom, self.text);
        let (is_down, size) = (to.center().y > from.center().y, YuragiCanvas::PLAN_TIP * self.zoom);
        let x = from.right() - size;
        let y = if is_down { from.bottom() } else { from.top() };
        let end = pos2(to.left(), to.center().y);
        let corner = pos2(x.min(end.x - size), end.y);
        painter.line(vec![pos2(corner.x, y), corner, end], stroke);
        let wing = size / 2.0;
        let tip = vec![end, end + vec2(-wing, -wing), end + vec2(-wing, wing)];
        painter.add(Drawing::convex_polygon(tip, self.text, Stroke::NONE));
    }
}

/// From which ones the days are written: weeks and months are easy to count.
const STEPS: [u32; 9] = [1, 2, 5, 7, 14, 28, 56, 112, 364];
