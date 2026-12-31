//! Figures made of points: pulled, put together, and brought from an SVG.

use egui::{Key, Modifiers, Pos2, Rect, Vec2, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::errors::Failure;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Combining, Contour, DiagramFile, DrawingMaker, DrawingMesh, EditorState, KnotId, KnotPart,
    ShapeKind, SvgReader,
};

use crate::helpers::Scene;
use crate::helpers::sample_drawing::{ROBOT, draw_bitten};

fn area(state: &EditorState, id: yuragi::features::editor::ObjectId) -> f32 {
    let shape = state.diagram().shape(id).unwrap();
    let flat = DrawingMesh::of(shape.drawing.as_ref().unwrap());
    let place = |index: &u32| flat.corners[*index as usize].to_vec2() * shape.frame.size();
    let triangles = flat.triangles.chunks(3).map(|three| {
        let [a, b, c] = [0, 1, 2].map(|one| place(&three[one]));
        ((b - a).x * (c - a).y - (b - a).y * (c - a).x).abs() / 2.0
    });
    triangles.sum()
}

fn two(state: &mut EditorState, kind: ShapeKind) -> [yuragi::features::editor::ObjectId; 2] {
    let ids = [0.0, 50.0].map(|x| {
        let id = state.add_shape(kind, pos2(x, 0.0));
        state.set_frame(id, Rect::from_min_size(pos2(x, 0.0), Vec2::splat(100.0)));
        id
    });
    state.select(ids);
    ids
}

#[test]
fn every_figure_becomes_points_and_fills_the_same_place() {
    for kind in ShapeKind::FIGURES.into_iter().filter(|kind| kind.has_points()) {
        let mut state = EditorState::default();
        let id = state.add_shape(kind, pos2(100.0, 100.0));
        let was = state.diagram().shape(id).unwrap().frame;
        state.edit_points(id);
        let shape = state.diagram().shape(id).unwrap();
        assert_eq!(shape.kind, ShapeKind::Drawing);
        let far = (shape.frame.min - was.min).length() + (shape.frame.max - was.max).length();
        assert!(far < 0.5, "{kind:?}: {was:?} and {:?}", shape.frame);
        assert!(area(&state, id) > was.area() / 3.0, "{kind:?}");
        state.undo();
        assert_eq!(state.diagram().shape(id).unwrap().kind, kind);
    }
    let mut state = EditorState::default();
    let text = state.add_shape(ShapeKind::Text, pos2(0.0, 0.0));
    state.edit_points(text);
    assert!(state.points().is_none(), "a text has none");
}

#[test]
fn figures_are_put_together_with_the_area_they_should() {
    for (combining, expected) in [
        (Combining::Join, 15_000.0),
        (Combining::Cut, 5_000.0),
        (Combining::Share, 5_000.0),
        (Combining::Except, 10_000.0),
    ] {
        let mut state = EditorState::default();
        let ids = two(&mut state, ShapeKind::Rectangle);
        assert!(state.combine(combining), "{combining:?}");
        assert_eq!(state.diagram().shapes().len(), 1);
        let found = area(&state, ids[0]);
        assert!((found - expected).abs() < 50.0, "{combining:?}: {found}");
        state.undo();
        assert_eq!(state.diagram().shapes().len(), 2);
    }
}

#[test]
fn circles_that_join_stay_round_with_few_points() {
    let mut state = EditorState::default();
    let ids = two(&mut state, ShapeKind::Ellipse);
    assert!(state.combine(Combining::Join));
    let contours = state.contours(ids[0]).unwrap();
    let knots: usize = contours.iter().map(|contour| contour.knots.len()).sum();
    assert!(knots <= 16, "easy to pull, not {knots} points");
    // Two circles of radius 50 whose centers are 50 apart.
    let expected = 2.0 * std::f32::consts::PI * 2500.0 - 3070.9;
    let found = area(&state, ids[0]);
    assert!((found - expected).abs() < 40.0, "{found} and {expected}");
}

