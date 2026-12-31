//! The textures that a person brings for the blocks.

use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use egui::{Color32, vec2};
use egui_kittest::kittest::Queryable as _;
use image::{ImageFormat, Rgba, RgbaImage};
use yuragi::core::errors::Failure;
use yuragi::core::platform::{Chosen, FileKind};
use yuragi::features::editor::{
    Cube, CubeKind, CubeLook, FileTextureRepository, LibraryNotice, PanelGroup, TextureRepository,
    TextureShelf, Way,
};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::helpers::Scene;
use crate::helpers::fake_files::FakeFiles;

/// One color above and another below, so a turn can be seen.
fn png(wide: u32, tall: u32, [above, below]: [[u8; 3]; 2]) -> Vec<u8> {
    let picture = RgbaImage::from_fn(wide, tall, |_, y| {
        let [r, g, b] = if y % wide < wide / 2 { above } else { below };
        Rgba([r, g, b, 255])
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

const RED: [u8; 3] = [200, 10, 10];
const BLUE: [u8; 3] = [10, 10, 200];

fn packed(folder: &Path, files: &[(&str, Vec<u8>)]) -> PathBuf {
    let path = folder.join("pack.zip");
    let mut zip = ZipWriter::new(File::create(&path).unwrap());
    for (name, bytes) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
    path
}

fn look(kind: CubeKind, way: Way) -> CubeLook {
    CubeLook::of(Cube { way, ..Cube::new(kind) }, 0, 0)
}

#[test]
fn a_pack_is_read_kept_and_forgotten() {
    let folder = tempfile::tempdir().unwrap();
    let block = "assets/minecraft/textures/block";
    let files = [
        (format!("{block}/stone.png"), png(32, 32, [RED, BLUE])),
        (format!("{block}/piston_side.png"), png(16, 16, [RED, BLUE])),
        // This one moves: four pictures, one under the other.
        (format!("{block}/redstone_lamp.png"), png(16, 64, [RED, BLUE])),
        (format!("{block}/dirt.png"), png(16, 16, [RED, BLUE])),
        ("textures/item/glass.png".to_owned(), png(16, 16, [RED, BLUE])),
        ("pack.txt".to_owned(), b"words".to_vec()),
        (format!("{block}/obsidian.png"), b"this is no picture".to_vec()),
    ];
    let files = files.iter().map(|(name, bytes)| (name.as_str(), bytes.clone()));
    let path = packed(folder.path(), &files.collect::<Vec<_>>());
    let own = folder.path().join("own");
    let repository = FileTextureRepository::new(Some(own.clone()));
    assert!(repository.load().is_none(), "the first time");
    let pack = repository.bring(&path).unwrap();
    assert_eq!(pack.count(), 3);
    assert_eq!(repository.load(), Some(pack.clone()), "the next time that the app opens");

    let stone = pack.image(look(CubeKind::Stone, Way::Right), false).unwrap();
    assert_eq!(stone.resolution(), [32, 32], "with all its detail");
    let [r, g, b] = RED;
    assert_eq!(stone.pixels()[0], Color32::from_rgb(r, g, b));
    assert_eq!(pack.image(look(CubeKind::Lamp, Way::Right), false).unwrap().resolution(), [16, 16]);
    // Its head is up in the file, and it goes where the piston looks.
    for (way, place) in [(Way::Right, 7 * 16 + 15), (Way::Left, 7 * 16), (Way::Up, 7)] {
        let piston = pack.image(look(CubeKind::Piston, way), false).unwrap();
        assert_eq!(piston.pixels()[place], Color32::from_rgb(r, g, b), "{way:?}");
    }
    assert_eq!(pack.image(look(CubeKind::Obsidian, Way::Right), false), None);

    repository.forget();
    assert!(repository.load().is_none() && !own.exists());
}

#[test]
fn what_is_not_a_pack_says_so() {
    let folder = tempfile::tempdir().unwrap();
    let repository = FileTextureRepository::new(None);
    let text = folder.path().join("words.zip");
    std::fs::write(&text, "words").unwrap();
    assert_eq!(repository.bring(&text), Err(Failure::NoTextures));
    let empty = packed(folder.path(), &[("one.txt", vec![1])]);
    assert_eq!(repository.bring(&empty), Err(Failure::NoTextures));
    assert_eq!(repository.bring(&folder.path().join("none.zip")), Err(Failure::Storage));
    let kinds = ["a.zip", "b.MCPACK", "c.jar"].map(|name| FileKind::of(Path::new(name)));
    assert_eq!(kinds, [Some(FileKind::Textures); 3]);
}

#[test]
fn the_person_chooses_a_pack_and_goes_back() {
    let folder = tempfile::tempdir().unwrap();
    let path = packed(folder.path(), &[("stone.png", png(16, 16, [RED, BLUE]))]);
    let files = FakeFiles::default();
    files.will_choose(Chosen::File(path));
    let mut harness = Scene { size: vec2(1024.0, 3000.0), ..Scene::default() }.open_files(files);
    harness.get_by_label("Start drawing").click();
    harness.run();
    harness.state_mut().editor_mut().panel = PanelGroup::Cubes;
    let repository = FileTextureRepository::new(None);
    harness.state_mut().library_mut().textures = TextureShelf::load(Box::new(repository));
    harness.run();
    assert!(harness.query_by_label("Back to Yuragi").is_none());
    harness.get_by_label("Use a pack").click();
    harness.run();
    let library = harness.state().library();
    assert_eq!(library.notice(), Some(&LibraryNotice::Textures(1)));
    assert!(library.textures.pack().is_some());
    harness.get_by_label("Back to Yuragi").click();
    harness.run();
    assert!(harness.state().library().textures.pack().is_none());
}
