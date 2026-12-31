use egui::pos2;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Chip, ChipKind, EditorState, End, Flow, ObjectId, PinId, ShapeKind,
};

/// Joins the output of one part to an input of another, by the order of the
/// inputs. Zero is the first one that has nothing.
pub fn wire(state: &mut EditorState, from: ObjectId, to: ObjectId, input: u32) {
    let start = state.end_on(from, Flow::Out);
    let end =
        if input == 0 { state.end_on(to, Flow::In) } else { End { shape: to, pin: Some(input) } };
    let place = |state: &EditorState, end: End| {
        let shape = state.diagram().shape(end.shape).unwrap();
        shape.pin(end.pin).map_or(shape.frame.center(), |pin| pin.place(shape.frame))
    };
    let (first, last) = (place(state, start), place(state, end));
    state.start_connector(start, first);
    state.finish_gesture(last, Some(to));
}

/// The same from this output.
pub fn wire_from(state: &mut EditorState, from: ObjectId, output: u32, to: ObjectId, input: u32) {
    let place = |state: &EditorState, id, pin| {
        let shape = state.diagram().shape(id).unwrap();
        shape.pin(Some(pin)).unwrap().place(shape.frame)
    };
    let (first, last) = (place(state, from, output), place(state, to, input));
    state.start_connector(End { shape: from, pin: Some(output) }, first);
    state.finish_gesture(last, Some(to));
}

pub fn gate(state: &mut EditorState, kind: ChipKind, x: f32, y: f32) -> ObjectId {
    state.add_chip(Chip::new(kind), pos2(x, y))
}

fn named(state: &mut EditorState, id: ObjectId, name: &str) -> ObjectId {
    state.start_text(id, Some(name.to_owned()));
    state.finish_text(0.0);
    id
}

/// A switch that turns a lamp off.
pub fn draw_inverter(state: &mut EditorState) {
    let switch = state.add_shape(ShapeKind::Switch, pos2(0.0, 0.0));
    let switch = named(state, switch, "A");
    let not = gate(state, ChipKind::Not, 200.0, 0.0);
    let lamp = state.add_shape(ShapeKind::Lamp, pos2(400.0, 0.0));
    let lamp = named(state, lamp, "Luz");
    wire(state, switch, not, 0);
    wire(state, not, lamp, 0);
}

/// Two switches that add: the sum with a XOR and what is carried with an AND.
pub fn draw_adder(state: &mut EditorState) -> [ObjectId; 4] {
    let switch = |state: &mut EditorState, y, name| {
        let id = state.add_shape(ShapeKind::Switch, pos2(60.0, y));
        named(state, id, name)
    };
    let (a, b) = (switch(state, 60.0, "A"), switch(state, 180.0, "B"));
    let xor = gate(state, ChipKind::Xor, 260.0, 72.0);
    let and = gate(state, ChipKind::And, 260.0, 200.0);
    let lamp = |state: &mut EditorState, y, name| {
        let id = state.add_shape(ShapeKind::Lamp, pos2(430.0, y));
        state.set_swatch(YuragiSwatch::Amber);
        named(state, id, name)
    };
    let (sum, carry) = (lamp(state, 72.0, "Suma"), lamp(state, 200.0, "Acarreo"));
    for (index, from) in [(1, a), (2, b)] {
        wire(state, from, xor, index);
        wire(state, from, and, index);
    }
    wire(state, xor, sum, 0);
    wire(state, and, carry, 0);
    state.select([]);
    [a, b, sum, carry]
}

/// A clock that counts, a memory that says what to light, and the lamps.
pub fn draw_lights(state: &mut EditorState) -> [ObjectId; 3] {
    let add = |state: &mut EditorState, chip, x, y| state.add_chip(chip, pos2(x, y));
    let clock = add(state, Chip { hertz: 3.0, ..Chip::new(ChipKind::Clock) }, 60.0, 120.0);
    let counter = add(state, Chip { bits: 3, ..Chip::new(ChipKind::Counter) }, 220.0, 60.0);
    let rom = Chip { bits: 6, choice: 3, ..Chip::new(ChipKind::Rom) };
    let rom = add(state, rom, 440.0, 60.0);
    state.set_cells(rom, vec![0b100_001, 0b010_010, 0b001_100, 0b010_010, 0b111_111, 0, 0b101_010]);
    let bus = Chip { inputs: 6, bits: 6, ..Chip::new(ChipKind::Splitter) };
    let bus = add(state, bus, 600.0, 60.0);
    wire(state, clock, counter, PinId::CLOCK);
    wire(state, counter, rom, PinId::ADDRESS);
    wire(state, rom, bus, 1);
    for index in 0..6_u8 {
        let y = f32::from(index) * 72.0 - 100.0;
        let lamp = state.add_shape(ShapeKind::Lamp, pos2(780.0, y));
        state.set_swatch(YuragiSwatch::Amber);
        wire(state, bus, lamp, 0);
    }
    state.select([]);
    [clock, counter, rom]
}

