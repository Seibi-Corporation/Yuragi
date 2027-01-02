use egui::{
    Area, Color32, Context, Frame, Id, LayerId, Order, Panel, Rect, Stroke, StrokeKind, Ui, Vec2,
    pos2,
};

use super::super::super::data::models::{DeskPlace, PanelKind};
use super::super::state::{DeskState, EditorState, LibraryState};
use super::super::widgets::{
    BackgroundPanel, BeatFields, BlocksPanel, DeskMenu, FilmPanel, Inspector, LayersPanel,
    PanelGrip, PartsPanel, ShapesPanel, SoundFields, edge, panel_name,
};
use super::editor_panels::{EditorPanels, Side};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::{YuragiChoice, YuragiChoiceGroup};

/// The panels where the person put them: at the sides, under the canvas, or
/// loose over it.
pub struct DeskPanels<'a> {
    pub panels: &'a EditorPanels,
    pub texts: &'a YuragiTexts,
    pub state: &'a mut EditorState,
    pub library: &'a mut LibraryState,
    pub desk: &'a mut DeskState,
    pub side: Side,
    /// The ones over the canvas in this picture.
    pub over: Vec<PanelKind>,
    /// The person wants the library.
    pub wants_library: bool,
}

impl DeskPanels<'_> {
    /// The ones that are at a side. What is left is for the canvas.
    pub fn docks(&mut self, ui: &mut Ui) {
        self.desk.room = Some(ui.available_rect_before_wrap());
        let open: Vec<_> = PanelKind::ALL.into_iter().filter(|kind| self.is_open(*kind)).collect();
        self.desk.update(&open);
        // One that is moved goes to its new place in the next picture, or it
        // would be twice in this one.
        self.over = self.desk.at(DeskPlace::Loose);
        let places = [DeskPlace::Bottom, DeskPlace::Left, DeskPlace::Right];
        for (place, kinds, front) in
            places.map(|place| (place, self.desk.at(place), self.desk.front(place)))
        {
            if let Some(front) = front {
                self.dock(ui, place, &kinds, front);
            }
        }
    }

    /// The ones over the canvas, and the one that goes with the pointer.
    pub fn loose(&mut self, ctx: &Context) {
        for kind in std::mem::take(&mut self.over) {
            self.window(ctx, kind);
        }
        self.ghost(ctx);
    }

    fn is_open(&self, kind: PanelKind) -> bool {
        match kind {
            PanelKind::Shapes => !self.desk.spot(kind).is_hidden,
            // Only when it has something to say: the canvas keeps its corner.
            PanelKind::Selection => {
                !self.desk.spot(kind).is_hidden
                    && (!self.state.selection().is_empty()
                        || self.state.shows_sound()
                        || self.state.shows_beat()
                        || self.side != Side::Nothing)
            }
            PanelKind::Blocks => self.state.blocks().is_open,
            PanelKind::Film => self.state.reel.is_open,
            PanelKind::Layers => self.state.shows_layers,
        }
    }

    fn dock(&mut self, ui: &mut Ui, place: DeskPlace, kinds: &[PanelKind], front: PanelKind) {
        let size = self.desk.size(front, self.usual(front, place, ui.ctx()));
        let size = self.desk.beside(place, front, size, ui.available_width());
        let panel = match place {
            DeskPlace::Left => Panel::left("editor_left"),
            DeskPlace::Bottom => Panel::bottom("editor_low"),
            DeskPlace::Right | DeskPlace::Loose => Panel::right("editor_right"),
        };
        let panel = panel.exact_size(size).resizable(false).show_separator_line(false);
        panel.frame(self.frame(front)).show(ui, |ui| {
            if kinds.len() > 1 {
                self.tabs(ui, kinds, front);
            }
            self.content(ui, front, size);
            let margin = self.frame(front).inner_margin;
            edge(ui, place, ui.max_rect() + margin, front, self.desk);
        });
    }

    fn frame(&self, kind: PanelKind) -> Frame {
        let frame = self.panels.frame();
        if kind == PanelKind::Selection { frame.inner_margin(YuragiSpacing::GAP_12) } else { frame }
    }

    /// How large it is until the person says.
    fn usual(&self, kind: PanelKind, place: DeskPlace, ctx: &Context) -> f32 {
        let window = ctx.content_rect();
        match (kind, place) {
            (PanelKind::Film, DeskPlace::Bottom) => {
                FilmPanel::height(self.state, window.height()) + YuragiSizes::GRIP
            }
            // In a small window, the sides keep most of the room.
            (_, DeskPlace::Bottom) => {
                let usual = YuragiSizes::DESK_LOW * 2.0;
                usual.min(window.height() * YuragiSizes::DESK_USUAL).max(YuragiSizes::DESK_LOWEST)
            }
            (PanelKind::Shapes, _) => YuragiSizes::SHAPES_PANEL,
            (PanelKind::Selection | PanelKind::Layers, _) => YuragiSizes::INSPECTOR,
            (PanelKind::Blocks | PanelKind::Film, _) => {
                YuragiSizes::BLOCKS.min(window.width() * YuragiSizes::BLOCKS_MOST)
            }
        }
    }

    /// Several in the same place: one is seen, and the others wait behind.
    fn tabs(&mut self, ui: &mut Ui, kinds: &[PanelKind], front: PanelKind) {
        let texts = self.texts;
        let choices: Vec<_> = kinds
            .iter()
            .map(|value| YuragiChoice { value: *value, label: panel_name(*value, texts) })
            .collect();
        let group = YuragiChoiceGroup::new(texts.desk_title, &choices).without_title();
        if let Some(kind) = group.show(ui, front) {
            self.desk.bring(kind);
        }
        ui.add_space(YuragiSpacing::GAP_4);
    }

    fn content(&mut self, ui: &mut Ui, kind: PanelKind, size: f32) {
        let (texts, state, library) = (self.texts, &mut *self.state, &mut *self.library);
        if PanelGrip::show(ui, texts, self.desk, kind, size) {
            DeskMenu::turn(state, self.desk, kind, false);
        }
        match kind {
            PanelKind::Shapes => {
                self.wants_library |= ShapesPanel::show(ui, texts, state, library);
            }
            PanelKind::Blocks => BlocksPanel::show(ui, texts, state, library),
            PanelKind::Film => FilmPanel::show(ui, texts, state, library),
            PanelKind::Layers => LayersPanel::show(ui, texts, state),
            PanelKind::Selection => {
                // A field as wide as the window would be hard to follow.
                ui.set_max_width(ui.available_width().min(YuragiSizes::BLOCKS));
                match self.side {
                    _ if !state.selection().is_empty() => {
                        Inspector::show(ui, texts, state, library, self.desk);
                    }
                    _ if state.shows_beat() => BeatFields::show(ui, texts, state),
                    _ if state.shows_sound() => SoundFields::show(ui, texts, state),
                    Side::Parts => PartsPanel::show(ui, texts, state),
                    Side::Background | Side::Nothing => BackgroundPanel::show(ui, texts, state),
                }
            }
        }
    }

    fn window(&mut self, ctx: &Context, kind: PanelKind) {
        let place = self.desk.loose_frame(kind);
        // Its own line says where it ends, over anything.
        let line = Stroke::new(YuragiBorders::THIN, YuragiColors::of(ctx).border);
        let frame = self.frame(kind).corner_radius(YuragiRadius::PANEL).stroke(line);
        let inside = place - frame.inner_margin;
        let id = Id::unique(("yuragi_panel", kind));
        let area = Area::new(id).order(Order::Middle).fixed_pos(place.min).constrain(false);
        area.show(ctx, |ui| {
            frame.show(ui, |ui| {
                ui.set_min_size(inside.size());
                ui.set_max_size(inside.size());
                ui.shrink_clip_rect(place);
                self.content(ui, kind, place.width());
                edge(ui, DeskPlace::Loose, place, kind, self.desk);
            });
        });
    }

    /// Where the panel would be left. It goes there little by little.
    fn ghost(&mut self, ctx: &Context) {
        let Some(dragged) = self.desk.dragged() else { return };
        let Some(pointer) = ctx.pointer_latest_pos() else { return };
        let Some((_, target)) = self.desk.target(pointer) else { return };
        let time = ctx.global_style().animation_time.min(YuragiMotion::FAST);
        let goes = |name: &str, value: f32| {
            ctx.animate_value_with_time(Id::unique(("yuragi_ghost", name)), value, time)
        };
        let place = Rect::from_min_max(
            pos2(goes("left", target.left()), goes("top", target.top())),
            pos2(goes("right", target.right()), goes("bottom", target.bottom())),
        );
        let colors = YuragiColors::of(ctx);
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("ghost")));
        let line = Stroke::new(YuragiBorders::THICK, colors.selection);
        let place = place.shrink(YuragiSpacing::GAP_4);
        let radius = YuragiRadius::PANEL;
        painter.rect_filled(place, radius, colors.surface.gamma_multiply(YuragiSizes::GHOST));
        painter.rect(place, radius, Color32::TRANSPARENT, line, StrokeKind::Inside);
        painter.text(
            place.center_top() + Vec2::DOWN * YuragiSpacing::GAP_32,
            egui::Align2::CENTER_CENTER,
            panel_name(dragged.kind, self.texts),
            YuragiTypography::LABEL.font(),
            colors.text,
        );
    }
}
