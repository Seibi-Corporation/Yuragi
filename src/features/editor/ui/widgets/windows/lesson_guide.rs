use egui::{
    Area, Context, Frame, Id, LayerId, Order, Popup, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2, vec2,
};

use super::super::super::state::{EditorState, LibraryState};
use super::super::names::lesson_words::{step_control, step_place, step_words};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiSpot, YuragiText};

/// Goes with a person in a lesson: points at what comes next, says it, and
/// goes on when it is done.
pub struct LessonGuide;

/// What the person asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Skip,
    Leave,
    More,
}

impl LessonGuide {
    /// Says if the person wants another lesson.
    pub fn show(
        ctx: &Context,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &LibraryState,
    ) -> bool {
        let kept = library.widgets().len();
        state.go_on_learning(kept);
        let Some(learning) = state.learning() else {
            YuragiSpot::look_for(ctx, None);
            return false;
        };
        if Popup::is_any_open(ctx) {
            // The person is choosing: nothing goes over the list.
            return false;
        }
        let step = learning.step();
        let control = step.and_then(|step| step_control(step, texts, library));
        YuragiSpot::look_for(ctx, control);
        let target = YuragiSpot::found(ctx).filter(|_| control.is_some());
        let target = target.or_else(|| step_place(step?, state));
        let view = state.camera.view();
        let ring = target.map(|target| point_at(ctx, target));
        let [now, all] = learning.place().map(|number| number.to_string());
        let place = texts.learn_place(&now, &all);
        let words = step.map(|step| step_words(step, texts, ctx));
        let answer = bubble(ctx, ring, view, |ui| match &words {
            Some(words) => {
                let muted = YuragiColors::of(ui.ctx()).muted;
                YuragiText::new(&place, YuragiTypography::CAPTION).color(muted).show(ui);
                YuragiText::new(words, YuragiTypography::LABEL).show(ui);
                buttons(ui, &[(texts.learn_skip, Answer::Skip), (texts.learn_leave, Answer::Leave)])
            }
            None => {
                YuragiText::new(texts.learn_done, YuragiTypography::LABEL).show(ui);
                let more = (texts.learn_more, Answer::More);
                buttons(ui, &[more, (texts.common_close, Answer::Leave)])
            }
        });
        match answer {
            Some(Answer::Skip) => state.skip_step(kept),
            Some(Answer::Leave) => state.stop_learning(),
            Some(Answer::More) => {
                state.stop_learning();
                return true;
            }
            None => {}
        }
        false
    }
}

fn buttons(ui: &mut Ui, all: &[(&str, Answer)]) -> Option<Answer> {
    ui.add_space(YuragiSpacing::GAP_4);
    let row = |ui: &mut Ui| {
        let mut answer = None;
        for (label, value) in all {
            let button = YuragiButton::new(label, YuragiButtonVariant::Secondary);
            if button.compact().show(ui).clicked() {
                answer = Some(*value);
            }
        }
        answer
    };
    ui.horizontal(row).inner
}

/// A ring around it, that goes from one thing to the next one and beats softly.
fn point_at(ctx: &Context, target: Rect) -> Rect {
    let target = target.expand(YuragiSpacing::GAP_4);
    let is_still = YuragiMotion::is_reduced(ctx);
    let time = if is_still { 0.0 } else { YuragiMotion::MEDIUM };
    let side = |index: usize, value: f32| {
        ctx.animate_value_with_time(Id::unique(("yuragi_guide", index)), value, time)
    };
    let corners = [target.left(), target.top(), target.right(), target.bottom()];
    let [left, top, right, bottom] = [0, 1, 2, 3].map(|index| side(index, corners[index]));
    let ring = Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom));
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("yuragi_guide")));
    let colors = YuragiColors::of(ctx);
    let line = Stroke::new(YuragiBorders::THICK, colors.selection);
    // A line of the background around it, so it is seen over any color.
    let under = Stroke::new(YuragiBorders::THICK * 2.0, colors.surface);
    painter.rect_stroke(ring, YuragiRadius::CONTROL, under, StrokeKind::Middle);
    painter.rect_stroke(ring, YuragiRadius::CONTROL, line, StrokeKind::Middle);
    if !is_still {
        let whole = f64::from(YuragiMotion::GUIDE);
        let part = (ctx.input(|input| input.time).rem_euclid(whole) / whole) as f32;
        let wave = ring.expand(YuragiSpacing::GAP_12 * part);
        let line = Stroke::new(YuragiBorders::THICK, colors.selection.gamma_multiply(1.0 - part));
        painter.rect_stroke(wave, YuragiRadius::CONTROL, line, StrokeKind::Middle);
        ctx.request_repaint();
    }
    ring
}

/// The words, beside what they talk about and never over it.
fn bubble<R>(
    ctx: &Context,
    ring: Option<Rect>,
    view: Rect,
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    let id = Id::unique("yuragi_guide_words");
    let colors = YuragiColors::of(ctx);
    let size: Vec2 = ctx.data(|data| data.get_temp(id)).unwrap_or(YuragiSizes::GUIDE.into());
    let screen = ctx.content_rect().shrink(YuragiSpacing::GAP_8);
    let place = ring.map_or_else(
        // In the corner, or it would cover what was just made.
        || view.left_bottom() + vec2(YuragiSpacing::GAP_16, -size.y - YuragiSpacing::GAP_16),
        |ring| beside(ring, size, screen),
    );
    let frame = Frame::new()
        .fill(colors.surface)
        .stroke(Stroke::new(YuragiBorders::THICK, colors.selection))
        .corner_radius(YuragiRadius::PANEL)
        .inner_margin(YuragiSpacing::GAP_12);
    // While something is dragged, the pointer passes through it.
    let is_free = ctx.dragged_id().is_none();
    let area = Area::new(id).order(Order::Tooltip).movable(false).interactable(is_free);
    let area = area.fixed_pos(place).constrain_to(screen);
    let shown = area.show(ctx, |ui| {
        ui.set_max_width(YuragiSizes::GUIDE[0]);
        frame.show(ui, content).inner
    });
    let now = shown.response.rect.size();
    if (now - size).length() > 1.0 {
        ctx.data_mut(|data| data.insert_temp(id, now));
        ctx.request_repaint();
    }
    shown.inner
}

/// The first side where it fits.
fn beside(ring: Rect, size: Vec2, screen: Rect) -> Pos2 {
    let gap = YuragiSpacing::GAP_16;
    let (across, down) = (ring.center().x - size.x / 2.0, ring.center().y - size.y / 2.0);
    let along = |value: f32, start: f32, end: f32, size: f32| value.min(end - size).max(start);
    let across = along(across, screen.left(), screen.right(), size.x);
    let down = along(down, screen.top(), screen.bottom(), size.y);
    let mut places = [
        Pos2::new(ring.right() + gap, down),
        Pos2::new(across, ring.bottom() + gap),
        Pos2::new(across, ring.top() - gap - size.y),
        Pos2::new(ring.left() - gap - size.x, down),
    ];
    // What is beside it in a panel is under it, and in a window at its side.
    if ring.left() > screen.width() / 2.0 / 2.0 {
        places.rotate_left(1);
    }
    let fits = |place: &Pos2| screen.contains_rect(Rect::from_min_size(*place, size));
    places.into_iter().find(fits).unwrap_or(places[0])
}
