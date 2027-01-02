use egui::{Context, Rect, Vec2};

use super::super::super::data::models::{Diagram, Noise, ObjectId, Reach, Shape};
use super::super::super::data::services::{
    Arrange, Guide, Ideas, Player, Pools, TruthTable, to_cells,
};
use super::from_text::LastText;
use super::reel_acting::Actor;
use super::{
    AnimationEditing, Arrivals, BlocksTable, Camera, Change, CircuitTree, Compiling, CubeBrush,
    CurveEditing, ExportDesk, FromText, Gesture, Held, History, Learning, PageTurn, PanelGroup,
    Parade, Pen, PointsEditing, Reel, Selection, Show, ShowInk, SoundRoom, Stage, Studio,
    TextDraft, VideoDesk,
};
use crate::core::theme::YuragiMotion;

/// One diagram while a person works on it. `commands` has what they can do to
/// it, and `gestures` what they do by dragging.
#[derive(Debug, Default)]
pub struct EditorState {
    pub(super) diagram: Diagram,
    pub(super) history: History,
    pub(super) selection: Selection,
    pub(super) gesture: Option<Gesture>,
    /// How the diagram was when the gesture started.
    pub(super) before_gesture: Option<Diagram>,
    pub(super) guides: Vec<Guide>,
    pub(super) clipboard: Diagram,
    pub(super) draft: Option<TextDraft>,
    pub camera: Camera,
    pub(super) fits_soon: bool,
    /// The diagram while it is used and not drawn.
    pub(super) player: Option<Player>,
    /// The diagram of times of the test is in view.
    pub shows_times: bool,
    /// The truth table that is open.
    pub table: Option<TruthTable>,
    /// The timeline.
    pub reel: Reel,
    pub(super) studio: Option<Studio>,
    pub(super) show: Option<Show>,
    pub(super) before_show: Option<super::show::Before>,
    /// The text that was given to the computer with the last copy.
    pub copied_text: String,
    /// What the timeline uses, while it plays.
    pub(super) actor: Option<Actor>,
    pub(super) from_text: Option<FromText>,
    pub(super) last_text: LastText,
    /// How the shapes are put in order.
    pub arrange_way: Arrange,
    /// The speakers and the microphone.
    pub room: SoundRoom,
    pub(super) learning: Option<Learning>,
    pub(super) cube_brush: Option<CubeBrush>,
    /// The video of the timeline.
    pub video: VideoDesk,
    /// The pictures of it that go out of the app.
    pub exporting: ExportDesk,
    /// The person wants to record the window, or to end it.
    pub asks_to_record: bool,
    /// What moves by itself now.
    pub stage: Stage,
    pub(super) held: Option<Held>,
    pub(super) blocks: BlocksTable,
    pub(super) curve_editing: Option<CurveEditing>,
    pub(super) animation_editing: Option<AnimationEditing>,
    pub arrivals: Arrivals,
    pub(super) points: Option<PointsEditing>,
    pub(super) pen: Option<Pen>,
    /// How the parts come in, while it is chosen.
    pub parade: Parade,
    /// The states of a widget that take what is changed.
    pub reach: Reach,
    /// What was copied is of this diagram.
    pub(super) copied_here: bool,
    /// It was a widget with states, and not some of its parts.
    pub(super) copied_whole: bool,
    pub panel: PanelGroup,
    pub circuit_tree: CircuitTree,
    pub(super) compiling: Option<Compiling>,
    pub(super) svg: Option<super::SvgEditing>,
    pub(super) math: Option<super::MathEditing>,
    /// The moment and the view that the camera followed last.
    pub(super) filmed: Option<(f32, Vec2)>,
    /// What is pointed at and drawn over the diagram while it is presented.
    pub ink: ShowInk,
    /// The formula that stays in the middle while it is written, and the view
    /// where it already is there.
    pub(super) centered: Option<(ObjectId, Option<Rect>)>,
    pub(super) copied_look: Option<super::CopiedLook>,
    pub(super) seeker: Option<super::Seeker>,
    /// The layer that takes what is new.
    pub(super) layer: u32,
    pub layer_draft: Option<super::LayerDraft>,
    /// The panel of the layers is open.
    pub shows_layers: bool,
    pub shows_map: bool,
    /// What was seen of each page.
    pub(super) page_views: std::collections::HashMap<u32, Camera>,
    pub page_draft: Option<super::PageDraft>,
    /// The tab of the page has to come into view.
    pub sees_page: bool,
    /// It only draws a widget of the library.
    pub is_piece: bool,
    /// To find anything by its name.
    pub(super) finder: Option<super::Finder>,
    pub(super) last_found: Vec<super::Finding>,
    /// The menu of the right button.
    pub context_menu: Option<super::ContextMenu>,
    /// The page that goes out while the diagram is used.
    pub(super) page_turn: Option<PageTurn>,
    /// The one that was drawn before the use went to others.
    pub(super) drawn_page: Option<u32>,
    /// The own colors of the figures are in view.
    pub shows_paints: bool,
    pub(super) programs: super::compiling::Programs,
    /// What is looked for between the technologies.
    pub tech_search: String,
    /// The shape that shows the dots that connect.
    pub dots: Option<ObjectId>,
}

impl EditorState {
    #[must_use]
    pub const fn diagram(&self) -> &Diagram {
        &self.diagram
    }

    #[must_use]
    pub const fn selection(&self) -> &Selection {
        &self.selection
    }

