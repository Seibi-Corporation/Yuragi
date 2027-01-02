//! The drawing out of the app: an image, an SVG, a PDF and an animation.

use egui::{Pos2, Rect, pos2, vec2};
use image::codecs::gif::GifDecoder;
use image::{AnimationDecoder as _, GenericImageView as _};
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::{YuragiFonts, YuragiTheme};
use yuragi::features::editor::{
    Background, Beat, Cube, CubeKind, Diagram, EditorState, Example, ExportKind, ExportLooks,
    ExportOrder, Fade, FilmCamera, FilmOrder, FilmPiece, Recipe, ShapeKind, StillCamera, StoryKind,
    Tech, TechKind, TrickKind, VideoProgress,
};

use crate::helpers::beat_scenes::draw_beats;
use crate::helpers::code_scenes::draw_code;
use crate::helpers::sample_drawing::draw_bitten;
use crate::helpers::sample_picture::sample_picture;
use crate::helpers::sample_uml::draw_uml;

fn looks() -> ExportLooks {
    let texts = AppLanguage::Spanish.texts();
    ExportLooks { theme: YuragiTheme::Light, texts, pack: None, logos: None }
}

fn order(kind: ExportKind, pages: Vec<Diagram>) -> ExportOrder {
    let pages = pages.into_iter().map(|page| ("Ventas".to_owned(), page)).collect();
    ExportOrder { kind, pages, size: 2.0, ..ExportOrder::default() }
}

/// Something of each kind: words, a photo, a block, a drawing and a card.
fn mixed() -> Diagram {
    let mut state = EditorState::default();
    draw_bitten(&mut state);
    state.add_picture(sample_picture(), pos2(560.0, 0.0));
    state.add_cube(Cube::new(CubeKind::Lever), pos2(0.0, 200.0));
    state.add_tech(Tech::new("PostgreSQL", TechKind::Database), pos2(0.0, 400.0));
    state.add_story(StoryKind::Binary, pos2(1100.0, 100.0));
    let id = state.add_shape(ShapeKind::Diamond, pos2(200.0, 0.0));
    state.start_text(id, Some("¿Listo? ✔ <ok> & más".to_owned()));
    state.finish_text(0.0);
    state.diagram().clone()
}

/// Figures with round colors, and a cylinder with its own.
fn colored() -> Diagram {
    let mut state = EditorState::default();
    let kinds = [ShapeKind::Ellipse, ShapeKind::Rounded, ShapeKind::Cylinder, ShapeKind::Diamond];
    for (index, kind) in (0..4_u8).zip(kinds) {
        let id = state.add_shape(kind, pos2(f32::from(index) * 200.0, 0.0));
        state.select([id]);
        let middle = if index % 2 == 0 { [0.35, 0.3] } else { [0.5, 0.5] };
        state.repaint(YuragiTheme::Light, |paint| {
            paint.fill = Some([255, 236, 200, 255]);
            let to = [217, 74, 43, if index == 3 { 90 } else { 255 }];
            paint.fade = Some(Fade { to, degrees: 0.0, round: Some(middle) });
        });
    }
    state.diagram().clone()
}

#[test]
fn a_round_fade_is_the_same_in_every_file() {
    let picture = written(&order(ExportKind::Png, vec![colored()]), "png");
    let picture = image::load_from_memory(&picture).unwrap().to_rgba8();
    let code = String::from_utf8(written(&order(ExportKind::Svg, vec![colored()]), "svg")).unwrap();
    assert_eq!(code.matches("<radialGradient").count(), 4);
    assert!(written(&order(ExportKind::Pdf, vec![colored()]), "pdf").len() > 1000);
    // The second one: light in its middle, and darker toward its corner.
    let page = colored();
    let (bounds, frame) = (page.bounds().unwrap(), page.shapes()[1].frame);
    let red = |place: egui::Pos2| {
        let at = (place - bounds.min) * 2.0 + egui::Vec2::splat(50.0);
        i32::from(picture.get_pixel(at.x as u32, at.y as u32)[1])
    };
    let (middle, near) = (red(frame.center()), red(frame.center().lerp(frame.min, 0.45)));
    let far = red(frame.center().lerp(frame.min, 0.85));
    assert!(middle > near + 30 && near > far + 30, "{middle} {near} {far}");
}

