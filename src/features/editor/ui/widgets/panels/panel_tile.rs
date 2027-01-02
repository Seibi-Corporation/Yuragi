use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2,
    vec2,
};

use super::super::super::super::data::models::{
    Chip, Cube, Diagram, Shape, ShapeKind, Story, StoryKind, Tech, Widget,
};
use super::super::super::super::data::services::STORY_SIZE;
use super::super::drawing::canvas_overlay::picture;
use super::super::drawing::cube_canvas::sample;
use super::super::painters::chip_painter::ChipPainter;
use super::super::painters::moving_shape::paint_in;
use super::super::painters::shape_painter::ShapePainter;
use super::super::painters::story_painter::StoryPainter;
use super::super::painters::tech_painter::TechPainter;
use super::super::painters::thing_painter::ThingLook;
use crate::core::theme::{
    YuragiBackdrop, YuragiBorders, YuragiCanvas, YuragiColors, YuragiDress, YuragiIcon,
    YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiSwatch, YuragiTheme,
    YuragiTypography,
};
use crate::core::widgets::{
    YuragiFade, YuragiFocusRing, YuragiIconButton, YuragiIconView, YuragiSpot, YuragiTooltip,
};

/// Something of the panel: a small drawing over its name.
pub struct PanelTile;

impl PanelTile {
    /// Several of them: one under the other, or in rows when there is room.
    pub fn grid<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        if columns(ui.available_width()) < 2.0 {
            return content(ui);
        }
        let rows = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(YuragiSpacing::GAP_4);
            content(ui)
        };
        ui.horizontal_wrapped(rows).inner
    }

    /// Something that opens a window.
    pub fn icon(ui: &mut Ui, icon: YuragiIcon, name: &str) -> Response {
        let (response, room) = frame(ui, name);
        let place = Vec2::splat(YuragiSizes::ICON_LARGE);
        let place = Align2::CENTER_CENTER.anchor_size(room.center(), place);
        YuragiIconView::paint(ui.painter(), icon, place, YuragiColors::of(ui.ctx()).text);
        response
    }

    pub fn shape(ui: &mut Ui, kind: ShapeKind, name: &str) -> Response {
        let (response, room) = frame(ui, name);
        let sample = Rect::from_center_size(room.center(), YuragiSizes::SHAPE_SAMPLE.into());
        if kind == ShapeKind::Text {
            let font = YuragiTypography::TITLE_2.font();
            let letter = name.chars().next().unwrap_or_default();
            let color = YuragiColors::of(ui.ctx()).text;
            ui.painter().text(sample.center(), Align2::CENTER_CENTER, letter, font, color);
        } else {
            // The narrow ones keep their proportions.
            let own = kind.size();
            let fits = (sample.size() / own).min_elem();
            let is_narrow = own.x <= own.y;
            let place = if is_narrow { own * fits } else { sample.size() };
            let sample = Rect::from_center_size(room.center(), place);
            let paper = YuragiSwatch::Paper.colors(YuragiTheme::current(ui.ctx()));
            let zoom = fits.min(1.0);
            // Half full, to show what each part does.
            let level = YuragiCanvas::LEVEL_FULL / 2.0;
            let level = if kind == ShapeKind::Switch { 2.0 * level } else { level };
            let outline = YuragiCanvas::OUTLINE;
            ShapePainter::paint(ui.painter(), kind, sample, paper, outline, zoom, level);
            if kind.has_sections() {
                // Its parts, without words.
                let line = egui::Stroke::new(outline, paper.outline);
                let band = sample.with_max_y(egui::lerp(sample.y_range(), SECTIONS[0]));
                if kind == ShapeKind::Table {
                    ui.painter().rect_filled(band, 0.0, paper.text);
                }
                for part in SECTIONS.into_iter().take(if kind == ShapeKind::Table { 1 } else { 2 })
                {
                    let y = egui::lerp(sample.y_range(), part);
                    ui.painter().hline(sample.x_range(), y, line);
                }
            }
        }
        response
    }

    /// A part that works with signals, drawn as it is.
    pub fn chip(ui: &mut Ui, chip: Chip, name: &str) -> Response {
        let (response, room) = frame(ui, name);
        let size = chip.size();
        let room = room.shrink(YuragiSpacing::GAP_4);
        let zoom = (room.width() / size.x).min(room.height() / size.y);
        let place = Rect::from_center_size(room.center(), size * zoom);
        let mut shape = Shape::sample(ShapeKind::Chip, place, YuragiSwatch::Paper);
        shape.chip = Some(chip);
        shape.pins = chip.pins();
        ChipPainter::paint(ui.painter(), &shape, place, zoom);
        response
    }

    /// A circuit in its pieces.
    pub fn circuit(ui: &mut Ui, pieces: &Diagram, name: &str) -> Response {
        let (response, room) = frame(ui, name);
        let place = room.shrink(YuragiSpacing::GAP_4);
        picture(ui.painter(), pieces, place, YuragiTheme::current(ui.ctx()));
        response
    }

    /// A block with energy, that can be the one of the brush.
    pub fn cube(ui: &mut Ui, cube: Cube, name: &str, is_on: bool) -> Response {
        let (response, room) = frame(ui, name);
        let side = room.height().min(room.width()) - 2.0 * YuragiSpacing::GAP_8;
        let place = Rect::from_center_size(room.center(), Vec2::splat(side));
        paint_in(ui.painter(), &sample(cube, place), place, 1.0, false);
        if is_on {
            chosen(ui, &response, true);
            response.widget_info(|| WidgetInfo::selected(Role::Button, true, true, name));
        }
        response
    }

    /// A few figures as they are seen with a theme.
    pub fn dress(
        ui: &mut Ui,
        dress: YuragiDress,
        backdrop: YuragiBackdrop,
        name: &str,
        is_on: bool,
    ) -> Response {
        let (response, room) = frame(ui, name);
        let app = YuragiTheme::current(ui.ctx());
        let sheet = room.shrink(YuragiSpacing::GAP_4);
        let edge = Stroke::new(YuragiBorders::THIN, YuragiColors::of(ui.ctx()).border);
        let color = dress.color(backdrop, app);
        ui.painter().rect(sheet, YuragiRadius::CONTROL, color, edge, StrokeKind::Inside);
        let place = sheet.shrink(YuragiSpacing::GAP_8);
        picture(ui.painter(), &dressed_sample(), place, dress.theme(backdrop, app));
        chosen(ui, &response, is_on);
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, is_on, name));
        response
    }

    /// A story of computing, in the middle of it.
    pub fn story(ui: &mut Ui, kind: StoryKind, name: &str) -> Response {
        let (response, room) = frame(ui, name);
        let size = Vec2::from(STORY_SIZE);
        let zoom = (room.shrink(YuragiSpacing::GAP_4).size() / size).min_elem();
        let place = Rect::from_center_size(room.center(), size * zoom);
        let mut shape = Shape::sample(ShapeKind::Story, place, YuragiSwatch::Paper);
        shape.story = Some(Story::new(kind));
        StoryPainter::sample(ui.painter(), &shape, place);
        response
    }

    /// A technology, with its logo or the sign of its kind.
    pub fn tech(ui: &mut Ui, tech: &Tech) -> Response {
        let (response, room) = frame(ui, &tech.name);
        let side = room.height().min(room.width()) - 2.0 * YuragiSpacing::GAP_12;
        let place = Rect::from_center_size(room.center(), Vec2::splat(side));
        let colors = YuragiSwatch::Paper.colors(YuragiTheme::current(ui.ctx()));
        TechPainter::logo(ui.painter(), tech, place, colors, ThingLook::Own);
        response
    }

    /// One the person saved, with a button named `remove` to take it out. Says
    /// if it was pressed.
    pub fn widget(ui: &mut Ui, widget: &Widget, remove: &str) -> (Response, bool) {
        let (response, room) = frame(ui, &widget.name);
        let size = Vec2::splat(YuragiSizes::CONTROL_SMALL);
        let corner = Align2::RIGHT_TOP.anchor_size(response.rect.right_top(), size);
        let mut place = room.shrink(YuragiSpacing::GAP_4);
        // Apart from the button, or its focus ring would touch the drawing.
        place.max.x = corner.left() - YuragiSpacing::GAP_8;
        picture(ui.painter(), &widget.content, place, YuragiTheme::current(ui.ctx()));
        let mut ui = ui.new_child(UiBuilder::new().max_rect(corner));
        let remove = YuragiIconButton::new(YuragiIcons::CLOSE, remove).small().show(&mut ui);
        (response, remove.clicked())
    }
}