    #[must_use]
    pub const fn history(&self) -> &History {
        &self.history
    }

    #[must_use]
    pub const fn gesture(&self) -> Option<&Gesture> {
        self.gesture.as_ref()
    }

    #[must_use]
    pub fn guides(&self) -> &[Guide] {
        &self.guides
    }

    pub const fn draft_mut(&mut self) -> Option<&mut TextDraft> {
        self.draft.as_mut()
    }

    #[must_use]
    pub const fn draft(&self) -> Option<&TextDraft> {
        self.draft.as_ref()
    }

    /// Starts again with another diagram, with nothing to undo.
    pub fn replace(&mut self, diagram: Diagram) {
        let camera = self.camera;
        let clipboard = std::mem::take(&mut self.clipboard);
        self.room.hush();
        self.room.finish_voice();
        let room = std::mem::take(&mut self.room);
        let video = std::mem::take(&mut self.video);
        let exporting = std::mem::take(&mut self.exporting);
        let last_found = std::mem::take(&mut self.last_found);
        let copied_text = std::mem::take(&mut self.copied_text);
        let copied_look = self.copied_look.take();
        let studio = self.studio.is_some().then(Studio::default);
        *self = Self {
            diagram,
            clipboard,
            camera,
            room,
            video,
            exporting,
            last_found,
            copied_text,
            copied_look,
            studio,
            ..Self::default()
        };
        self.reel.is_open = self.studio.is_some();
        self.fits_soon = true;
    }

    /// Tells where the canvas is. A new diagram is fitted here, because before
    /// the first frame nobody knows how big the window is.
    pub fn set_view(&mut self, view: Rect) {
        self.camera.set_view(view);
        if std::mem::take(&mut self.fits_soon) {
            self.fit_all();
            self.camera.arrive();
        }
        self.keep_centered(view);
    }

    /// Lets the time go on for everything that moves.
    pub fn go_on(&mut self, ctx: &Context) {
        self.stage.go_on(ctx);
        for kind in std::mem::take(&mut self.stage.heard) {
            self.hear(Noise::Ready(kind), Noise::VOLUME);
        }
        self.camera.go_on(ctx);
        let seconds = ctx.input(|input| input.stable_dt).min(YuragiMotion::FAST);
        if self.go_on_turning(seconds, YuragiMotion::is_reduced(ctx)) {
            ctx.request_repaint();
        }
        self.go_on_film(ctx);
        self.follow_beats();
    }

    /// The selected shapes, in the order they were chosen.
    pub fn selected_shapes(&self) -> impl Iterator<Item = &Shape> {
        self.selection.ids().iter().filter_map(|id| self.diagram.shape(*id))
    }

    /// The selected shape when only one is.
    #[must_use]
    pub fn single_shape(&self) -> Option<&Shape> {
        self.diagram.shape(self.selection.single()?)
    }

    pub fn select(&mut self, ids: impl IntoIterator<Item = ObjectId>) {
        self.history.close_step();
        self.selection.set(ids);
    }

    /// Selects a shape and those of its group. Choosing again one of a group
    /// that is selected leaves only that one.
    pub fn choose(&mut self, id: ObjectId) {
        // The parts of a template are there to be changed, one by one.
        if self.diagram.is_open(id) {
            self.select([id]);
            return;
        }
        let group = self.diagram.group_of(id);
        let is_chosen = group.len() > 1
            && group.len() == self.selection.ids().len()
            && group.iter().all(|one| self.selection.contains(*one));
        if is_chosen { self.select([id]) } else { self.select(group) }
    }

    /// Adds a shape and its group to the selection, or takes them out.
    pub fn toggle_selected(&mut self, id: ObjectId) {
        self.history.close_step();
        let is_in = self.selection.contains(id);
        let is_open = self.diagram.is_open(id);
        let all = if is_open { vec![id] } else { self.diagram.group_of(id) };
        for one in all {
            if self.selection.contains(one) == is_in {
                self.selection.toggle(one);
            }
        }
    }

    pub fn select_all(&mut self) {
        let diagram = &self.diagram;
        let all = diagram.shapes().iter().filter(|shape| !diagram.is_out_of_reach(shape));
        let ids: Vec<_> = all.map(|shape| shape.id).collect();
        self.select(ids);
    }

    /// What changes next is undone apart from what changed before.
    pub fn close_step(&mut self) {
        self.history.close_step();
    }

    /// Changes the diagram and keeps the step, unless nothing changed.
    pub(super) fn change<R>(
        &mut self,
        change: Option<Change>,
        edit: impl FnOnce(&mut Diagram) -> R,
    ) -> R {
        self.stop_acting();
        let before = self.diagram.clone();
        let result = edit(&mut self.diagram);
        Ideas::arrange(&mut self.diagram);
        Pools::settle(&before, &mut self.diagram);
        self.diagram.carry_states(&before, self.reach);
        to_cells(&mut self.diagram);
        self.diagram.settle(&before, self.layer());
        if self.diagram != before {
            self.stage.follow_change(&before, &self.diagram);
            self.history.record(before, change);
        }
        result
    }

    /// The frames of the shapes that are not selected.
    pub(super) fn other_frames(&self) -> Vec<Rect> {
        self.diagram
            .shapes()
            .iter()
            .filter(|shape| !self.selection.contains(shape.id))
            .map(|shape| shape.frame)
            .collect()
    }
}
