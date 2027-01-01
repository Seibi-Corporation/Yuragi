//! The cards of technologies, and the logos of a person.

use egui::{Color32, Context, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::errors::Failure;
use yuragi::core::platform::Downloader;
use yuragi::features::editor::{
    DiagramRepository, EditorState, FileDiagramRepository, FileLogoRepository, ImageTracer, Label,
    LibraryNotice, LogoDesk, PackRepository, PackShelf, PanelGroup, SvgReader, TECHS, Tech,
    TechKind, TechMove, picture_of, techs,
};

use crate::helpers::Scene;
use crate::helpers::fake_files::FakeFiles;
use crate::helpers::sample_logos::{logos, logos_file};

#[test]
fn each_technology_is_once_and_every_kind_has_some() {
    let mut names: Vec<_> = TECHS.iter().map(|(name, ..)| name.to_lowercase()).collect();
    names.sort();
    assert!(names.windows(2).all(|pair| pair[0] != pair[1]));
    for kind in TechKind::ALL {
        assert!(TECHS.iter().filter(|(_, one, _)| *one == kind).count() >= 5, "{kind:?}");
    }
    assert!(TECHS.iter().all(|(name, kind, _)| Tech::new(name, *kind).is_right()));
    let found: Vec<_> = techs("sql").map(|(name, ..)| *name).collect();
    assert!(found.contains(&"PostgreSQL") && found.contains(&"SQLite") && found.len() < 10);
}

#[test]
fn a_logo_is_found_by_the_names_that_packs_use() {
    let pack = logos();
    assert_eq!(pack.count(), 4, "python is there once");
    for name in ["Node.js", "C++", "Python", "AWS", "python"] {
        assert!(pack.find(name).is_some(), "{name}");
    }
    for name in ["C", "C#", "Rust", "", "Ana"] {
        assert!(pack.find(name).is_none(), "{name}");
    }
    let (ink, white) = (Color32::from_rgb(9, 90, 30), Color32::WHITE);
    let fills = |name: &str| -> Vec<_> {
        let logo = pack.find(name).unwrap().draw(ink, white).unwrap();
        let drawings = logo.shapes().iter().filter_map(|shape| shape.drawing.clone());
        drawings.map(|drawing| drawing.paint().unwrap().fill.unwrap()).collect()
    };
    assert!(
        fills("C++").iter().all(|fill| *fill == ink.to_array()),
        "black would not be seen in the dark"
    );
    assert!(fills("Node.js").iter().all(|fill| *fill == [0x5f, 0xa0, 0x4e, 255]), "its color");
    let light = pack.find("Node.js").unwrap().draw(ink, Color32::from_rgb(100, 165, 80)).unwrap();
    let paint = light.shapes()[0].drawing.as_ref().unwrap().paint().unwrap();
    assert_eq!(paint.fill, Some(ink.to_array()), "over a card like it, it would not be seen");
    assert!(fills("Python").iter().all(|fill| *fill != ink.to_array()), "its colors stay");
}

#[test]
fn the_logos_stay_in_the_computer_and_never_in_the_diagram() {
    let folder = tempfile::tempdir().unwrap();
    let path = logos_file(folder.path());
    let own = folder.path().join("own").join("logos.json");
    let repository = FileLogoRepository::new(Some(own.clone()));
    assert!(repository.load().is_none());
    let pack = repository.bring(&path).unwrap();
    repository.keep(&pack).unwrap();
    assert_eq!(repository.load(), Some(pack), "the next time that the app opens");
    std::fs::write(folder.path().join("a.zip"), "words").unwrap();
    let wrong = repository.bring(&folder.path().join("a.zip"));
    assert_eq!(wrong, Err(Failure::NoLogos));
    assert!(own.exists(), "the good one stays");
    repository.forget();
    assert!(!own.exists());

    let mut state = EditorState::default();
    let id = state.add_tech(Tech::new("Python", TechKind::Language), pos2(0.0, 0.0));
    state.set_tech(id, Tech { movement: TechMove::Waves, ..Tech::new("Python", TechKind::Ai) });
    let file = folder.path().join("a.yuragi");
    let repository = FileDiagramRepository::new(None);
    repository.save(&file, state.diagram()).unwrap();
    assert_eq!(&repository.open(&file).unwrap(), state.diagram());
    assert!(!std::fs::read_to_string(&file).unwrap().contains("2f8f6b"));
}

#[test]
fn a_person_finds_a_card_and_brings_the_logos() {
    let folder = tempfile::tempdir().unwrap();
    let files = FakeFiles::default();
    files.will_choose_file(logos_file(folder.path()).to_str().unwrap());
    let scene = Scene { size: vec2(1024.0, 1400.0), ..Scene::default() };
    let mut harness = scene.open_files(files);
    harness.get_by_label("Start drawing").click();
    harness.run();
    harness.state_mut().editor_mut().panel = PanelGroup::Techs;
    harness.state_mut().editor_mut().tech_search = "post".into();
    let repository = FileLogoRepository::new(None);
    harness.state_mut().library_mut().logos = PackShelf::load(Box::new(repository));
    harness.run();
    harness.get_by_label("PostgreSQL").click();
    harness.run();
    let editor = harness.state().editor();
    let tech = editor.single_shape().unwrap().tech.clone().unwrap();
    assert_eq!((tech.name.as_str(), tech.kind), ("PostgreSQL", TechKind::Database));
    // One that the list does not have.
    harness.state_mut().editor_mut().tech_search = "Mi servidor".into();
    harness.run();
    harness.get_by_label("Mi servidor").click();
    harness.run();
    assert_eq!(harness.state().editor().diagram().shapes().len(), 2);
    harness.get_by_label("Use my logos").click();
    harness.run();
    assert_eq!(harness.state().library().notice(), Some(&LibraryNotice::Logos(4)));
}

/// A square of one color, and inside a figure of two.
fn picture(path: &std::path::Path) {
    let picture = image::RgbaImage::from_fn(96, 96, |x, y| {
        let is_in = (24..72).contains(&x) && (24..72).contains(&y);
        image::Rgba(match (is_in, x < 48) {
            (false, _) => [250, 250, 250, 255],
            (true, true) => [30, 90, 160, 255],
            (true, false) => [200, 60, 40, 255],
        })
    });
    picture.save(path).unwrap();
}

#[test]
fn a_picture_becomes_an_svg_without_its_background() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.png");
    picture(&path);
    let svg = ImageTracer::read(&std::fs::read(&path).unwrap()).unwrap();
    assert!(SvgReader::is_svg(&svg));
    let parts = SvgReader::read(&svg).unwrap();
    let bounds = parts.bounds().unwrap();
    let proportion = bounds.width() / bounds.height();
    assert!((proportion - 1.0).abs() < 0.1, "only the figure: {bounds:?}");
    let fills = parts.shapes().iter().filter_map(|one| one.drawing.as_ref()?.paint()?.fill);
    assert!(fills.clone().count() >= 2, "both of its colors");
    assert!(fills.clone().all(|fill| fill[..3].iter().any(|part| *part < 200)), "no background");
    assert_eq!(ImageTracer::read(b"words"), Err(Failure::NotPicture));
}

