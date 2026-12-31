//! The same as `screens_test`, for the timeline, the studio and UML.

use super::screens_test::every_scene;
use crate::helpers::Scene;

#[test]
fn editor_film() {
    every_scene("editor_film", Scene::open_film);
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
