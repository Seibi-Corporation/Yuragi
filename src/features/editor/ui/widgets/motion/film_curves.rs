use egui::{
    CursorIcon, EventFilter, Id, Key, Rect, Response, Role, Sense, Shape as Drawn, Stroke, Ui,
    Vec2, WidgetInfo, pos2, vec2,
};

use super::super::super::super::data::models::{
    FilmGrip, FilmLine, FilmPiece, FilmPoint, FilmProperty, ObjectId,
};
use super::super::super::state::EditorState;
use super::super::names::editor_names::swatch_name;
use super::film_panel::clock;
use super::film_ruler::{FilmRuler, steps};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiSwatch, YuragiTheme,
};
use crate::core::widgets::YuragiFocusRing;

/// The way of a value under the track of its object: its line and its points.
pub struct FilmCurves<'a> {
    pub ruler: FilmRuler,
    pub object: ObjectId,
    pub name: &'a str,
}

/// How far apart the line is measured.
const SAMPLE: f32 = 2.0;

impl FilmCurves<'_> {
    pub fn show(
        &self,
        ui: &Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        line: &FilmLine,
        row: Rect,
    ) {
        let property = line.property;
        let area = Rect::from_x_y_ranges(self.ruler.area.x_range(), row.y_range());
        let id = Id::unique(("yuragi_film_line", self.object, property));
        let back = ui.interact(area, id, Sense::click() - Sense::FOCUSABLE);
        // As it was when a drag began, or it would run away from the pointer.
        let before = state.film_before().track(self.object);
        let before = before.and_then(|track| track.line(property)).unwrap_or(line);
        let scale = Scale::of(before, row);
        self.paint(ui, state, line, &scale);
        for point in &line.points {
            self.point(ui, texts, state, line, (*point, scale));
        }
        if back.double_clicked()
            && let Some(place) = back.interact_pointer_pos()
        {
            let time = self.ruler.time(place.x);
            state.set_film_value(self.object, property, time, line.value(time));
        }
    }

    fn paint(&self, ui: &Ui, state: &EditorState, line: &FilmLine, scale: &Scale) {
        let colors = YuragiColors::of(ui.ctx());
        let area = self.ruler.area;
        if line.property == FilmProperty::Color {
            // A band with the color of each moment.
            let theme = state.diagram().background.color.theme(YuragiTheme::current(ui.ctx()));
            let mut x = area.left();
            let film = state.diagram().film();
            while x < area.right() {
                if let Some(tint) = film.tint(self.object, self.ruler.time(x)) {
                    let [from, to] = [tint.from, tint.to].map(|one| one.colors(theme));
                    let fill = from.fill.lerp_to_gamma(to.fill, tint.done);
                    let half = YuragiSizes::FILM_EDGE;
                    let band = Rect::from_x_y_ranges(
                        x..=(x + SAMPLE).min(area.right()),
                        (scale.middle - half)..=(scale.middle + half),
                    );
                    ui.painter().rect_filled(band, 0.0, fill);
                }
                x += SAMPLE;
            }
            return;
        }
        let count = (area.width() / SAMPLE).ceil() as u16;
        let points = (0..=count).map(|index| {
            let x = (area.left() + f32::from(index) * SAMPLE).min(area.right());
            pos2(x, scale.y(line.value(self.ruler.time(x))))
        });
        let stroke = Stroke::new(YuragiCanvas::CONNECTOR, colors.text);
        ui.painter().add(Drawn::line(points.collect(), stroke));
    }

    fn point(
        &self,
        ui: &Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        line: &FilmLine,
        (point, scale): (FilmPoint, Scale),
    ) {
        let colors = YuragiColors::of(ui.ctx());
        let property = line.property;
        let y = if property == FilmProperty::Color { scale.middle } else { scale.y(point.value) };
        let place = pos2(self.ruler.x(point.time), y);
        let piece = FilmPiece::Point(self.object, property, point.id);
        let hit = Rect::from_center_size(place, Vec2::splat(YuragiSizes::FILM_ZOOM));
        let id = Id::unique(("yuragi_film", piece));
        let response = ui.interact(hit, id, Sense::click_and_drag());
        let is_selected = state.reel.selected == Some(piece);
        response.widget_info(|| {
            let words = texts.motion_film_point(
                property_name(property, texts),
                self.name,
                &written(property, point.value, texts),
                &clock(point.time),
            );
            WidgetInfo::selected(Role::Button, true, is_selected, words)
        });
        let fill = match property {
            FilmProperty::Color => {
                let theme = YuragiTheme::current(ui.ctx());
                swatch_of(point.value).colors(theme).fill
            }
            _ if is_selected => colors.selection,
            _ => colors.surface,
        };
        let line = if is_selected { colors.selection } else { colors.text };
        let radius = YuragiSizes::FILM_HANDLE / 2.0;
        let radius = if response.hovered() { radius + 1.0 } else { radius };
        if self.ruler.area.expand(1.0).x_range().contains(place.x) {
            let line = Stroke::new(YuragiCanvas::CONNECTOR, line);
            ui.painter().circle(place, radius, fill, line);
        }
        self.answer(ui, &response, piece, (point, scale), state);
        YuragiFocusRing::show_over_drawing(ui, &response, YuragiRadius::CONTROL, colors.surface);
    }

    fn answer(
        &self,
        ui: &Ui,
        response: &Response,
        piece: FilmPiece,
        (point, scale): (FilmPoint, Scale),
        state: &mut EditorState,
    ) {
        let FilmPiece::Point(_, property, _) = piece else { return };
        if response.hovered() || response.dragged() {
            ui.set_cursor_icon(CursorIcon::Grab);
        }
        if response.clicked() || response.gained_focus() {
            state.select_piece(Some(piece));
            state.reveal_moment(point.time);
        }
        let start = ui.input(|input| input.pointer.press_origin());
        if response.drag_started() {
            state.select_piece(Some(piece));
            state.take_piece(piece, FilmGrip::Whole);
        }
        if response.dragged()
            && let (Some(start), Some(now)) = (start, response.interact_pointer_pos())
        {
            let second = self.ruler.scale();
            let is_free = ui.input(|input| input.modifiers.alt);
            let near = if is_free { 0.0 } else { YuragiSizes::FILM_EDGE / second };
            state.carry_piece((now.x - start.x) / second, near);
            // A small tremble of the hand does not change the value.
            let up = now.y - start.y;
            if up.abs() > YuragiSpacing::GAP_4 {
                let line = state.film_before().track(self.object);
                let line = line.and_then(|track| track.line(property));
                let was = line.and_then(|line| line.point(point.id)).unwrap_or(&point).value;
                state.change_point(piece, |point| point.value = scale.value(scale.y(was) + up));
            }
        }
        if response.has_focus() {
            keys(ui, response, piece, point, state);
        }
    }
}

