//! Photos: brought, cut, resized, copied and kept in the file.

use std::sync::Arc;

use egui::{Color32, ColorImage, Event, Modifiers, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use image::ImageFormat;
use yuragi::core::errors::Failure;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiCanvas;
use yuragi::features::editor::{
    Diagram, DiagramFile, EditorState, Grip, PictureReader, PictureSource, ShapeKind,
};

use crate::helpers::fake_files::FakeFiles;
use crate::helpers::sample_picture::{sample_picture, sunset, wait_pictures};
use crate::helpers::{AppHarness, Scene};

fn photos(harness: &AppHarness) -> usize {
    let shapes = harness.state().editor().diagram().shapes();
    shapes.iter().filter(|shape| shape.picture.is_some()).count()
}

#[test]
fn a_photo_that_fits_is_kept_as_it_came() {
    for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
        let bytes = sunset(60, 40, format);
        let picture = PictureReader::read(bytes.clone()).unwrap();
        assert_eq!((picture.bytes(), picture.size()), (bytes.as_slice(), [60, 40]));
    }
}

#[test]
fn a_huge_photo_becomes_smaller_with_its_proportion() {
    let most = YuragiCanvas::PICTURE_PIXELS;
    let picture = PictureReader::read(sunset(2 * most, most, ImageFormat::Jpeg)).unwrap();
    assert_eq!(picture.size(), [most, most / 2]);
    assert!(PictureReader::pixels(&picture).is_some());
}

#[test]
fn what_is_not_a_photo_says_so() {
    let mut broken = sunset(60, 40, ImageFormat::Png);
    broken.truncate(90);
    for bytes in [b"a letter".to_vec(), Vec::new(), broken] {
        assert_eq!(PictureReader::read(bytes), Err(Failure::NotPicture));
    }
}

#[test]
fn a_photo_goes_in_the_file_once_and_comes_back() {
    let mut state = EditorState::default();
    let id = state.add_picture(sample_picture(), pos2(0.0, 0.0));
    state.duplicate_selection();
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let size = sample_picture().bytes().len();
    assert!(text.len() < size * 2, "the copy does not repeat its bytes");
    let file: DiagramFile = serde_json::from_str(&text).unwrap();
    let back = file.into_draft().unwrap().diagram;
    assert_eq!(&back, state.diagram());
    assert_eq!(back.shape(id).unwrap().picture, Some(sample_picture()));
}

#[test]
fn a_file_without_its_photo_is_refused() {
    let shape = r#""id":1,"kind":"picture","x":0,"y":0,"width":9,"height":9"#;
    for (shape, pictures) in [
        (shape.to_owned(), "[]"),
        (format!(r#"{shape},"picture":0"#), "[]"),
        (format!(r#"{shape},"picture":0"#), r#"["????"]"#),
        (format!(r#"{shape},"picture":0"#), r#"["aGVsbG8="]"#),
    ] {
        let text = format!(r#"{{"version":3,"shapes":[{{{shape}}}],"pictures":{pictures}}}"#);
        let file: DiagramFile = serde_json::from_str(&text).unwrap();
        assert_eq!(file.into_draft().map(|_| ()), Err(Failure::Unreadable), "{text}");
    }
}

#[test]
fn a_corner_keeps_the_proportion_and_an_edge_cuts() {
    let mut state = EditorState::default();
    let id = state.add_picture(sample_picture(), pos2(0.0, 0.0));
    let was = state.diagram().shape(id).unwrap().frame;
    let resize = |state: &mut EditorState, grip: Grip, by| {
        state.start_resize(id, grip, was.max);
        state.drag_to(was.max + by, true, false);
        state.finish_gesture(was.max + by, None);
        let frame = state.diagram().shape(id).unwrap().frame;
        state.undo();
        frame
    };
    let corner = resize(&mut state, Grip { x: 1, y: 1 }, vec2(96.0, 0.0));
    assert!((corner.aspect_ratio() - was.aspect_ratio()).abs() < 0.01);
    let edge = resize(&mut state, Grip { x: 1, y: 0 }, vec2(96.0, 0.0));
    assert_eq!(edge.size(), was.size() + vec2(96.0, 0.0));
}

#[test]
fn a_photo_takes_the_figure_of_a_circle_and_undo_gives_it_back() {
    let mut state = EditorState::default();
    let id = state.add_picture(sample_picture(), pos2(0.0, 0.0));
    state.set_cut(id, ShapeKind::Ellipse);
    let shape = state.diagram().shape(id).unwrap();
    assert!(shape.kind == ShapeKind::Ellipse && shape.picture.is_some());
    state.undo();
    assert_eq!(state.diagram().shape(id).unwrap().kind, ShapeKind::Picture);
    let next = state.add_neighbor(id, yuragi::features::editor::Side::Right).unwrap();
    assert_eq!(state.diagram().shape(next).unwrap().kind, ShapeKind::Rounded, "no empty photo");
}

#[test]
fn the_button_of_the_panel_asks_for_a_file() {
    let files = FakeFiles::default();
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("sea.png");
    std::fs::write(&path, sunset(60, 40, ImageFormat::Png)).unwrap();
    files.will_choose_file(path.to_str().unwrap());
    let mut harness = Scene::default().open_files(files);
    let texts = AppLanguage::English.texts();
    harness.get_by_label(texts.welcome_start).click();
    harness.run();
    let tile = harness.get_by_label(texts.editor_picture);
    tile.scroll_to_me();
    harness.run();
    harness.get_by_label(texts.editor_picture).click();
    harness.run();
    wait_pictures(&mut harness);
    assert_eq!(photos(&harness), 1);
}

#[test]
fn a_photo_from_another_program_is_pasted() {
    let mut harness = Scene::default().open_editor();
    let pixels = ColorImage::filled([40, 20], Color32::from_rgb(200, 40, 40));
    harness.event(Event::PasteImage(Arc::new(pixels)));
    harness.step();
    wait_pictures(&mut harness);
    assert_eq!(photos(&harness), 1);
    harness.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    harness.run();
    assert_eq!(harness.state().editor().diagram(), &Diagram::default());
}

#[test]
fn a_bad_photo_tells_the_person() {
    let mut harness = Scene::default().open_editor();
    let ctx = harness.ctx.clone();
    let source = PictureSource::File("nothing.png".into());
    harness.state_mut().editor_mut().arrivals.bring(&ctx, source, None);
    wait_pictures(&mut harness);
    let message = Failure::NotPicture.message(AppLanguage::English.texts());
    assert!(harness.query_by_label(message).is_some());
    assert_eq!(photos(&harness), 0);
}
