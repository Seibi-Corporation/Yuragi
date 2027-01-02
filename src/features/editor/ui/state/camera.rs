use egui::{Context, Pos2, Rect, Vec2};

use crate::core::theme::{YuragiCanvas, YuragiMotion};

/// Which part of the canvas is in view, and how large.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// The point of the diagram in the corner of the view.
    corner: Pos2,
    zoom: f32,
    /// Where the view is in the window.
    view: Rect,
    /// Where it is going, when it does not go with the pointer.
    goal: Option<(Pos2, f32)>,
    /// The person asked for less movement.
    is_still: bool,
    /// Where no card is over the canvas: what has the keyboard goes there.
    free: Rect,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            corner: Pos2::ZERO,
            zoom: 1.0,
            view: Rect::ZERO,
            goal: None,
            is_still: false,
            free: Rect::EVERYTHING,
        }
    }
}

impl Camera {
    /// One that shows `bounds` as large as they fit in a place, for a small
    /// picture.
    #[must_use]
    pub fn picture(view: Rect, bounds: Rect) -> Self {
        let zoom = (view.size() / bounds.size().max(Vec2::splat(1.0))).min_elem();
        let corner = bounds.center() - view.size() / 2.0 / zoom;
        Self { corner, zoom, view, ..Self::default() }
    }

    /// The same, with its view in another place of the window.
    #[must_use]
    pub fn moved(&self, by: Vec2) -> Self {
        Self { view: self.view.translate(by), ..*self }
    }

    /// Changes what is in view little by little. Asked again before it ends, it
    /// counts from where it was going.
    pub fn glide(&mut self, change: impl FnOnce(&mut Self)) {
        let mut goal = *self;
        goal.arrive();
        change(&mut goal);
        self.goal = Some((goal.corner, goal.zoom));
        if self.is_still {
            self.arrive();
        }
    }

    /// Skips the rest of the way.
    pub const fn arrive(&mut self) {
        if let Some((corner, zoom)) = self.goal.take() {
            self.corner = corner;
            self.zoom = zoom;
        }
    }

    pub fn go_on(&mut self, ctx: &Context) {
        self.is_still = YuragiMotion::is_reduced(ctx);
        let Some((corner, zoom)) = self.goal else { return };
        let done = 1.0 - (-ctx.input(|input| input.stable_dt) / YuragiMotion::CAMERA).exp();
        // How much is seen changes evenly with the corner: so the point under
        // the pointer stays where it is all the way.
        let seen = egui::lerp(self.zoom.recip()..=zoom.recip(), done);
        self.zoom = seen.recip();
        self.corner = self.corner.lerp(corner, done);
        let is_near = (self.corner - corner).length() * zoom < 0.5
            && (self.zoom / zoom - 1.0).abs() * self.view.width() < 0.5;
        if self.is_still || is_near {
            self.arrive();
        } else {
            ctx.request_repaint();
        }
    }

    #[must_use]
    pub const fn zoom(&self) -> f32 {
        self.zoom
    }

    #[must_use]
    pub const fn view(&self) -> Rect {
        self.view
    }

    /// What is drawn stays still on the screen when a panel comes or goes.
    pub fn set_view(&mut self, view: Rect) {
        if self.view.is_positive() && view.min != self.view.min {
            let by = view.min - self.view.min;
            self.corner += by / self.zoom;
            if let Some((corner, zoom)) = &mut self.goal {
                *corner += by / *zoom;
            }
        }
        self.view = view;
    }

    #[must_use]
    pub fn to_screen(&self, point: Pos2) -> Pos2 {
        self.view.min + (point - self.corner) * self.zoom
    }

    #[must_use]
    pub fn rect_to_screen(&self, rect: Rect) -> Rect {
        Rect::from_min_max(self.to_screen(rect.min), self.to_screen(rect.max))
    }

    #[must_use]
    pub fn to_diagram(&self, point: Pos2) -> Pos2 {
        self.corner + (point - self.view.min) / self.zoom
    }

    /// The middle of what is in view.
    #[must_use]
    pub fn center(&self) -> Pos2 {
        self.to_diagram(self.view.center())
    }

    pub fn pan(&mut self, pixels: Vec2) {
        if pixels != Vec2::ZERO {
            self.goal = None;
        }
        self.corner -= pixels / self.zoom;
    }

    /// Zooms and leaves the point under `anchor` where it was.
    pub fn zoom_by(&mut self, factor: f32, anchor: Pos2) {
        self.goal = None;
        let fixed = self.to_diagram(anchor);
        self.zoom = (self.zoom * factor).clamp(YuragiCanvas::ZOOM_MIN, YuragiCanvas::ZOOM_MAX);
        self.corner = fixed - (anchor - self.view.min) / self.zoom;
    }

    /// Back to 100 %, around the middle of the view.
    pub fn reset_zoom(&mut self) {
        self.zoom_by(self.zoom.recip(), self.view.center());
    }

    /// Shows all of `bounds`, never larger than 100 %.
    pub fn fit(&mut self, bounds: Rect) {
        self.fit_up_to(bounds, 1.0);
    }

    /// The part of the diagram that is in view.
    #[must_use]
    pub fn seen(&self) -> Rect {
        Rect::from_min_size(self.corner, self.view.size() / self.zoom)
    }

    /// Fills the view with this part, whole and with nothing around that it can
    /// avoid.
    pub fn film(&mut self, part: Rect) {
        let zoom = (self.view.size() / part.size().max(Vec2::splat(f32::EPSILON))).min_elem();
        self.zoom = zoom.clamp(YuragiCanvas::ZOOM_MIN, YuragiCanvas::ZOOM_MAX);
        self.corner = part.center() - self.view.size() / 2.0 / self.zoom;
        self.goal = None;
    }

    /// Puts `bounds` in the middle as large as they are, or smaller when they
    /// do not fit.
    pub fn center_on(&mut self, bounds: Rect) {
        self.fit_up_to(bounds, self.zoom);
    }

    /// The same, with the largest that it can be.
    pub fn fit_up_to(&mut self, bounds: Rect, most: f32) {
        // In a very small view the margin does not take all the room.
        let least = self.view.size() * YuragiCanvas::FIT_MARGIN_MOST;
        let margin = Vec2::splat(YuragiCanvas::FIT_MARGIN).min(least);
        let room = self.view.shrink2(margin).size().max(Vec2::splat(1.0));
        let zoom = (room / bounds.size().max(Vec2::splat(1.0))).min_elem();
        self.zoom = zoom.clamp(YuragiCanvas::ZOOM_MIN, most);
        self.corner = bounds.center() - self.view.size() / 2.0 / self.zoom;
    }

    /// A card took the rest of the canvas, or nothing did.
    pub const fn set_free(&mut self, free: Rect) {
        self.free = free;
    }

    /// Moves as little as possible so that `rect` is in view.
    pub fn reveal(&mut self, rect: Rect) {
        // In a narrow view the margin gives its place to the object.
        let view = self.view.intersect(self.free);
        let spare = (view.size() - rect.size() * self.zoom) / 2.0;
        let margin = spare.max(Vec2::ZERO).min(Vec2::splat(YuragiCanvas::FIT_MARGIN));
        let room = view.shrink2(margin);
        let rect = self.rect_to_screen(rect);
        let along = |low: f32, high: f32, start: f32, end: f32| {
            if low < start {
                start - low
            } else if high > end {
                (end - high).max(start - low)
            } else {
                0.0
            }
        };
        self.pan(Vec2::new(
            along(rect.left(), rect.right(), room.left(), room.right()),
            along(rect.top(), rect.bottom(), room.top(), room.bottom()),
        ));
    }
}