#[test]
fn no_two_points_are_in_the_same_place() {
    let mut state = EditorState::default();
    let id = draw_bitten(&mut state);
    let knots = &state.contours(id).unwrap()[0].knots;
    for (index, knot) in knots.iter().enumerate() {
        let next = knots[(index + 1) % knots.len()];
        assert!(knot.place().distance(next.place()) > 1.0, "{knots:?}");
    }
}

#[test]
fn what_shares_nothing_leaves_everything_as_it_was() {
    let mut state = EditorState::default();
    let ids = two(&mut state, ShapeKind::Ellipse);
    state.set_frame(ids[1], Rect::from_min_size(pos2(900.0, 0.0), Vec2::splat(100.0)));
    assert!(!state.combine(Combining::Share));
    assert_eq!(state.diagram().shapes().len(), 2);
}

#[test]
fn a_new_point_does_not_change_the_line_and_goes_away_again() {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Ellipse, pos2(100.0, 100.0));
    state.edit_points(id);
    let before = area(&state, id);
    let first = KnotId { contour: 0, knot: 0 };
    state.split_stretch(first);
    assert_eq!(state.contours(id).unwrap()[0].knots.len(), 5);
    assert!((area(&state, id) - before).abs() < 5.0);
    let new = state.points().unwrap().chosen.unwrap();
    state.remove_knot(new);
    assert_eq!(state.contours(id).unwrap()[0].knots.len(), 4);
}

#[test]
fn a_drag_of_a_point_is_one_step_and_the_frame_follows() {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Triangle, pos2(100.0, 100.0));
    state.edit_points(id);
    let was = state.diagram().shape(id).unwrap().frame;
    let top = KnotId { contour: 0, knot: 0 };
    state.start_knot(top, KnotPart::At, was.center_top());
    for up in [16.0, 40.0, 80.0] {
        state.drag_to(was.center_top() - vec2(0.0, up), false, false);
    }
    state.finish_gesture(was.center_top(), None);
    let now = state.diagram().shape(id).unwrap().frame;
    assert_eq!((now.top(), now.bottom()), (was.top() - 80.0, was.bottom()));
    state.undo();
    assert_eq!(state.diagram().shape(id).unwrap().frame, was);
}

#[test]
fn a_handle_that_is_pulled_turns_the_other_one() {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Ellipse, pos2(100.0, 100.0));
    state.edit_points(id);
    let top = KnotId { contour: 0, knot: 0 };
    state.nudge_knot(top, KnotPart::After, vec2(0.0, 30.0));
    let knot = state.contours(id).unwrap()[0].knots[0];
    let (before, after) = (Vec2::from(knot.before), Vec2::from(knot.after));
    assert!(before.normalized().dot(after.normalized()) < -0.999, "{before} {after}");
    state.toggle_bend(top);
    assert!(!state.contours(id).unwrap()[0].knots[0].is_bent());
    state.toggle_bend(top);
    assert!(state.contours(id).unwrap()[0].knots[0].is_bent());
}

#[test]
fn a_drawing_goes_in_the_file_and_comes_back() {
    let mut state = EditorState::default();
    draw_bitten(&mut state);
    state.add_widget(&SvgReader::read(ROBOT).unwrap(), pos2(600.0, 200.0));
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let file: DiagramFile = serde_json::from_str(&text).unwrap();
    assert_eq!(&file.into_draft().unwrap().diagram, state.diagram());
    for wrong in [
        text.replace("[0.0,0.0]", "[1e30,0.0]"),
        text.replacen("contours\":[{", "contours\":[{\"knots\":[]},{", 1),
    ] {
        let file: DiagramFile = serde_json::from_str(&wrong).unwrap();
        assert_eq!(file.into_draft().map(|_| ()), Err(Failure::Unreadable));
    }
}

