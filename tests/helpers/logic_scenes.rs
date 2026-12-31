use egui::pos2;
use yuragi::features::editor::{Chip, ChipKind, EditorState, PanelGroup, PinId, Shape, TruthTable};

use super::sample_logic::{
    draw_adder, draw_computer, draw_gates, draw_inverter, draw_lights, draw_parts, wire_from,
};
use super::{AppHarness, Scene};

impl Scene {
    /// The adder while it is used, with both switches on.
    pub fn open_logic(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let [a, b, ..] = draw_adder(editor);
        editor.fit_all();
        harness.run();
        harness.key_press(egui::Key::F5);
        harness.run();
        let player = harness.state_mut().editor_mut().player_mut().unwrap();
        player.press(a);
        player.press(b);
        harness.run();
        harness
    }

    /// The panel of the parts, all of them drawn, and an OR selected.
    pub fn open_gates(self) -> AppHarness {
        self.open_parts(PanelGroup::Logic, ChipKind::Or, draw_gates)
    }

    pub fn open_sums(self) -> AppHarness {
        self.open_parts(PanelGroup::Sums, ChipKind::Alu, |state| {
            draw_parts(state, ChipKind::CHOOSERS.into_iter().chain(ChipKind::ARITHMETIC));
        })
    }

    pub fn open_memory(self) -> AppHarness {
        self.open_parts(PanelGroup::Memory, ChipKind::Ram, |state| {
            draw_parts(state, ChipKind::FLIPS.into_iter().chain(ChipKind::MEMORY));
        })
    }

    pub fn open_devices(self) -> AppHarness {
        self.open_parts(PanelGroup::Devices, ChipKind::Cpu, |state| {
            draw_parts(state, ChipKind::DEVICES.into_iter().chain(ChipKind::COMPUTER));
        })
    }

    pub fn open_electric(self) -> AppHarness {
        self.open_parts(PanelGroup::Devices, ChipKind::Pmos, |state| {
            draw_parts(state, ChipKind::ELECTRIC.into_iter().chain([ChipKind::Block]));
        })
    }

    /// A circuit, and the part that was made of it.
    pub fn open_own_part(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_inverter(editor);
        editor.select_all();
        editor.make_part();
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }

    /// The same before: the circuit is selected.
    pub fn open_circuit_selected(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_inverter(editor);
        editor.select_all();
        editor.fit_all();
        harness.run();
        harness
    }

    /// All the devices in use: some keys down and some letters written.
    pub fn open_devices_in_use(self) -> AppHarness {
        let mut harness = self.open_devices();
        harness.key_press(egui::Key::F5);
        harness.run();
        let editor = harness.state_mut().editor_mut();
        let id = |kind| {
            let is_it = |shape: &Shape| shape.chip.is_some_and(|chip| chip.kind == kind);
            editor.diagram().shapes().iter().find(|shape| is_it(shape)).unwrap().id
        };
        let [dip, keyboard] = [ChipKind::Dip, ChipKind::Keyboard].map(id);
        let player = editor.player_mut().unwrap();
        player.set_keys(dip, 0b1010_0110);
        player.type_in(keyboard, b"hola");
        harness.run();
        harness
    }

    /// The processor after it wrote its word.
    pub fn open_computer(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let [clock, ..] = draw_computer(editor);
        editor.set_chip(clock, Chip::new(ChipKind::Push));
        editor.fit_all();
        harness.run();
        harness.key_press(egui::Key::F5);
        harness.run();
        let player = harness.state_mut().editor_mut().player_mut().unwrap();
        for _ in 0..28 {
            player.hold(clock, true);
            player.hold(clock, false);
        }
        harness.run();
        harness
    }

    /// A circuit that rests after some beats, with the way of each line.
    pub fn open_times(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let [_, counter, _] = draw_lights(editor);
        let probe =
            editor.add_chip(Chip { bits: 3, ..Chip::new(ChipKind::Probe) }, pos2(440.0, -100.0));
        wire_from(editor, counter, PinId::OUT, probe, PinId::FIRST);
        editor.fit_all();
        editor.shows_times = true;
        harness.run();
        harness.key_press(egui::Key::F5);
        harness.run_steps(1);
        let player = harness.state_mut().editor_mut().player_mut().unwrap();
        for _ in 0..22 {
            player.step();
        }
        harness.run();
        harness
    }

    pub fn open_table(self) -> AppHarness {
        let mut harness = self.open_logic();
        let editor = harness.state_mut().editor_mut();
        editor.table = TruthTable::of(editor.diagram());
        harness.run();
        harness
    }

    fn open_parts(
        self,
        panel: PanelGroup,
        kind: ChipKind,
        draw: impl FnOnce(&mut EditorState),
    ) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw(editor);
        editor.panel = panel;
        let is_it = |shape: &Shape| shape.chip.is_some_and(|chip| chip.kind == kind);
        let one = editor.diagram().shapes().iter().find(|shape| is_it(shape)).unwrap().id;
        editor.select([one]);
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }

    /// Lamps that a memory lights, in the fifth step.
    pub fn open_lights(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let [clock, ..] = draw_lights(editor);
        // Every picture has to be the same: a button instead of the time.
        editor.set_chip(clock, Chip::new(ChipKind::Push));
        editor.fit_all();
        harness.run();
        harness.key_press(egui::Key::F5);
        harness.run();
        let player = harness.state_mut().editor_mut().player_mut().unwrap();
        for _ in 0..4 {
            player.hold(clock, true);
            player.hold(clock, false);
        }
        harness.run();
        harness
    }
}
