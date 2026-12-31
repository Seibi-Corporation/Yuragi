use egui::pos2;
use yuragi::features::editor::{
    Chip, ChipKind, EditorState, ObjectId, PinId, Player, Reading, Shape, ShapeKind,
};

use super::sample_logic::wire;

/// A part on a table, with a slider in each input that says any number.
pub struct Bench {
    pub part: ObjectId,
    chip: Chip,
    sources: Vec<(u32, ObjectId)>,
    player: Player,
}

impl Bench {
    /// With these inputs joined. The rest have nothing.
    pub fn new(chip: Chip, cells: &[u64], inputs: &[u32]) -> Self {
        let mut state = EditorState::default();
        let part = state.add_chip(chip, pos2(400.0, 400.0));
        if !cells.is_empty() {
            state.set_cells(part, cells.to_vec());
        }
        let source = |(index, pin): (usize, &u32)| {
            let id = state.add_shape(ShapeKind::Slider, pos2(0.0, index as f32 * 100.0));
            wire(&mut state, id, part, *pin);
            (*pin, id)
        };
        let sources = inputs.iter().enumerate().map(source).collect();
        // They start in the middle.
        let player = Player::start(state.diagram());
        let mut bench = Self { part, chip, sources, player };
        for pin in inputs {
            bench.set(*pin, 0);
        }
        bench
    }

    pub fn set(&mut self, pin: u32, value: u64) {
        let bits = self.chip.plan().iter().find(|plan| plan.id == pin).unwrap().bits;
        let most = 2_f64.powi(bits.into()) - 1.0;
        let id = self.sources.iter().find(|(one, _)| *one == pin).unwrap().1;
        self.player.slide(id, (value as f64 / most) as f32 * Shape::FULL);
    }

    pub const fn player(&self) -> &Player {
        &self.player
    }

    pub fn tick(&mut self) {
        self.set(PinId::CLOCK, 1);
        self.set(PinId::CLOCK, 0);
    }

    pub fn reads(&self, pin: u32) -> Reading {
        self.player.reading(self.part, Some(pin)).unwrap().0
    }

    pub fn value(&self, pin: u32) -> u64 {
        match self.reads(pin) {
            Reading::Value(value) => value,
            other => panic!("the pin {pin} says {other:?}"),
        }
    }
}

/// What a part answers to these numbers, in each of these outputs.
pub fn answer(chip: Chip, inputs: &[(u32, u64)], outputs: &[u32]) -> Vec<u64> {
    let pins: Vec<_> = inputs.iter().map(|(pin, _)| *pin).collect();
    let mut bench = Bench::new(chip, &[], &pins);
    for (pin, value) in inputs {
        bench.set(*pin, *value);
    }
    outputs.iter().map(|pin| bench.value(*pin)).collect()
}

pub fn part(kind: ChipKind, bits: u8) -> Chip {
    Chip { bits, ..Chip::new(kind) }
}
