//! The textures of the figures.

use std::collections::HashSet;

use egui::{Color32, pos2};
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    DiagramFile, EditorState, Example, ShapeKind, Skin, SkinMaker, Texture,
};
use yuragi::features::settings::Motion;

use crate::helpers::{AppHarness, Scene};

#[test]
fn each_one_has_its_name_and_looks_like_no_other() {
    for language in AppLanguage::ALL {
        let names: HashSet<_> = Skin::ALL.map(|skin| skin.name(language.texts())).into();
        assert_eq!(names.len(), Skin::ALL.len());
    }
    let all: Vec<_> = Skin::ALL.map(SkinMaker::pixels).into();
    for (index, one) in all.iter().enumerate() {
        let colors: HashSet<_> = one.pixels().iter().collect();
        assert!(colors.len() > 1, "{:?} is only a color", Skin::ALL[index]);
        assert!(all[index + 1..].iter().all(|other| other.pixels() != one.pixels()));
        assert_eq!(SkinMaker::pixels(Skin::ALL[index]).pixels(), one.pixels(), "always the same");
    }
}

#[test]
fn the_tinted_ones_let_their_color_be_seen() {
    for skin in Skin::ALL {
        let picture = SkinMaker::pixels(skin);
        let clear = picture.pixels().iter().filter(|one| **one == Color32::TRANSPARENT).count();
        assert_eq!(skin.is_tinted(), clear > 0, "{skin:?}");
    }
}

#[test]
fn it_stays_while_the_figure_goes_to_another_state() {
    let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_editor();
    let editor = harness.state_mut().editor_mut();
    editor.use_widget(&Example::Lever.content(AppLanguage::Spanish.texts()));
    editor.fit_all();
    let base = editor.diagram().shapes()[3].clone();
    editor.start_test();
    harness.run_steps(30);
    let area = harness.state().editor().camera.rect_to_screen(base.frame).shrink(6.0);
    let colors = |harness: &mut AppHarness| -> HashSet<[u8; 4]> {
        let picture = harness.render().unwrap();
        let places = (area.left() as u32..area.right() as u32)
            .flat_map(|x| (area.top() as u32..area.bottom() as u32).map(move |y| (x, y)));
        places.map(|(x, y)| picture.get_pixel(x, y).0).collect()
    };
    let still = colors(&mut harness).len();
    assert!(still > 3);
    let center = area.center();
    harness.hover_at(center);
    harness.drag_at(center);
    harness.drop_at(center);
    for _ in 0..3 {
        harness.run_steps(2);
        assert!(colors(&mut harness).len() >= still, "it lost its texture on the way");
    }
}

#[test]
fn it_goes_in_the_file_and_a_wrong_size_is_refused() {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Hexagon, pos2(0.0, 0.0));
    let texture = Texture { skin: Skin::Brick, size: 250.0 };
    state.set_texture(Some(texture));
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = |text: &str| serde_json::from_str::<DiagramFile>(text).unwrap().into_draft();
    assert_eq!(read(&text).unwrap().diagram.shape(id).unwrap().texture, Some(texture));
    assert!(read(&text.replace("250", "0")).is_err());
    assert!(read(&text.replace("250", "99999")).is_err());
    state.undo();
    assert!(state.diagram().shape(id).unwrap().texture.is_none(), "in one step");
}