#[test]
#[ignore = "it writes files, to look at them"]
fn files_to_look_at() {
    let folder = std::path::Path::new("build/exports");
    std::fs::create_dir_all(folder).expect("a folder");
    let texts = AppLanguage::Spanish.texts();
    let mut pages: Vec<_> = Example::ALL.map(|example| example.content(texts)).into();
    let mut state = EditorState::default();
    draw_uml(&mut state);
    pages.push(state.diagram().clone());
    pages.push(mixed());
    pages.push(colored());
    for (index, page) in pages.into_iter().enumerate() {
        for (kind, ending) in
            [(ExportKind::Png, "png"), (ExportKind::Svg, "svg"), (ExportKind::Pdf, "pdf")]
        {
            let path = folder.join(format!("{index}.{ending}"));
            StillCamera::write(&order(kind, vec![page.clone()]), &looks(), &path, &|_| {})
                .expect("a file");
        }
    }
}

fn written(order: &ExportOrder, ending: &str) -> Vec<u8> {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("drawing").with_extension(ending);
    StillCamera::write(order, &looks(), &path, &|_| {}).expect("a file");
    std::fs::read(path).expect("the file")
}

fn one_box() -> Diagram {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Rectangle, pos2(900.0, -300.0));
    state.start_text(id, Some("Ventas & más".to_owned()));
    state.finish_text(0.0);
    state.diagram().clone()
}

#[test]
fn an_image_has_only_the_drawing() {
    let page = one_box();
    let size = page.bounds().expect("a box").size();
    let mut order = order(ExportKind::Png, vec![page]);
    let seen = image::load_from_memory(&written(&order, "png")).expect("an image");
    // Two pixels for each point, with its margin and its line.
    let wide = f64::from(seen.width()) / 2.0 - f64::from(size.x);
    assert!((48.0..54.0).contains(&wide), "{wide}");
    assert_eq!(seen.get_pixel(0, 0)[3], 255);
    order.is_clear = true;
    let clear = image::load_from_memory(&written(&order, "png")).expect("an image");
    assert_eq!(clear.dimensions(), seen.dimensions());
    assert_eq!(clear.get_pixel(0, 0)[3], 0);
    assert_eq!(clear.get_pixel(seen.width() / 2, seen.height() / 4)[3], 255);
}

#[test]
fn a_photo_is_there_and_not_the_place_where_it_goes() {
    let mut state = EditorState::default();
    state.add_picture(sample_picture(), pos2(0.0, 0.0));
    let order = order(ExportKind::Png, vec![state.diagram().clone()]);
    let seen = image::load_from_memory(&written(&order, "png")).expect("an image");
    let colors: std::collections::BTreeSet<_> = seen.pixels().map(|(.., color)| color.0).collect();
    assert!(colors.len() > 100, "{}", colors.len());
}

#[test]
fn an_svg_has_real_words_and_real_lines() {
    let code = written(&order(ExportKind::Svg, vec![mixed()]), "svg");
    let code = String::from_utf8(code).expect("a text");
    assert!(code.contains("<title>Ventas</title>"));
    assert!(code.contains("&lt;ok></text>"), "the signs are written as they have to be");
    assert!(code.contains("@font-face"));
    assert!(code.contains("<image"), "a photo is still a photo");
    // The bite of the drawing is a curve, and not many small lines.
    let bitten = code.lines().filter(|line| line.contains("stroke-linejoin"));
    assert!(bitten.clone().any(|line| line.contains(" C")));
    assert!(bitten.clone().all(|line| line.len() < 1000));
    let tree = usvg::Tree::from_str(&code, &usvg::Options::default(), &usvg::Resolvers::default())
        .expect("it is right");
    assert!(tree.root().has_children());
}

#[test]
fn a_pdf_has_a_page_for_each_one() {
    let mut empty = order(ExportKind::Pdf, vec![one_box(), Diagram::default(), mixed()]);
    let file = written(&empty, "pdf");
    assert!(file.starts_with(b"%PDF"));
    let count = |file: &[u8]| {
        String::from_utf8_lossy(file).matches("/Type/Page/").count()
            + String::from_utf8_lossy(file).matches("/Type /Page\n").count()
    };
    assert_eq!(count(&file), 2, "an empty page has nothing to show");
    assert!(file.len() < 200_000, "{}", file.len());
    empty.pages.truncate(1);
    assert_eq!(count(&written(&empty, "pdf")), 1);
}

