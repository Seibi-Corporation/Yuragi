use egui::{
    Align2, Painter, Pos2, Rect, Role, ScrollArea, Sense, Shape as Drawn, Stroke, Ui, WidgetInfo,
    pos2, vec2,
};

use super::super::super::super::data::models::Reading;
use super::super::super::super::data::services::{Player, Trace};
use super::super::names::chip_names::{short_reading, spoken_reading};
use super::super::names::editor_names::{shape_name, short_name};
use super::times_ruler::{TimesView, seconds};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::YuragiScroll;
use crate::core::widgets::YuragiText;

/// How each line of a circuit went, one under another.
pub struct TimesPanel;

impl TimesPanel {
    /// As tall as its lines, up to a part of the window.
    #[must_use]
    pub fn height(player: &Player, window: f32) -> f32 {
        let rows = f32::from(u16::try_from(player.traces().all.len()).unwrap_or(u16::MAX));
        // And the one of the ruler.
        let all = (rows + 1.0) * YuragiSizes::TIMES_ROW + YuragiSpacing::GAP_8 * 2.0;
        all.min(window * YuragiSizes::TIMES_MOST)
    }

    pub fn show(ui: &mut Ui, texts: &YuragiTexts, player: &Player) {
        let mut view = TimesView::of(ui.ctx(), player.now());
        ui.spacing_mut().item_spacing.y = 0.0;
        let size = vec2(ui.available_width(), YuragiSizes::TIMES_ROW);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        let [names, times] = parts(area);
        view.show(ui, texts, names, times);
        YuragiScroll::show(ScrollArea::vertical().auto_shrink(false), ui, |ui| {
            let top = ui.cursor().top();
            for trace in &player.traces().all {
                row(ui, texts, player, trace, view);
            }
            view.mark(ui, times.with_min_y(top).with_max_y(ui.cursor().top()));
        });
        view.keep(ui.ctx());
    }
}

/// The names at the left, and the time at the right.
fn parts(area: Rect) -> [Rect; 2] {
    let (names, times) = area.split_left_right_at_x(area.left() + YuragiSizes::TIMES_NAMES);
    [names, times]
}

fn row(ui: &mut Ui, texts: &YuragiTexts, player: &Player, trace: &Trace, view: TimesView) {
    let size = vec2(ui.available_width(), YuragiSizes::TIMES_ROW);
    let (area, response) = ui.allocate_exact_size(size, Sense::hover());
    let Some(shape) = player.diagram().shape(trace.id) else { return };
    let seen = trace.at(view.instant()).unwrap_or(Reading::Loose);
    let period = trace
        .period(view.instant())
        .map(|period| texts.chips_period(&seconds(period), &seconds(1.0 / period)));
    response.widget_info(|| {
        let words = spoken_reading(seen, texts);
        let words = texts.chips_reads(&shape_name(shape, texts), &words);
        let words = [Some(words), period.clone()].into_iter().flatten().collect::<Vec<_>>();
        WidgetInfo::labeled(Role::Label, true, words.join("\n"))
    });
    let [names, times] = parts(area);
    let mut label = ui.new_child(egui::UiBuilder::new().max_rect(names).layout(*ui.layout()));
    label.set_clip_rect(names.intersect(ui.clip_rect()));
    label.spacing_mut().item_spacing.y = 0.0;
    let high = YuragiTypography::LABEL.line + YuragiTypography::CAPTION.line;
    label.add_space((names.height() - high) / 2.0);
    let words = short_name(shape, texts);
    YuragiText::new(&words, YuragiTypography::LABEL).truncated().show(&mut label);
    // How often it goes up, or what it is now.
    let words = period.unwrap_or_else(|| short_reading(seen, trace.bits));
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(&words, YuragiTypography::CAPTION).color(muted).truncated().show(&mut label);
    let line = Stroke::new(YuragiBorders::THIN, YuragiColors::of(ui.ctx()).divider);
    ui.painter().hline(area.x_range(), area.bottom(), line);
    let painter = ui.painter().with_clip_rect(times.intersect(ui.clip_rect()));
    paint(&painter, trace, times.shrink2(vec2(0.0, YuragiSpacing::GAP_4)), view);
}

/// The line goes up and down with one bit. A number goes between two lines that
/// cross where it changes.
fn paint(painter: &Painter, trace: &Trace, area: Rect, view: TimesView) {
    let colors = YuragiColors::of(painter.ctx());
    let (start, now) = (view.start(), view.end());
    let place = |time: f64| view.place(time, area);
    let line = Stroke::new(YuragiCanvas::CONNECTOR, colors.selection);
    let mut before: Option<Pos2> = None;
    for (index, (time, reading)) in trace.changes.iter().enumerate() {
        let end = trace.changes.get(index + 1).map_or(now, |(time, _)| time.min(now));
        if end < start {
            continue;
        }
        if *time > now {
            break;
        }
        let (left, right) = (place(*time), place(end));
        let stretch = Rect::from_x_y_ranges(left..=right, area.y_range());
        match reading {
            Reading::Value(value) if trace.bits == 1 => {
                let y = if *value == 0 { area.bottom() } else { area.top() };
                let from = pos2(left, y);
                if let Some(before) = before {
                    painter.line_segment([before, from], line);
                }
                painter.line_segment([from, pos2(right, y)], line);
                before = Some(pos2(right, y));
            }
            Reading::Value(_) | Reading::Fight => {
                let color = if *reading == Reading::Fight { colors.error.text } else { line.color };
                number(
                    painter,
                    stretch,
                    short_reading(*reading, trace.bits),
                    Stroke::new(line.width, color),
                );
                before = None;
            }
            // Nobody speaks: a line in the middle, with dashes.
            Reading::Loose => {
                let ends = [stretch.left_center(), stretch.right_center()];
                let (dash, thin) = (YuragiSpacing::GAP_4, Stroke::new(line.width, colors.muted));
                painter.extend(Drawn::dashed_line(&ends, thin, dash, dash));
                before = None;
            }
        }
    }
}

fn number(painter: &Painter, area: Rect, words: String, line: Stroke) {
    let tip = YuragiSpacing::GAP_4.min(area.width() / 2.0);
    let (left, right) = (area.left() + tip, area.right() - tip);
    let points = vec![
        area.left_center(),
        pos2(left, area.top()),
        pos2(right, area.top()),
        area.right_center(),
        pos2(right, area.bottom()),
        pos2(left, area.bottom()),
    ];
    painter.add(Drawn::closed_line(points, line));
    let color = YuragiColors::of(painter.ctx()).text;
    let words = painter.layout_no_wrap(words, YuragiTypography::CAPTION.font(), color);
    if words.size().x + 2.0 * tip <= area.width() {
        let place = Align2::CENTER_CENTER.anchor_size(area.center(), words.size());
        painter.galley(place.min, words, color);
    }
}
