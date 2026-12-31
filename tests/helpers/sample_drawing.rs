use egui::pos2;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Combining, EditorState, End, Flow, KnotId, ObjectId, Pin, ShapeKind,
};

use super::{AppHarness, Scene};

/// A small robot, drawn by the test, with a name for each part.
pub const ROBOT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 140">
  <defs><linearGradient id="g"><stop offset="0" stop-color="#4a6cf7"/><stop offset="1" stop-color="#2d3fa8"/></linearGradient></defs>
  <path id="antenna" d="M60 28 V10" stroke="#23222e" stroke-width="4" fill="none"/>
  <circle id="light" cx="60" cy="8" r="6" fill="#f25030"/>
  <rect id="head" x="24" y="28" width="72" height="50" rx="14" fill="url(#g)"/>
  <g id="eyes" fill="#ffffff"><circle cx="46" cy="52" r="8"/><circle cx="74" cy="52" r="8"/></g>
  <path id="smile" d="M46 66 Q60 74 74 66" stroke="#ffffff" stroke-width="3" fill="none"/>
  <g id="body" transform="translate(30 84)">
    <path d="M0 8 A8 8 0 0 1 8 0 H52 A8 8 0 0 1 60 8 V46 H0 Z" fill="#23222e"/>
    <path id="heart" d="M30 36 C10 22 18 8 30 18 C42 8 50 22 30 36 Z" fill="#f2b230"/>
  </g>
</svg>"##;

/// A square with a round bite, and a hole from another circle.
pub fn draw_bitten(state: &mut EditorState) -> ObjectId {
    let square = state.add_shape(ShapeKind::Rectangle, pos2(200.0, 180.0));
    state
        .set_frame(square, egui::Rect::from_min_size(pos2(120.0, 100.0), egui::vec2(200.0, 160.0)));
    state.set_swatch(YuragiSwatch::Green);
    let bite = state.add_shape(ShapeKind::Ellipse, pos2(300.0, 120.0));
    state.set_frame(
        bite,
        egui::Rect::from_center_size(pos2(320.0, 100.0), egui::vec2(120.0, 120.0)),
    );
    state.select([square, bite]);
    assert!(state.combine(Combining::Cut));
    square
}

impl Scene {
    /// Two chips joined by their pins, one of them selected.
    pub fn open_pins(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let ids = [90.0, 330.0].map(|x| {
            let id = editor.add_shape(ShapeKind::Rounded, pos2(x, 120.0));
            editor.set_frame(
                id,
                egui::Rect::from_center_size(pos2(x, 120.0), egui::vec2(120.0, 120.0)),
            );
            for (flow, name) in [(Flow::In, "A"), (Flow::In, "B"), (Flow::Out, "Q")] {
                editor.add_pin(id, flow);
                let pin = editor.diagram().shape(id).unwrap().pins.last().unwrap().clone();
                editor.set_pin(id, &Pin { name: name.to_owned(), ..pin });
            }
            id
        });
        for to in [1, 2] {
            let shape = editor.diagram().shape(ids[1]).unwrap();
            let goal = shape.pin(Some(to)).unwrap().place(shape.frame);
            editor.start_connector(End { shape: ids[0], pin: Some(3) }, goal);
            editor.finish_gesture(goal, None);
        }
        editor.select([ids[0]]);
        harness.run();
        harness
    }

    /// The points of a figure, with the handles of one of them.
    pub fn open_points(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let id = editor.add_shape(ShapeKind::Ellipse, pos2(150.0, 150.0));
        editor.set_frame(
            id,
            egui::Rect::from_center_size(pos2(150.0, 150.0), egui::vec2(200.0, 200.0)),
        );
        editor.set_swatch(YuragiSwatch::Blue);
        editor.set_name(id, "Moon");
        editor.edit_points(id);
        editor.choose_knot(Some(KnotId { contour: 0, knot: 1 }));
        // Once the panel took its place.
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }

    /// A figure that was cut, one from an SVG, and the ways to combine.
    pub fn open_drawings(self) -> AppHarness {
        let mut harness = self.open_editor();
        let robot = yuragi::features::editor::SvgReader::read(ROBOT).unwrap();
        let editor = harness.state_mut().editor_mut();
        let bitten = draw_bitten(editor);
        editor.add_widget(&robot, pos2(560.0, 190.0));
        editor.ungroup_selection();
        let more = editor.selection().ids()[2];
        editor.select([bitten, more]);
        // Once the panel took its place.
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }
}
