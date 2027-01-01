//! Where the circuits that are ready to open are.

use egui::pos2;
use yuragi::features::editor::{CircuitGroup, CircuitKind, PanelGroup, circuit};

use super::{AppHarness, Scene};

impl Scene {
    /// The tree with two of its branches open, and a circuit in its pieces.
    pub fn open_circuits(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        editor.add_pieces(&circuit(CircuitKind::HalfAdder).unwrap(), pos2(0.0, 0.0));
        editor.select([]);
        editor.stage.clear();
        editor.panel = PanelGroup::Computer;
        editor.circuit_tree.turn(CircuitGroup::Machines);
        editor.fit_all();
        harness.run();
        harness
    }
}
