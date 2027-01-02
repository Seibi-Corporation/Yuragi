//! Formulas: the window, and how they are seen in each theme.

use egui::vec2;
use yuragi::core::theme::YuragiTheme;
use yuragi::features::editor::{Drawio, MathProblem, Typesetter};

use super::screens_test::every_scene;
use crate::helpers::math_scenes::add_formula;
use crate::helpers::{AppHarness, Scene, sample_texts};

const SHEET: [&str; 7] = [
    r"\int_{-\infty}^{\infty} e^{-x^2} \, dx = \sqrt{\pi}",
    r"\rho \left( \frac{\partial \mathbf{u}}{\partial t} + \mathbf{u} \cdot \nabla \mathbf{u} \right) = -\nabla p + \mu \nabla^2 \mathbf{u}",
    r"R = \begin{bmatrix} \cos\theta & -\sin\theta \\ \sin\theta & \cos\theta \end{bmatrix}",
    r"\underbrace{\textcolor{#c1341c}{a^2}}_{\text{opción}} + \overline{b^2} \neq \hat{c}^2",
    r"f(x) = \begin{cases} 1 & x \ge 0 \\ 0 & \text{si no} \end{cases}",
    r"\sum_{n=1}^{\infty} \frac{1}{n^2} = \boxed{\frac{\pi^2}{6}}",
    r"\mathcal{L}\{f\} = \oint_C \vec{F} \cdot d\vec{r} \not\equiv \sqrt[3]{\mathbb{R}}",
];

fn open_sheet(scene: Scene) -> AppHarness {
    let mut harness = scene.open_editor();
    let editor = harness.state_mut().editor_mut();
    editor.select_all();
    editor.delete_selection();
    let mut top = 0.0;
    for text in SHEET {
        let id = add_formula(editor, text);
        let frame = editor.diagram().shape(id).unwrap().frame;
        editor.nudge(vec2(-frame.min.x, top - frame.min.y));
        top += frame.height() + 24.0;
    }
    editor.select([]);
    editor.fit_all();
    harness.run();
    harness
}

#[test]
fn editor_math() {
    every_scene("editor_math", Scene::open_math);
    every_scene("editor_math_wrong", Scene::open_wrong_math);
    every_scene("editor_math_sheet", open_sheet);
}

#[test]
fn every_formula_of_the_sheet_is_right() {
    for text in SHEET {
        assert!(Typesetter::set(text).is_ok(), "{text}");
    }
    assert_eq!(Typesetter::set(" "), Err(MathProblem::Empty));
    _ = YuragiTheme::Light;
}

fn open_drawio(scene: Scene) -> AppHarness {
    let mut harness = scene.open_editor();
    let diagram = Drawio::read(sample_texts::DRAWIO.as_bytes()).unwrap();
    let editor = harness.state_mut().editor_mut();
    editor.replace(diagram);
    editor.fit_all();
    harness.run();
    harness
}

#[test]
fn editor_drawio() {
    every_scene("editor_drawio", open_drawio);
}

#[test]
fn editor_versions() {
    every_scene("editor_versions", Scene::open_versions);
}

#[test]
fn editor_beats() {
    every_scene("editor_beats", Scene::open_beats);
    every_scene("editor_beat_show", Scene::open_beat_show);
}

#[test]
fn editor_ideas() {
    every_scene("editor_ideas", Scene::open_ideas);
    every_scene("editor_idea", Scene::open_idea);
}

#[test]
fn editor_lanes() {
    every_scene("editor_lanes", Scene::open_lanes);
    every_scene("editor_lane", Scene::open_lane);
}

#[test]
fn editor_dresses() {
    every_scene("editor_dress_vivid", Scene::open_vivid);
    every_scene("editor_dress_pastel", Scene::open_pastel);
    every_scene("editor_dress_blueprint", Scene::open_blueprint);
    every_scene("editor_dress_chalkboard", Scene::open_chalkboard);
    every_scene("editor_dress_neon", Scene::open_neon);
}

#[test]
fn editor_links() {
    every_scene("editor_links", Scene::open_links);
    every_scene("editor_note", Scene::open_note);
}

#[test]
fn editor_review() {
    every_scene("editor_review", Scene::open_review);
}

#[test]
fn editor_live() {
    every_scene("editor_live", Scene::open_live_table);
}

#[test]
fn editor_code() {
    every_scene("editor_code", Scene::open_code);
    every_scene("editor_code_writing", Scene::open_code_writing);
}

#[test]
fn editor_plan() {
    every_scene("editor_plan", Scene::open_plan);
    every_scene("editor_plan_alone", Scene::open_plan_alone);
}

#[test]
fn editor_hand() {
    every_scene("editor_hand", Scene::open_hand);
    every_scene("editor_hand_figures", Scene::open_hand_figures);
}
