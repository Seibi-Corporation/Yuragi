//! The same as `screens_test`, for the timeline, the studio and UML.

use egui::vec2;

use super::screens_test::every_scene;
use crate::helpers::Scene;
use crate::helpers::sample_texts::ALL;

#[test]
fn editor_film() {
    every_scene("editor_film", Scene::open_film);
}

#[test]
fn cubes_shows() {
    every_scene("editor_cubes", Scene::open_cubes);
}

#[test]
fn stories_shows() {
    every_scene("editor_story", Scene::open_stories);
    every_scene("editor_story_in_use", Scene::open_story_in_use);
    every_scene("editor_stories", Scene::open_every_story);
}

#[test]
fn techs_shows() {
    every_scene("editor_techs", Scene::open_techs);
}

#[test]
fn uml_shows() {
    every_scene("editor_uml", Scene::open_uml);
}

#[test]
fn studio_shows() {
    every_scene("editor_studio_rig", Scene::open_studio_rig);
    every_scene("editor_studio_model", Scene::open_studio_model);
    every_scene("editor_studio_assets", Scene::open_studio_assets);
}

#[test]
fn show_shows() {
    every_scene("editor_show", Scene::open_show);
}

#[test]
fn film_sounds_shows() {
    every_scene("editor_sounds", Scene::open_sounds);
}

#[test]
fn film_curves_shows() {
    every_scene("editor_film_curves", Scene::open_film_curves);
}

#[test]
fn editor_empty_film() {
    every_scene("editor_empty_film", Scene::open_empty_film);
}

#[test]
fn editor_text() {
    every_scene("editor_text", Scene::open_text);
    every_scene("editor_text_wrong", Scene::open_wrong_text);
}

#[test]
fn editor_arranged() {
    every_scene("editor_arranged", Scene::open_arranged);
}

/// Each kind of text, drawn alone.
#[test]
fn editor_text_kinds() {
    for (kind, text) in ALL {
        let mut harness = Scene::default().open_editor();
        harness.set_size(vec2(1440.0, 900.0));
        let editor = harness.state_mut().editor_mut();
        editor.open_text(Some(text.to_owned()));
        editor.use_text(false);
        editor.select([]);
        editor.fit_all();
        harness.run();
        let path = format!("build/screenshots/text_{kind:?}.png");
        harness.render().unwrap().save(path).unwrap();
    }
}

#[test]
fn editor_textures() {
    every_scene("editor_textures", Scene::open_textures);
}

#[test]
fn editor_video() {
    every_scene("editor_video", Scene::open_video);
}

#[test]
fn editor_video_strip() {
    every_scene("editor_video_strip", Scene::open_video_strip);
}

#[test]
fn learn() {
    every_scene("learn", Scene::open_learn);
}

#[test]
fn editor_guide() {
    every_scene("editor_guide", Scene::open_guide);
}

#[test]
fn editor_compiler() {
    every_scene("editor_compiler", Scene::open_compiler);
    every_scene("editor_compiler_words", Scene::open_compiler_words);
    every_scene("editor_compiler_orders", Scene::open_compiler_orders);
    every_scene("editor_compiler_wrong", Scene::open_wrong_compiler);
    every_scene("editor_easy_processor", Scene::open_easy_processor);
}

#[test]
fn editor_svg() {
    every_scene("editor_svg", Scene::open_svg);
    every_scene("editor_svg_wrong", Scene::open_wrong_svg);
    every_scene("editor_paints", Scene::open_paints);
}

#[test]
fn editor_desk() {
    every_scene("editor_desk", Scene::open_desk);
    every_scene("editor_tabs", Scene::open_tabs);
    every_scene("editor_low", Scene::open_low);
}

#[test]
fn editor_pages() {
    every_scene("editor_pages", Scene::open_pages);
    every_scene("editor_pages_menu", Scene::open_pages_menu);
    every_scene("editor_layers", Scene::open_layers);
}

#[test]
fn editor_order() {
    every_scene("editor_order", Scene::open_order);
    every_scene("editor_seeking", Scene::open_seeking);
}

#[test]
fn editor_export() {
    every_scene("editor_export", Scene::open_export);
    every_scene("editor_export_image", Scene::open_export_image);
}

#[test]
fn editor_recording() {
    every_scene("editor_record", Scene::open_record);
    every_scene("editor_record_strip", Scene::open_record_strip);
    every_scene("library_record", Scene::open_record_float);
}

#[test]
fn editor_rhythm() {
    every_scene("editor_rhythm", Scene::open_rhythm);
}