fn chosen(ui: &Ui, response: &Response, is_on: bool) {
    if is_on {
        let line = Stroke::new(YuragiBorders::THICK, YuragiColors::of(ui.ctx()).selection);
        ui.painter().rect_stroke(response.rect, YuragiRadius::CONTROL, line, StrokeKind::Inside);
    }
}

/// Three figures with their colors, joined.
fn dressed_sample() -> Diagram {
    let mut sample = Diagram::default();
    let looks = [
        (ShapeKind::Ellipse, YuragiSwatch::Vermilion),
        (ShapeKind::Rounded, YuragiSwatch::Blue),
        (ShapeKind::Diamond, YuragiSwatch::Green),
    ];
    let side = YuragiSizes::SHAPE_TILE;
    let mut before = None;
    for (index, (kind, swatch)) in (0_u8..).zip(looks) {
        let x = f32::from(index) * 2.0 * side;
        let frame = Rect::from_min_size(pos2(x, 0.0), Vec2::splat(side));
        let id = sample.add(kind, frame, swatch);
        if let Some(before) = before.replace(id) {
            sample.connect(before, id);
        }
    }
    sample
}

/// Where the lines of a class go in its small drawing.
const SECTIONS: [f32; 2] = YuragiSizes::SAMPLE_SECTIONS;

