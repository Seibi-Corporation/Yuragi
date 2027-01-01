use egui::{Painter, Pos2, Rect, Sense, Shape as Drawing, Stroke, StrokeKind, Ui, vec2};

use super::super::super::super::data::services::{DEMO_SIZE, Prop, PropKind, demo};
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiTheme,
};

/// What a tool does, drawn while it is asked about.
pub struct DemoPainter;

impl DemoPainter {
    /// Plays it a few times and stays at the end. With less movement, only the
    /// end is seen.
    pub fn show(ui: &mut Ui, action: YuragiAction) {
        let id = ui.scope_id().with(action);
        let now = ui.input(|input| input.time);
        let last = id.with("last");
        let is_new = ui
            .data(|data| data.get_temp::<f64>(last))
            .is_none_or(|last| now - last > f64::from(YuragiMotion::REST));
        let since = ui.data_mut(|data| {
            data.insert_temp(last, now);
            if is_new {
                data.insert_temp(id, now);
            }
            data.get_temp(id).unwrap_or(now)
        });
        let whole = f64::from(YuragiMotion::DEMO + YuragiMotion::REST);
        let passed = now - since;
        let is_over = passed > whole * YuragiMotion::DEMO_TIMES;
        let time = if is_over || YuragiMotion::is_reduced(ui.ctx()) {
            1.0
        } else {
            ui.ctx().request_repaint();
            (passed.rem_euclid(whole) / f64::from(YuragiMotion::DEMO)) as f32
        };
        let size = vec2(DEMO_SIZE[0], DEMO_SIZE[1]);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        Self::paint(ui.painter(), area, action, time);
    }

    /// How it is at a moment, from 0 to 1.
    pub fn paint(painter: &Painter, area: Rect, action: YuragiAction, time: f32) {
        let Some(props) = demo(action, time) else { return };
        let theme = YuragiTheme::current(painter.ctx());
        let colors = YuragiColors::for_theme(theme);
        painter.rect_filled(area, YuragiRadius::CONTROL, colors.background);
        let painter = painter.with_clip_rect(area.intersect(painter.clip_rect()));
        let scale = area.width() / DEMO_SIZE[0];
        for one in props {
            let place = |at: Pos2| area.min + at.to_vec2() * scale;
            paint_prop(&painter, &one, [place(one.from), place(one.to)], scale);
        }
    }
}

fn paint_prop(painter: &Painter, one: &Prop, [from, to]: [Pos2; 2], scale: f32) {
    let mut painter = painter.clone();
    painter.multiply_opacity(one.opacity);
    let theme = YuragiTheme::current(painter.ctx());
    let (colors, own) = (YuragiColors::for_theme(theme), one.swatch.colors(theme));
    let rect = Rect::from_two_pos(from, to);
    let line = Stroke::new(YuragiCanvas::OUTLINE * scale, own.outline);
    let ink = Stroke::new(YuragiCanvas::OUTLINE * scale, colors.text);
    let radius = YuragiRadius::CONTROL * scale.min(1.0);
    match one.kind {
        PropKind::Rounded => {
            painter.rect(rect, radius, own.fill, line, StrokeKind::Inside);
        }
        PropKind::Square => {
            painter.rect(rect, 0.0, own.fill, line, StrokeKind::Inside);
        }
        PropKind::Frame => {
            painter.rect_stroke(rect, radius, ink, StrokeKind::Inside);
        }
        PropKind::Chosen => {
            let around = Stroke::new(YuragiBorders::THICK * scale, colors.selection);
            painter.rect_stroke(rect, radius, around, StrokeKind::Inside);
        }
        PropKind::Circle => {
            painter.circle(rect.center(), rect.width() / 2.0, own.fill, line);
        }
        PropKind::Line => {
            painter.line_segment([from, to], ink);
        }
        PropKind::Word => {
            let thick = Stroke::new(YuragiSizes::DEMO_WORD * scale, colors.text);
            painter.line_segment([from, to], thick);
        }
        PropKind::Arrow => {
            painter.line_segment([from, to], ink);
            let way = (to - from).normalized() * YuragiSizes::DEMO_TIP * scale;
            let side = way.rot90() / 2.0;
            let tip = vec![to, to - way + side, to - way - side];
            painter.add(Drawing::convex_polygon(tip, colors.text, Stroke::NONE));
        }
        PropKind::Triangle => {
            let tip = vec![rect.left_top(), rect.right_center(), rect.left_bottom()];
            painter.add(Drawing::convex_polygon(tip, own.outline, Stroke::NONE));
        }
        PropKind::Pointer => {
            let size = rect.size();
            let points = YuragiSizes::DEMO_POINTER.map(|[x, y]| from + vec2(x, y) * size);
            let edge = Stroke::new(YuragiBorders::THIN, colors.surface);
            painter.add(Drawing::convex_polygon(points[..3].to_vec(), colors.text, edge));
        }
    }
}
