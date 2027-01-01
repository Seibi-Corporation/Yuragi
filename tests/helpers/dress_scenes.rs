//! The same diagram with each theme.

use yuragi::core::theme::YuragiDress;
use yuragi::features::editor::Background;

use super::lane_scenes::draw_lanes;
use super::{AppHarness, Scene};

impl Scene {
    fn open_dressed(self, dress: YuragiDress) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_lanes(editor);
        editor.set_background(Background { dress, ..Background::default() });
        editor.fit_all();
        harness.run();
        harness
    }

    pub fn open_vivid(self) -> AppHarness {
        self.open_dressed(YuragiDress::Vivid)
    }

    pub fn open_pastel(self) -> AppHarness {
        self.open_dressed(YuragiDress::Pastel)
    }

    pub fn open_blueprint(self) -> AppHarness {
        self.open_dressed(YuragiDress::Blueprint)
    }

    pub fn open_chalkboard(self) -> AppHarness {
        self.open_dressed(YuragiDress::Chalkboard)
    }

    pub fn open_neon(self) -> AppHarness {
        self.open_dressed(YuragiDress::Neon)
    }
}
