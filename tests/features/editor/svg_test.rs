//! The code of a drawing: what is written, and what comes back from it.

use egui::{Event, Key, Modifiers, Rect, Role, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::{YuragiSwatch, YuragiTheme};
use yuragi::features::editor::{
    DrawingMaker, EditorState, Fade, ObjectId, Paint, Shape, ShapeKind, SvgProblem, SvgReader,
    SvgWriter, Turning,
};

use crate::helpers::Scene;

const LIGHT: YuragiTheme = YuragiTheme::Light;
const RED: [u8; 4] = [200, 30, 40, 255];
const BLUE: [u8; 4] = [20, 60, 220, 128];

fn paint_of(shape: &Shape) -> Option<Paint> {
    shape.drawing.as_ref()?.paint()
}

fn with(kind: ShapeKind) -> (EditorState, ObjectId) {
    let mut state = EditorState::default();
    let id = state.add_shape(kind, pos2(200.0, 120.0));
    state.select([id]);
    (state, id)
}

/// Opens the code, changes it, and uses it.
fn rewrite(state: &mut EditorState, change: impl Fn(&str) -> String) {
    state.open_svg(LIGHT, "");
    let open = state.svg_mut().unwrap();
    open.text = change(&open.text);
    open.go_on();
    assert_eq!(open.problem(), None, "{}", open.text);
    state.use_svg();
    assert!(state.svg().is_none());
}

#[test]
fn every_figure_comes_back_as_it_was() {
    for kind in ShapeKind::FIGURES {
        let (state, id) = with(kind);
        let shape = state.diagram().shape(id).unwrap();
        if !SvgWriter::can_write(shape) {
            continue;
        }
        let (code, corner) = SvgWriter::write([shape], LIGHT);
        let (parts, size) = SvgReader::parts(&code).unwrap();
        assert!(size.x >= shape.frame.width() && size.y >= shape.frame.height());
        let [part] = parts.as_slice() else { panic!("{kind:?}: {code}") };
        let frame = part.frame.translate(corner.to_vec2());
        let far = (frame.min - shape.frame.min).length() + (frame.max - shape.frame.max).length();
        assert!(far < 0.05, "{kind:?}: {frame:?} {:?}", shape.frame);
        let (was, now) =
            (DrawingMaker::contours(shape).unwrap(), DrawingMaker::contours(part).unwrap());
        assert_eq!(was[0].knots.len(), now[0].knots.len(), "{kind:?}");
    }
}

#[test]
fn a_color_that_becomes_another_one_goes_and_comes() {
    for degrees in [0.0, 30.0, 90.0, 200.0, -45.0] {
        let (mut state, id) = with(ShapeKind::Ellipse);
        state.repaint(LIGHT, |paint| {
            paint.fill = Some(RED);
            paint.fade = Some(Fade { to: BLUE, degrees, round: None });
            paint.follows_palette = false;
        });
        let (code, _) = SvgWriter::write([state.diagram().shape(id).unwrap()], LIGHT);
        let (parts, _) = SvgReader::parts(&code).unwrap();
        let paint = paint_of(&parts[0]).unwrap();
        let fade = paint.fade.unwrap();
        let near = |one: [u8; 4], two: [u8; 4]| {
            one.iter().zip(two).all(|(one, two)| one.abs_diff(two) <= 1)
        };
        assert!(near(paint.fill.unwrap(), RED) && near(fade.to, BLUE), "{degrees}: {paint:?}");
        let turned = (fade.degrees - degrees).rem_euclid(360.0);
        assert!(!(1.0..=359.0).contains(&turned), "{degrees}: {fade:?}");
    }
}

#[test]
fn the_colors_between_two_are_where_they_should() {
    let fade = Fade { to: [0, 0, 0, 255], degrees: 0.0, round: None };
    let white = [255; 4];
    assert_eq!(fade.at(white, vec2(0.0, 0.7)), white);
    assert_eq!(fade.at(white, vec2(1.0, 0.1)), [0, 0, 0, 255]);
    assert_eq!(fade.at(white, vec2(0.5, 0.5))[0], 128);
    // Three colors, in a drawing whose gradient begins further in.
    let code = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 10">
        <linearGradient id="a" x1="0.25" x2="0.75"><stop stop-color="#000"/>
        <stop offset="1" stop-color="#fff"/></linearGradient>
        <rect width="100" height="10" fill="url(#a)"/></svg>"##;
    let (parts, _) = SvgReader::parts(code).unwrap();
    let paint = paint_of(&parts[0]).unwrap();
    assert_eq!((paint.fill, paint.fade.unwrap().to), (Some([0, 0, 0, 255]), [255; 4]));
}

#[test]
fn words_come_as_figures_in_the_letters_of_the_app() {
    let code = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 50">
        <text x="10" y="30" font-family="Papyrus" font-size="20">Hola</text></svg>"#;
    let (parts, _) = SvgReader::parts(code).unwrap();
    assert!(!parts.is_empty());
    let all = parts.iter().map(|part| part.frame).reduce(Rect::union).unwrap();
    assert!(all.width() > 30.0 && all.min.x > 9.0 && all.max.y < 32.0, "{all:?}");
}

#[test]
fn what_is_wrong_says_where() {
    let problem = |code: &str| SvgReader::parts(code).map(|_| ()).unwrap_err();
    assert_eq!(
        problem("<svg xmlns='http://www.w3.org/2000/svg'>\n<path\n</svg>"),
        SvgProblem::Line(3)
    );
    let empty = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 9 9'></svg>";
    assert_eq!(problem(empty), SvgProblem::Empty);
}

#[test]
fn a_figure_that_changes_is_still_the_same_one() {
    let (mut state, id) = with(ShapeKind::Rectangle);
    let other = state.add_shape(ShapeKind::Ellipse, pos2(600.0, 120.0));
    state.select([id, other]);
    state.connect_selection();
    state.select([id]);
    let before = state.diagram().clone();
    // The same code changes nothing at all.
    rewrite(&mut state, ToOwned::to_owned);
    assert_eq!(state.diagram(), &before);
    let fill = YuragiSwatch::default().colors(LIGHT).fill.to_array();
    let fill = format!("#{:02x}{:02x}{:02x}", fill[0], fill[1], fill[2]);
    rewrite(&mut state, |code| {
        assert!(code.contains(&fill), "{code}");
        code.replace(&fill, "#c81e28")
    });
    let shape = state.diagram().shape(id).unwrap();
    assert_eq!(paint_of(shape).unwrap().fill, Some(RED));
    assert_eq!(state.diagram().connectors().len(), 1);
    // One more figure, and then only one.
    let circle = r##"<circle cx="40" cy="40" r="9" fill="#123456"/></svg>"##;
    rewrite(&mut state, |code| code.replace("</svg>", circle));
    assert_eq!(state.diagram().shapes().len(), 3);
    assert_eq!(state.selection().ids().len(), 2);
    rewrite(&mut state, |code| {
        let from = code.rfind("  <path").unwrap();
        [&code[..from], "</svg>"].concat()
    });
    assert_eq!(state.diagram().shapes().len(), 2);
    assert!(state.diagram().contains(id));
}

#[test]
fn only_what_changed_goes_to_the_others() {
    let (mut state, one) = with(ShapeKind::Rectangle);
    let two = state.add_shape(ShapeKind::Ellipse, pos2(600.0, 120.0));
    state.paint(&[two], YuragiSwatch::Green);
    state.select([one, two]);
    state.repaint(LIGHT, |paint| paint.width = 5.0);
    let [first, second] =
        [one, two].map(|id| paint_of(state.diagram().shape(id).unwrap()).unwrap());
    assert!((first.width - 5.0).abs() < f32::EPSILON && first.width == second.width);
    assert_ne!(first.fill, second.fill);
    state.undo();
    assert_eq!(state.diagram().shape(one).unwrap().kind, ShapeKind::Rectangle);
}

#[test]
fn four_quarters_are_a_whole_turn() {
    let (mut state, id) = with(ShapeKind::Parallelogram);
    let was = DrawingMaker::contours(state.diagram().shape(id).unwrap()).unwrap();
    state.turn(Turning::Right);
    let frame = state.diagram().shape(id).unwrap().frame;
    assert!(frame.height() > frame.width());
    for _ in 0..3 {
        state.turn(Turning::Right);
    }
    for turning in [Turning::Across, Turning::Across, Turning::Down, Turning::Down] {
        state.turn(turning);
    }
    let now = DrawingMaker::contours(state.diagram().shape(id).unwrap()).unwrap();
    for (was, now) in was[0].knots.iter().zip(&now[0].knots) {
        assert!(was.place().distance(now.place()) < 0.01);
    }
}

#[test]
fn a_new_drawing_is_written_with_the_keyboard() {
    let mut harness = Scene::default().open_editor();
    harness.get_by_label("From SVG code").scroll_to_me();
    harness.run();
    harness.get_by_label("From SVG code").click();
    harness.run();
    assert!(harness.state().editor().svg().unwrap().is_ready(), "the example");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    let code = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><circle cx="4" cy="4" r="3"/></svg>"#;
    harness.input_mut().events.push(Event::Text(code.into()));
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    harness.run();
    assert!(harness.state().editor().svg().is_none());
    assert_eq!(harness.state().editor().diagram().shapes().len(), 1);
}

#[test]
fn a_color_changes_with_the_arrows_and_by_its_code() {
    let texts = AppLanguage::Spanish.texts();
    let mut harness = Scene { language: AppLanguage::Spanish, ..Scene::default() }.open_paints();
    let color = |harness: &crate::helpers::AppHarness| {
        paint_of(harness.state().editor().selected_shapes().next().unwrap()).unwrap()
    };
    let was = color(&harness);
    let button = [texts.svg_from, ": #f4a259"].concat();
    harness.get_by_label(&button).scroll_to_me();
    harness.run();
    harness.get_by_label(&button).click();
    harness.run();
    harness.get_by_role_and_label(Role::Slider, texts.svg_light).focus();
    harness.run();
    for _ in 0..3 {
        harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
        harness.run();
    }
    let darker = color(&harness);
    let light =
        |paint: Paint| paint.fill.unwrap()[..3].iter().map(|one| u32::from(*one)).sum::<u32>();
    assert!(light(darker) < light(was), "{darker:?} {was:?}");
    assert_eq!(darker.fade, was.fade);
    // Escape closes the colors, and the figure is still selected.
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.query_by_label(texts.svg_light).is_none());
    assert!(!harness.state().editor().selection().is_empty());
}

