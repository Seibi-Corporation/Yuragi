//! The three themes and how one is put on the whole window.

use egui::{Context, Id, Stroke, TextStyle, Visuals};

use super::{
    YuragiBorders, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};

/// The themes of the app. Only colors and outlines change between them. The last
/// ones are only for what is drawn: see `YuragiDress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum YuragiTheme {
    #[default]
    Light,
    Dark,
    HighContrast,
    Vivid,
    Pastel,
    Blueprint,
    Chalkboard,
    Neon,
}

impl YuragiTheme {
    pub const ALL: [Self; 3] = [Self::Light, Self::Dark, Self::HighContrast];

    /// The theme the app shows now.
    #[must_use]
    pub fn current(ctx: &Context) -> Self {
        ctx.data(|data| data.get_temp(Self::id())).unwrap_or_default()
    }

    /// Puts the theme on the window. Cheap to call on every frame.
    pub fn apply(self, ctx: &Context) {
        let applied: Option<Self> = ctx.data(|data| data.get_temp(Self::id()));
        if applied == Some(self) {
            return;
        }
        self.set_current(ctx);
        let visuals = self.visuals();
        ctx.all_styles_mut(|style| {
            style.visuals = visuals.clone();
            // For the fields and the tips, which egui draws by itself.
            style.text_styles.insert(TextStyle::Body, YuragiTypography::BODY.font());
            style.spacing.item_spacing = egui::Vec2::splat(YuragiSpacing::GAP_8);
            style.spacing.interact_size.y = YuragiSizes::CONTROL;
            // Shorter, so it never covers the focus ring in a small window.
            style.spacing.scroll.fade.size = YuragiSpacing::GAP_12;
            style.animation_time = YuragiMotion::FAST;
        });
    }

    /// Changes which colors are read, and not the style of egui.
    pub(super) fn set_current(self, ctx: &Context) {
        ctx.data_mut(|data| data.insert_temp(Self::id(), self));
    }

    fn id() -> Id {
        Id::unique("yuragi_theme")
    }

    fn visuals(self) -> Visuals {
        let colors = YuragiColors::for_theme(self);
        let mut visuals = if self == Self::Dark { Visuals::dark() } else { Visuals::light() };
        visuals.panel_fill = colors.background;
        visuals.window_fill = colors.surface;
        visuals.window_stroke = Stroke::new(YuragiBorders::THIN, colors.border);
        visuals.window_corner_radius = YuragiRadius::PANEL.into();
        visuals.extreme_bg_color = colors.surface;
        visuals.hyperlink_color = colors.link;
        visuals.selection.bg_fill = colors.info.fill;
        visuals.selection.stroke = Stroke::new(YuragiBorders::THIN, colors.info.text);
        for widget in [
            &mut visuals.widgets.noninteractive,
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            widget.fg_stroke = Stroke::new(YuragiBorders::ICON, colors.text);
        }
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(YuragiBorders::THIN, colors.divider);
        visuals
    }
}