fn columns(width: f32) -> f32 {
    ((width + YuragiSpacing::GAP_4) / (YuragiSizes::TILE + YuragiSpacing::GAP_4)).floor()
}

/// The tile with its name, and the room that is left for the drawing.
fn frame(ui: &mut Ui, name: &str) -> (Response, Rect) {
    let colors = YuragiColors::of(ui.ctx());
    // Room for the focus ring, which the edge of the scroll would cut.
    let inset = YuragiSpacing::GAP_4;
    let is_row = ui.layout().is_horizontal();
    let wide = if is_row {
        // As many as fit, and all of them fill the row.
        let all = ui.max_rect().width();
        let count = columns(all).max(1.0);
        ((all - YuragiSpacing::GAP_4 * (count - 1.0)) / count).floor() - 0.5
    } else {
        ui.available_width()
    };
    let size = vec2(wide, YuragiSizes::SHAPE_TILE);
    let (_, room) = ui.allocate_space(size);
    let rect = room.shrink2(vec2(inset, 0.0));
    let id = ui.next_auto_id();
    ui.skip_ahead_auto_ids(1);
    let response = ui.interact(rect, id, Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));

    let fill = YuragiFade::color(&response, colors.surface, colors.hover, colors.pressed);
    ui.painter().rect_filled(rect, YuragiRadius::CONTROL, fill);
    let font = YuragiTypography::CAPTION.font();
    let mut words = LayoutJob::simple_singleline(name.to_owned(), font, colors.text);
    words.wrap = TextWrapping::truncate_at_width(rect.width() + 2.0 * inset);
    let words = ui.painter().layout_job(words);
    let is_cut = words.elided;
    let corner = rect.center_bottom() - vec2(words.size().x / 2.0, words.size().y + inset);
    ui.painter().galley(corner, words, colors.text);
    YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    YuragiSpot::tell(ui, name, rect);
    let response = if is_cut { YuragiTooltip::show(response, name) } else { response };
    (response, Rect::from_min_max(rect.min, pos2(rect.right(), corner.y)))
}