/// A processor that writes in a screen, and a number that counts the letters.
pub const GREETING: &str = "mov b, 0
mov [0], 'H'
mov [1], 'o'
mov [2], 'l'
mov [3], 'a'
next:
mov a, [b]
out a
inc b
cmp b, 4
jnz next
hlt
";

pub fn draw_computer(state: &mut EditorState) -> [ObjectId; 4] {
    let clock = Chip { hertz: 8.0, ..Chip::new(ChipKind::Clock) };
    let clock = state.add_chip(clock, pos2(0.0, 120.0));
    let cpu = gate(state, ChipKind::Cpu, 220.0, 100.0);
    state.set_code(cpu, GREETING.to_owned());
    let screen = gate(state, ChipKind::TextScreen, 620.0, 60.0);
    let digits = gate(state, ChipKind::Digits, 560.0, 200.0);
    let row = gate(state, ChipKind::LedBar, 590.0, 300.0);
    // The clock goes to the screen without a line across everything.
    let tunnels = [(120.0, 260.0, false), (430.0, 0.0, true)].map(|(x, y, is_reversed)| {
        let chip = Chip { is_reversed, ..Chip::new(ChipKind::Tunnel) };
        let id = state.add_chip(chip, pos2(x, y));
        named(state, id, "clk")
    });
    wire(state, clock, cpu, PinId::CLOCK);
    wire(state, clock, tunnels[0], 1);
    wire(state, tunnels[1], screen, PinId::CLOCK);
    wire(state, cpu, screen, PinId::FIRST);
    wire_from(state, cpu, PinId::OUT_C, screen, PinId::WRITE);
    for target in [digits, row] {
        wire_from(state, cpu, PinId::OUT, target, PinId::FIRST);
    }
    state.select([]);
    [clock, cpu, screen, digits]
}

/// The parts of these groups, in rows.
pub fn draw_parts(state: &mut EditorState, kinds: impl IntoIterator<Item = ChipKind>) {
    let (mut x, mut y, mut tallest) = (0.0, 0.0, 0.0_f32);
    for kind in kinds {
        let size = Chip::new(kind).size();
        if x + size.x > 1000.0 {
            (x, y, tallest) = (0.0, y + tallest + 32.0, 0.0);
        }
        gate(state, kind, x + size.x / 2.0, y + size.y / 2.0);
        x += size.x + 40.0;
        tallest = tallest.max(size.y);
    }
    state.select([]);
}

/// Every gate, as the books draw it.
pub fn draw_gates(state: &mut EditorState) {
    let kinds = ChipKind::GATES.into_iter().chain(ChipKind::SOURCES).chain(ChipKind::LINES);
    let (mut x, mut y) = (70.0, 50.0);
    for kind in kinds {
        gate(state, kind, x, y);
        x += 130.0;
        if x > 640.0 {
            (x, y) = (70.0, y + 90.0);
        }
    }
    state.select([]);
}

/// A song kept in a memory: a clock counts, and a buzzer sounds each number.
/// The switch turns it on.
pub fn draw_song(state: &mut EditorState) -> [ObjectId; 3] {
    const SONG: [u64; 16] = [69, 69, 71, 74, 69, 69, 71, 74, 69, 71, 72, 71, 69, 71, 69, 65];
    let clock = Chip { hertz: 4.0, ..Chip::new(ChipKind::Clock) };
    let clock = state.add_chip(clock, pos2(0.0, 160.0));
    let counter = Chip { bits: 4, ..Chip::new(ChipKind::Counter) };
    let counter = state.add_chip(counter, pos2(180.0, 100.0));
    let rom = Chip { bits: 8, choice: 4, ..Chip::new(ChipKind::Rom) };
    let rom = state.add_chip(rom, pos2(420.0, 100.0));
    state.set_cells(rom, SONG.to_vec());
    let switch = state.add_shape(ShapeKind::Switch, pos2(440.0, -20.0));
    let switch = named(state, switch, "Sonar");
    let buzzer = gate(state, ChipKind::Buzzer, 700.0, 20.0);
    wire(state, clock, counter, PinId::CLOCK);
    wire(state, counter, rom, PinId::ADDRESS);
    wire(state, rom, buzzer, PinId::SECOND);
    wire(state, switch, buzzer, PinId::FIRST);
    [switch, buzzer, rom]
}