#[test]
fn an_svg_comes_in_parts_with_their_names_and_colors() {
    let robot = SvgReader::read(ROBOT).unwrap();
    let names: Vec<_> = robot.shapes().iter().map(|shape| shape.name.as_str()).collect();
    let expected = ["antenna", "light", "head", "eyes", "eyes", "smile", "body", "heart"];
    assert_eq!(names, expected);
    let paint = |index: usize| robot.shapes()[index].drawing.as_ref().unwrap().paint().unwrap();
    assert_eq!(paint(1).fill, Some([242, 80, 48, 255]));
    assert_eq!((paint(0).fill, paint(0).line), (None, Some([35, 34, 46, 255])));
    // The head is over the body, and both are where the file says.
    let [head, body] = [2, 6].map(|index| robot.shapes()[index].frame);
    assert!(head.bottom() < body.top() && (head.center().x - body.center().x).abs() < 0.5);
}

#[test]
fn what_is_not_a_good_svg_says_so() {
    for text in ["<svg", "<svg xmlns='http://www.w3.org/2000/svg'></svg>", "hello"] {
        assert_eq!(SvgReader::read(text).map(|_| ()), Err(Failure::NotPicture), "{text}");
    }
    assert!(!SvgReader::is_svg("a < b <svg"));
}

#[test]
fn a_file_of_the_computer_is_never_opened_from_an_svg() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("secret.png");
    let picture = crate::helpers::sample_picture::sunset(8, 8, image::ImageFormat::Png);
    std::fs::write(&path, picture).unwrap();
    let text = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink">
        <image xlink:href="{}" width="8" height="8"/><rect width="9" height="9"/></svg>"#,
        path.display()
    );
    let parts = SvgReader::read(&text).unwrap();
    assert_eq!(parts.shapes().len(), 1, "only the square");
}

#[test]
fn a_path_with_curves_of_two_kinds_is_the_same_line() {
    let path = kurbo::BezPath::from_svg("M0 0 Q50 100 100 0 C120 0 120 40 100 40 L0 40 Z").unwrap();
    let contours: Vec<Contour> = DrawingMaker::from_path(&path);
    assert_eq!(contours.len(), 1);
    assert!(contours[0].is_closed && contours[0].knots.len() == 4);
    let (_, frame) = DrawingMaker::fit(&contours, None).unwrap();
    let right: Pos2 = frame.right_bottom();
    assert!((right.x - 115.0).abs() < 0.1 && (right.y - 50.0).abs() < 0.1, "{frame:?}");
}

#[test]
fn the_pen_draws_with_clicks_and_closes_on_the_first_point() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_editor();
    harness.get_by_label(texts.editor_drawing).scroll_to_me();
    harness.run();
    harness.get_by_label(texts.editor_drawing).click();
    harness.run();
    let at = [pos2(300.0, 200.0), pos2(460.0, 200.0), pos2(380.0, 330.0), pos2(300.0, 200.0)];
    for place in at {
        harness.hover_at(place);
        harness.run();
        harness.drag_at(place);
        harness.run();
        harness.drop_at(place);
        // Slow enough for two clicks not to be a double one.
        harness.run_steps(20);
    }
    let editor = harness.state().editor();
    assert!(editor.pen().is_none());
    let shape = editor.single_shape().unwrap();
    let contours = editor.contours(shape.id).unwrap();
    assert!(contours[0].is_closed && contours[0].knots.len() == 3, "{contours:?}");
}

#[test]
fn the_keyboard_can_do_everything_with_the_points() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_selected();
    harness.key_press(Key::F4);
    harness.run();
    let count = |harness: &crate::helpers::AppHarness| {
        let editor = harness.state().editor();
        editor.contours(editor.points().unwrap().id).unwrap()[0].knots.len()
    };
    let was = count(&harness);
    harness.get_by_label(&texts.editor_point("1")).focus();
    harness.run();
    harness.key_press(Key::Insert);
    harness.run();
    assert_eq!(count(&harness), was + 1);
    let frame = |harness: &crate::helpers::AppHarness| {
        harness.state().editor().single_shape().unwrap().frame
    };
    let before = frame(&harness);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowUp);
    harness.run();
    assert!(frame(&harness).top() < before.top());
    harness.key_press(Key::Delete);
    harness.run();
    assert_eq!(count(&harness), was);
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().editor().points().is_none());
}
