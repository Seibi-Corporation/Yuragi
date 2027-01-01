//! Where the code and the own colors of a drawing are.

use egui::pos2;
use yuragi::core::theme::YuragiTheme;
use yuragi::features::editor::{Fade, ShapeKind};

use super::{AppHarness, Scene};

impl Scene {
    /// A new drawing, with the example.
    pub fn open_svg(self) -> AppHarness {
        let mut harness = self.open_editor();
        let example = self.language.texts().svg_example;
        harness.state_mut().editor_mut().open_svg(YuragiTheme::Light, example);
        harness.run();
        harness
    }

    /// The same, half written.
    pub fn open_wrong_svg(self) -> AppHarness {
        let mut harness = self.open_svg();
        harness.state_mut().editor_mut().svg_mut().unwrap().text.push_str("\n<circle");
        harness.run();
        harness
    }

    /// A figure that goes from one color to another.
    pub fn open_paints(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let id = editor.add_shape(ShapeKind::Ellipse, pos2(0.0, 0.0));
        editor.select([id]);
        editor.repaint(YuragiTheme::Light, |paint| {
            paint.fill = Some([244, 162, 89, 255]);
            paint.fade = Some(Fade { to: [28, 47, 107, 255], degrees: 90.0, round: None });
        });
        editor.fit_all();
        harness.run();
        harness
    }
}