#[test]
fn a_card_gets_its_own_logo_and_a_new_pack_does_not_take_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.png");
    picture(&path);
    let files = FakeFiles::default();
    files.will_choose_file(path.to_str().unwrap());
    let scene = Scene { size: vec2(1024.0, 1400.0), ..Scene::default() };
    let mut harness = scene.open_files(files);
    harness.get_by_label("Start drawing").click();
    harness.run();
    let repository = FileLogoRepository::new(Some(folder.path().join("logos.json")));
    harness.state_mut().library_mut().logos = PackShelf::load(Box::new(repository));
    let editor = harness.state_mut().editor_mut();
    editor.add_tech(Tech::new("SQL", TechKind::Language), pos2(0.0, 0.0));
    harness.run();
    harness.get_by_label("Choose its logo").click();
    harness.run();
    let library = harness.state_mut().library_mut();
    assert_eq!(library.notice(), Some(&LibraryNotice::Logo("SQL".into())));
    library.bring_logos(&logos_file(folder.path()));
    let pack = library.logos.pack().unwrap();
    assert!(pack.find("SQL").is_some() && pack.find("Python").is_some());
}

/// The internet of the tests.
struct FakeNet(Option<Result<Vec<u8>, Failure>>, bool);

impl Downloader for FakeNet {
    fn start(&mut self, _ctx: &Context, address: &'static str) {
        assert!(address.starts_with("https://"));
        self.1 = true;
    }

    fn is_busy(&self) -> bool {
        self.1
    }

    fn answer(&mut self) -> Option<Result<Vec<u8>, Failure>> {
        if self.1 { self.0.take().inspect(|_| self.1 = false) } else { None }
    }
}

#[test]
fn the_logos_only_come_from_the_internet_when_they_are_asked_for() {
    let folder = tempfile::tempdir().unwrap();
    let bytes = std::fs::read(logos_file(folder.path())).unwrap();
    let answers = [
        (Ok(bytes), LibraryNotice::Logos(4)),
        (Err(Failure::NoInternet), LibraryNotice::Failed(Failure::NoInternet)),
    ];
    for (answer, notice) in answers {
        let scene = Scene { size: vec2(1024.0, 1400.0), ..Scene::default() };
        let mut harness = scene.open_editor();
        harness.state_mut().editor_mut().panel = PanelGroup::Techs;
        let desk = LogoDesk::new(Box::new(FakeNet(Some(answer), false)));
        harness.state_mut().library_mut().logo_desk = desk;
        harness.run();
        assert_eq!(harness.state().library().notice(), None);
        harness.get_by_label("Get real logos").click();
        harness.run();
        assert_eq!(harness.state().library().notice(), Some(&notice));
    }
}

#[test]
fn every_thing_of_a_system_has_its_own_drawing() {
    let ink = Color32::from_rgb(1, 2, 200);
    let theme = yuragi::core::theme::YuragiTheme::Light;
    let mut seen = Vec::new();
    for label in Label::THINGS {
        let file = picture_of(label);
        let parts = file.draw(ink, file.swatch.colors(theme), Color32::WHITE);
        assert!(parts.shapes().len() >= 2, "{label:?}");
        let fills: Vec<_> = parts.shapes().iter().map(|shape| shape.drawing.clone()).collect();
        assert!(!seen.contains(&fills), "{label:?} looks as another one");
        seen.push(fills);
        let bounds = parts.bounds().unwrap();
        assert!(bounds.width() > 15.0 && bounds.height() > 15.0, "{label:?}: {bounds:?}");
    }
}
