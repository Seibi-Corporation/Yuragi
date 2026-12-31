//! Where the blocks with energy are.

use super::app_harness::{AppHarness, Scene};
use super::sample_cubes::world;
use yuragi::features::editor::PanelGroup;

/// Some of each: a lamp with a button, a clock, and a piston.
const TABLE: [&str; 8] = [
    "B d d R>2 d d l . S G W O",
    ". . . . . . . . . . . .",
    "L d d p> S . n D l . X K",
    ". d . . . . . . . . . .",
    ". d S T> d d l . V> d d l",
    ". . . . . . . . . . . .",
    "P d C>- d l . s^ . E d d d",
    ". E . . . . . . . . . .",
];

/// One of each that a person uses, and one that has a delay.
const SMALL: [&str; 2] = ["L d R> l", "B K P n D"];

impl Scene {
    /// The panel, and a repeater selected.
    pub fn open_cube_panel(self) -> AppHarness {
        let mut harness = self.open_small_cubes();
        let editor = harness.state_mut().editor_mut();
        let id = editor.diagram().shapes()[2].id;
        editor.select([id]);
        harness.run();
        harness
    }

    pub fn open_cubes_in_use(self) -> AppHarness {
        let mut harness = self.open_small_cubes();
        harness.key_press(egui::Key::F5);
        harness.run();
        harness
    }

    fn open_small_cubes(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        editor.replace(world(&SMALL));
        editor.stage.clear();
        editor.panel = PanelGroup::Cubes;
        editor.fit_all();
        harness.run();
        harness
    }

    pub fn open_cubes(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        editor.replace(world(&TABLE));
        editor.stage.clear();
        editor.panel = PanelGroup::Cubes;
        editor.fit_all();
        harness.run();
        harness
    }
}