#[test]
fn an_animation_moves_and_lasts_as_the_film() {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Rounded, pos2(0.0, 0.0));
    state.select([id]);
    state.add_to_film();
    state.add_clip(Recipe::Trick(TrickKind::Confetti));
    state.set_film_seconds(1.0);
    let order = FilmOrder::gif(state.diagram().clone(), looks(), 240.0);
    assert_eq!(order.size.width.max(order.size.height), 240);
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("drawing.gif");
    FilmCamera::write(&order, &path, &VideoProgress::default(), || {}).expect("a file");
    let file = std::io::BufReader::new(std::fs::File::open(path).expect("the file"));
    let frames = GifDecoder::new(file).expect("a gif").into_frames();
    let frames = frames.collect_frames().expect("its pictures");
    assert!(frames.len() > 10, "{}", frames.len());
    let lasts: f32 = frames
        .iter()
        .map(|one| {
            let (up, down) = one.delay().numer_denom_ms();
            up as f32 / down as f32
        })
        .sum();
    assert!((900.0..1100.0).contains(&lasts), "{lasts}");
    assert!(frames.iter().any(|one| one.buffer() != frames[0].buffer()));
}

#[test]
fn a_video_has_the_camera_and_the_words_of_the_moments() {
    let mut state = EditorState::default();
    state.set_view(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0)));
    let ids = draw_beats(&mut state);
    let pictures = |page| {
        let mut camera = FilmCamera::new(&FilmOrder::gif(page, looks(), 240.0));
        for _ in 0..40 {
            camera.next_picture();
        }
        camera.next_picture().0.to_vec()
    };
    let seen = pictures(state.diagram().clone());
    let mut changed = |edit: fn(&mut Beat)| {
        for id in ids {
            state.select_piece(Some(FilmPiece::Beat(id)));
            state.change_beat(edit);
        }
        let other = pictures(state.diagram().clone());

        seen.iter().zip(&other).filter(|(one, other)| one != other).count()
    };
    // Each change stays for the next one.
    let mut kept = 0;
    assert_eq!(changed(|beat| beat.note.clear()), kept, "the notes are only for who presents");
    for edit in [|beat: &mut Beat| beat.words.clear(), |beat: &mut Beat| beat.view = None] {
        let now = changed(edit);
        assert!(now > kept + 100, "{now}");
        kept = now;
    }
}

#[test]
fn a_story_goes_out_alone_and_tells_itself() {
    let mut state = EditorState::default();
    state.add_story(StoryKind::Binary, pos2(0.0, 0.0));
    let page = state.diagram().clone();
    let code = written(&order(ExportKind::Svg, vec![page.clone()]), "svg");
    let code = String::from_utf8(code).expect("a text");
    assert!(!code.contains("0 de"), "its count is for who presses its buttons");
    assert!(!code.contains(">Búsqueda binaria<"));
    let order = FilmOrder::gif(page, looks(), 240.0);
    let mut camera = FilmCamera::new(&order);
    let first = camera.next_picture().0.to_vec();
    let all = FilmCamera::pictures(&order);
    assert!(all > 60, "{all}");
    for _ in 0..all / 2 {
        camera.next_picture();
    }
    assert_ne!(camera.next_picture().0, first);
}

#[test]
fn a_hand_and_some_code_take_their_letters_with_them() {
    let mut state = EditorState::default();
    draw_code(&mut state);
    let draw = |state: &EditorState, kind, ending| {
        written(&order(kind, vec![state.diagram().clone()]), ending)
    };
    let svg = |state: &EditorState| {
        String::from_utf8(draw(state, ExportKind::Svg, "svg")).expect("a text")
    };
    let usual = svg(&state);
    assert!(usual.contains("Hack") && !usual.contains("Patrick Hand"));
    state.set_background(Background { is_hand: true, ..Background::default() });
    let by_hand = svg(&state);
    assert!(by_hand.contains("Hack") && by_hand.contains("Patrick Hand"));
    usvg::Tree::from_str(&by_hand, &usvg::Options::default(), &usvg::Resolvers::default())
        .expect("it is right");
    assert!(draw(&state, ExportKind::Pdf, "pdf").starts_with(b"%PDF"));
}

#[test]
fn the_letters_of_every_language_are_in_the_pdf() {
    for (words, language) in [("図を描く", "ja"), ("画图", "zh"), ("그림", "ko"), ("Схема", "ru")]
    {
        let sign = words.chars().next().unwrap();
        // A computer can have no font for them.
        if YuragiFonts::find(sign, language).is_none() {
            continue;
        }
        let size = |words: &str| {
            let mut state = EditorState::default();
            let id = state.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
            state.start_text(id, Some(words.to_owned()));
            state.finish_text(0.0);
            written(&order(ExportKind::Pdf, vec![state.diagram().clone()]), "pdf").len()
        };
        // Each letter takes its room in the file: lost ones take nothing.
        assert!(size(words) > size("") + 1000, "{language}");
    }
}