#[test]
fn a_round_gradient_comes_and_goes_with_its_middle() {
    let code = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
        <radialGradient id="a" cx="0.3" cy="0.3" r="0.9899">
            <stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#000000"/>
        </radialGradient>
        <rect width="100" height="100" fill="url(#a)"/></svg>"##;
    let diagram = SvgReader::read(code).unwrap();
    let paint = diagram.shapes()[0].drawing.as_ref().unwrap().paint().unwrap();
    let fade = paint.fade.unwrap();
    let middle = fade.round.unwrap();
    assert!((middle[0] - 0.3).abs() < 0.01 && (middle[1] - 0.3).abs() < 0.01);
    assert_eq!(paint.fill, Some([255, 255, 255, 255]));
    assert!(fade.to[0] < 4, "{:?}", fade.to);
    let (again, _) =
        SvgWriter::write(diagram.shapes().iter().map(AsRef::as_ref), YuragiTheme::Light);
    assert!(again.contains(r#"cx="0.3""#) && again.contains("</radialGradient>"));
}

#[test]
fn a_cylinder_with_its_own_colors_keeps_its_lid() {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Cylinder, pos2(0.0, 0.0));
    state.select([id]);
    state.repaint(YuragiTheme::Light, |paint| paint.fill = Some([9, 9, 200, 255]));
    let drawing = state.diagram().shape(id).unwrap().drawing.clone().unwrap();
    let open = drawing.contours().iter().filter(|contour| !contour.is_closed);
    assert_eq!((drawing.contours().len(), open.count()), (2, 1));
}