/// The arrows to the sides take a point along, and up and down change its value.
fn keys(ui: &Ui, response: &Response, piece: FilmPiece, point: FilmPoint, state: &mut EditorState) {
    let filter =
        EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
    if let Some(by) = steps(ui) {
        state.nudge_piece(piece, FilmGrip::Whole, by);
        state.reveal_moment(point.time + by);
    }
    let (up, down, is_far) = ui.input(|input| {
        let pressed = |key| input.key_pressed(key);
        (pressed(Key::ArrowUp), pressed(Key::ArrowDown), input.modifiers.shift)
    });
    let is_color = matches!(piece, FilmPiece::Point(_, FilmProperty::Color, _));
    let step = if is_far && !is_color { YuragiMotion::FILM_STRIDE } else { 1.0 };
    if up != down {
        // Up is less when what grows is how far down it is.
        let is_down = matches!(piece, FilmPiece::Point(_, FilmProperty::Y, _));
        let by = if up == is_down { -step } else { step };
        state.change_point(piece, |point| point.value += by);
    }
    let remove = ui.input_mut(|input| {
        let none = egui::Modifiers::NONE;
        input.consume_key(none, Key::Delete) || input.consume_key(none, Key::Backspace)
    });
    if remove {
        state.remove_piece(piece);
    }
}

/// Where each value is in its row.
#[derive(Debug, Clone, Copy)]
struct Scale {
    least: f32,
    most: f32,
    top: f32,
    bottom: f32,
    middle: f32,
}

impl Scale {
    fn of(line: &FilmLine, row: Rect) -> Self {
        let values = line.points.iter().map(|point| point.value);
        let rest = line.property.rest();
        let (least, most) =
            values.fold((rest, rest), |(least, most), value| (least.min(value), most.max(value)));
        // One value alone goes in the middle, with some room to be moved.
        let spare = if most - least < 1.0 { STEPS_AROUND } else { 0.0 };
        let area = row.shrink2(vec2(0.0, YuragiSpacing::GAP_16));
        // What goes down in the canvas goes down here too.
        let (top, bottom) = if line.property == FilmProperty::Y {
            (area.bottom(), area.top())
        } else {
            (area.top(), area.bottom())
        };
        Self { least: least - spare, most: most + spare, top, bottom, middle: area.center().y }
    }

    fn y(&self, value: f32) -> f32 {
        egui::remap(value, self.least..=self.most, self.bottom..=self.top)
    }

    fn value(&self, y: f32) -> f32 {
        egui::remap(y, self.bottom..=self.top, self.least..=self.most).round()
    }
}

/// The room around a value that is alone.
const STEPS_AROUND: f32 = YuragiCanvas::LEVEL_FULL / 2.0;

pub const fn property_name(property: FilmProperty, texts: &YuragiTexts) -> &'static str {
    match property {
        FilmProperty::Opacity => texts.motion_film_opacity,
        FilmProperty::Size => texts.motion_film_size,
        FilmProperty::X => texts.motion_film_x,
        FilmProperty::Y => texts.motion_film_y,
        FilmProperty::Turn => texts.motion_film_turn,
        FilmProperty::Color => texts.motion_film_color,
    }
}

pub fn swatch_of(value: f32) -> YuragiSwatch {
    YuragiSwatch::ALL.get(value.round() as usize).copied().unwrap_or_default()
}

fn written(property: FilmProperty, value: f32, texts: &YuragiTexts) -> String {
    if property == FilmProperty::Color {
        swatch_name(swatch_of(value), texts).to_owned()
    } else {
        value.round().to_string()
    }
}
