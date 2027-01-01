//! The three buttons of a story while a diagram is used.

use egui::{CursorIcon, Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo};

use super::super::super::super::data::models::Shape;
use super::super::super::super::data::services::Player;
use super::super::cameras::darkroom::Darkroom;
use super::super::names::editor_names::shape_name;
use super::super::painters::story_painter::StoryPainter;
use super::super::painters::story_places::StoryPlaces;
use super::canvas::object_id;
use super::used::{StoryKey, Used};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiIcons, YuragiTheme};
use crate::core::widgets::{YuragiFade, YuragiIconView};

/// What the person did, and the button with the keyboard.
pub fn show(
    ui: &Ui,
    texts: &YuragiTexts,
    player: &Player,
    shape: &Shape,
    frame: Rect,
) -> (Option<Used>, Option<Response>) {
    let Some(telling) = player.telling(shape.id) else { return (None, None) };
    if Darkroom::is_here(ui.ctx()) {
        return (None, None);
    }
    let places = StoryPlaces::of(frame);
    let name = shape_name(shape, texts);
    let play = if telling.is_going() {
        (StoryKey::Play, YuragiIcons::PAUSE, texts.stories_pause(&name))
    } else {
        (StoryKey::Play, YuragiIcons::PLAY, texts.stories_play(&name))
    };
    let keys = [
        (StoryKey::Back, YuragiIcons::STEP_BACK, texts.stories_back(&name)),
        play,
        (StoryKey::Next, YuragiIcons::STEP, texts.stories_next(&name)),
    ];
    // What is seen is also told.
    if let Some(words) = StoryPainter::words(ui.ctx(), shape) {
        let line = ui.interact(places.line, object_id(shape.id).with("line"), Sense::hover());
        line.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
    }
    let colors = shape.swatch.colors(YuragiTheme::current(ui.ctx()));
    let (mut used, mut focused) = (None, None);
    for ((key, icon, words), place) in keys.into_iter().zip(places.buttons) {
        let id = object_id(shape.id).with(key);
        let response = ui.interact(place, id, Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &words));
        let fill = YuragiFade::color(&response, colors.fill, colors.outline, colors.text);
        let is_over = response.hovered();
        let ink = if is_over { colors.fill } else { colors.text };
        let line = Stroke::new(places.zoom, colors.outline);
        ui.painter().circle(place.center(), place.width() / 2.0, fill, line);
        YuragiIconView::paint(ui.painter(), icon, place.scale_from_center(0.5), ink);
        if is_over {
            ui.set_cursor_icon(CursorIcon::PointingHand);
        }
        if response.clicked() {
            used = Some(Used::Told(shape.id, key));
        } else if response.gained_focus() {
            used = used.or(Some(Used::Reached(shape.frame)));
        }
        if response.has_focus() {
            focused = Some(response);
        }
    }
    (used, focused)
}
