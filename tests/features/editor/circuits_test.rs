//! The circuits that are ready to open: each one does what it says.
use std::collections::BTreeSet;

use yuragi::features::editor::{
    CircuitKind, Diagram, ObjectId, PinId, Player, Reading, Shape, ShapeKind, circuit,
};

/// A circuit while it is used, whose parts are found by their name.
struct Bench {
    player: Player,
    clock: f64,
}

impl Bench {
    fn new(kind: CircuitKind) -> Self {
        Self { player: Player::start(&circuit(kind).unwrap()), clock: 0.0 }
    }

    fn find(&self, name: &str) -> ObjectId {
        let shapes = self.player.diagram().shapes();
        shapes.iter().find(|shape| shape.text == name).unwrap_or_else(|| panic!("{name}")).id
    }

    /// Turns a switch, or writes the number of several small ones.
    fn set(&mut self, name: &str, value: u64) -> &mut Self {
        let id = self.find(name);
        let shape = self.player.diagram().shape(id).unwrap().clone();
        if shape.kind == ShapeKind::Switch {
            if shape.is_on() != (value > 0) {
                self.player.press(id);
            }
        } else {
            self.player.set_keys(id, value);
        }
        self
    }

    fn push(&mut self, name: &str) -> &mut Self {
        let id = self.find(name);
        self.player.hold(id, true);
        self.player.hold(id, false);
        self
    }

    fn wait(&mut self, seconds: f64) -> &mut Self {
        let until = self.clock + seconds;
        while self.clock < until {
            self.player.go_on(self.clock);
            self.clock += 0.01;
        }
        self
    }

    /// What a lamp or some digits say. `None` is what nobody knows.
    fn read(&self, name: &str) -> Option<u64> {
        let id = self.find(name);
        let is_chip = self.player.diagram().shape(id).unwrap().chip.is_some();
        match self.player.reading(id, is_chip.then_some(PinId::FIRST)) {
            Some((Reading::Value(value), _)) => Some(value),
            _ => None,
        }
    }
}

fn all_rows(kind: CircuitKind, inputs: &[&str], says: impl Fn(&[u64]) -> Vec<(&'static str, u64)>) {
    let mut bench = Bench::new(kind);
    for row in 0..1_u64 << inputs.len() {
        let values: Vec<_> = (0..inputs.len()).map(|bit| (row >> bit) & 1).collect();
        for (name, value) in inputs.iter().zip(&values) {
            bench.set(name, *value);
        }
        for (name, value) in says(&values) {
            assert_eq!(bench.read(name), Some(value), "{kind:?} {values:?} {name}");
        }
    }
}

#[test]
fn every_sheet_is_a_circuit_without_anything_over_anything() {
    for kind in CircuitKind::all() {
        let diagram = circuit(kind).unwrap_or_else(|| panic!("the sheet of {kind:?}"));
        let shapes = diagram.shapes();
        for (index, one) in shapes.iter().enumerate() {
            for other in &shapes[index + 1..] {
                assert!(
                    !one.frame.intersects(other.frame),
                    "{kind:?}: {} {}",
                    one.text,
                    other.text
                );
            }
            let joined = |shape: &Shape| {
                let mut lines = diagram.connectors().iter();
                lines.any(|line| [line.from, line.to].contains(&shape.id))
            };
            assert!(joined(one), "{kind:?}: {:?} {} is alone", one.chip, one.text);
        }
        let player = Player::start(&diagram);
        assert!(!player.circuit().unwrap().is_restless(), "{kind:?} trembles");
    }
}

#[test]
fn all_the_gates_come_from_one() {
    use CircuitKind as Kind;
    all_rows(Kind::Not, &["A"], |v| vec![("Q", 1 - v[0])]);
    all_rows(Kind::And, &["A", "B"], |v| vec![("Q", v[0] & v[1])]);
    all_rows(Kind::Or, &["A", "B"], |v| vec![("Q", v[0] | v[1])]);
    all_rows(Kind::Xor, &["A", "B"], |v| vec![("Q", v[0] ^ v[1])]);
    all_rows(Kind::Mux, &["A", "B", "S"], |v| vec![("Q", v[v[2] as usize])]);
    all_rows(Kind::Decoder, &["A", "B"], |v| {
        let on = v[0] + 2 * v[1];
        (0..).zip(["Q0", "Q1", "Q2", "Q3"]).map(|(at, name)| (name, u64::from(at == on))).collect()
    });
}

#[test]
fn the_sums_are_right() {
    use CircuitKind as Kind;
    all_rows(Kind::HalfAdder, &["A", "B"], |v| vec![("S", v[0] ^ v[1]), ("C", v[0] & v[1])]);
    all_rows(Kind::FullAdder, &["A", "B", "Cin"], |v| {
        let sum: u64 = v.iter().sum();
        vec![("S", sum & 1), ("Cout", sum >> 1)]
    });
    let [mut adder, mut less] = [Kind::Adder, Kind::Subtractor].map(Bench::new);
    let [mut equal, mut alu] = [Kind::Equal, Kind::Alu].map(Bench::new);
    for (a, b) in (0..16).flat_map(|a| [0, 3, 9, 15].map(|b| (a, b))) {
        adder.set("A", a).set("B", b);
        assert_eq!((adder.read("S"), adder.read("Cout")), (Some((a + b) & 15), Some((a + b) >> 4)));
        less.set("A", a).set("B", b).set("SUB", 1);
        assert_eq!(less.read("S"), Some((a + 16 - b) & 15));
        equal.set("A", a).set("B", b);
        assert_eq!(equal.read("EQ"), Some(u64::from(a == b)));
        for (operation, value) in [(0, a + b), (1, a + 16 - b), (2, a & b), (3, a | b)] {
            alu.set("A", a).set("B", b).set("OP", operation);
            assert_eq!(alu.read("S"), Some(value & 15), "{a} {operation} {b}");
            assert_eq!(alu.read("Z"), Some(u64::from(value & 15 == 0)));
        }
    }
}

#[test]
fn what_is_kept_stays() {
    use CircuitKind as Kind;
    let mut latch = Bench::new(Kind::LatchSr);
    latch.set("S", 1).set("S", 0);
    assert_eq!((latch.read("Q"), latch.read("NQ")), (Some(1), Some(0)));
    latch.set("R", 1).set("R", 0);
    assert_eq!(latch.read("Q"), Some(0));
    let mut latch = Bench::new(Kind::LatchD);
    latch.set("D", 1).set("EN", 1).set("EN", 0).set("D", 0);
    assert_eq!(latch.read("Q"), Some(1));
    let mut flip = Bench::new(Kind::FlipD);
    flip.set("D", 1).push("CLK").set("D", 0);
    assert_eq!(flip.read("Q"), Some(1), "only when the clock goes up");
    flip.push("CLK");
    assert_eq!(flip.read("Q"), Some(0));
    let mut cell = Bench::new(Kind::Cell);
    cell.set("D", 1).set("EN", 1).push("CLK").set("EN", 0).set("D", 0).push("CLK");
    assert_eq!(cell.read("Q"), Some(1), "without permission it stays");
    let mut register = Bench::new(Kind::Register);
    register.set("D", 11).set("EN", 1).push("CLK").set("EN", 0).set("D", 4).push("CLK");
    assert_eq!(register.read("Q"), Some(11));
}

#[test]
fn the_memories_find_each_number() {
    use CircuitKind as Kind;
    let mut file = Bench::new(Kind::Registers);
    let mut words = Bench::new(Kind::Words);
    for (place, value) in [(0, 5), (1, 9), (2, 12), (3, 7)] {
        file.set("WE", 1).set("WA", place).set("D", value).push("CLK");
        words.set("WE", 1).set("ADDR", place).set("D", value).push("CLK");
    }
    file.set("WE", 0).set("RA", 1).set("RB", 3);
    assert_eq!((file.read("A"), file.read("B")), (Some(9), Some(7)));
    words.set("WE", 0);
    for (place, value) in [(0, 5), (1, 9), (2, 12), (3, 7)] {
        assert_eq!(words.set("ADDR", place).read("Q"), Some(value));
    }
}

#[test]
fn what_gives_orders_goes_in_its_order() {
    use CircuitKind as Kind;
    let mut counter = Bench::new(Kind::Counter);
    counter.wait(0.01);
    let was = counter.read("Q").unwrap();
    assert_eq!(counter.wait(2.5).read("Q"), Some(was + 5));
    let mut pc = Bench::new(Kind::ProgramCounter);
    pc.push("CLR").push("CLK").push("CLK");
    assert_eq!(pc.read("PC"), Some(2));
    pc.set("J", 9).set("JMP", 1).push("CLK").set("JMP", 0).push("CLK");
    assert_eq!(pc.read("PC"), Some(10));
    let mut control = Bench::new(Kind::Control);
    control.set("I", 0x25);
    let names = ["A", "MEM", "LD", "OUT", "JMP", "JZ", "WE", "HLT"];
    let on = |bench: &Bench| names.map(|name| bench.read(name).unwrap()).to_vec();
    assert_eq!((on(&control), control.read("N")), (vec![1, 0, 0, 0, 0, 0, 0, 0], Some(5)));
    control.set("I", 0xF0);
    assert_eq!(on(&control), [0, 0, 0, 0, 0, 0, 0, 1]);
    let mut flags = Bench::new(Kind::Flags);
    flags.set("A", 9).set("B", 7).push("CLK");
    assert_eq!((flags.read("Z"), flags.read("C")), (Some(1), Some(1)));
    let mut sequencer = Bench::new(Kind::Sequencer);
    for _ in 0..8 {
        let lamps = ["T0", "T1", "T2", "T3"].map(|name| sequencer.read(name).unwrap());
        assert_eq!(lamps.iter().sum::<u64>(), 1, "one at a time");
        sequencer.wait(0.5);
    }
    let mut addresses = Bench::new(Kind::Addresses);
    assert_eq!(addresses.set("ADDR", 0x95).read("VIDEO"), Some(1));
    let mut bus = Bench::new(Kind::Bus);
    bus.set("A", 3).set("B", 6).set("C", 9).set("D", 12);
    for (who, value) in [(0, 3), (1, 6), (2, 9), (3, 12)] {
        assert_eq!(bus.set("SEL", who).read("BUS"), Some(value));
    }
}

#[test]
fn what_talks_with_the_outside_works() {
    use CircuitKind as Kind;
    let mut timer = Bench::new(Kind::Timer);
    let out = timer.wait(0.05).read("OUT");
    assert_ne!(timer.wait(2.5).read("OUT"), out, "ten beats later");
    let mut interrupt = Bench::new(Kind::Interrupt);
    interrupt.push("ASK");
    assert_eq!((interrupt.read("WAIT"), interrupt.read("IRQ")), (Some(1), Some(0)));
    assert_eq!(interrupt.set("ON", 1).read("IRQ"), Some(1));
    assert_eq!(interrupt.push("ACK").read("IRQ"), Some(0));
    for kind in [Kind::Spi, Kind::Uart] {
        for value in [0xA5, 0x3C] {
            let mut line = Bench::new(kind);
            line.set("D", value).wait(6.0);
            assert_eq!(line.read("Q"), Some(value), "{kind:?}");
        }
    }
    all_rows(Kind::OpenLine, &["A", "B"], |v| vec![("LINE", u64::from(v[0] + v[1] == 0))]);
    let mut dma = Bench::new(Kind::Dma);
    assert_eq!(dma.wait(7.0).read("DONE"), Some(1));
    let mut cache = Bench::new(Kind::Cache);
    cache.set("ADDR", 6);
    assert_eq!(cache.read("HIT"), Some(0));
    assert_eq!(cache.wait(1.2).read("HIT"), Some(1));
    assert_eq!(cache.read("Q"), Some(119));
}

#[test]
fn the_computer_runs_its_program() {
    let mut computer = Bench::new(CircuitKind::Computer);
    let mut seen = vec![0];
    for _ in 0..4000 {
        let out = computer.wait(0.01).read("OUT");
        if let Some(out) = out.filter(|out| seen.last() != Some(out)) {
            seen.push(out);
        }
    }
    assert!(seen.starts_with(&[0, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233]), "{seen:?}");
}

#[test]
fn a_part_has_only_its_ends() {
    let inside = circuit(CircuitKind::Register).unwrap();
    let cell = inside.shapes().iter().find(|shape| shape.inner.is_some()).unwrap();
    let names: BTreeSet<_> = cell.pins.iter().map(|pin| pin.name.as_str()).collect();
    assert_eq!(names, BTreeSet::from(["CLK", "D", "EN", "Q"]));
    let _: &Diagram = cell.inner.as_deref().unwrap();
}

#[test]
fn each_call_comes_back_to_where_it_was() {
    let mut calls = Bench::new(CircuitKind::Calls);
    calls.push("CLR");
    assert_eq!((calls.read("EMPTY"), calls.read("SP")), (Some(1), Some(0)));
    calls.set("CALL", 1);
    for place in [3, 7, 11] {
        calls.set("D", place).push("CLK");
    }
    calls.set("CALL", 0);
    assert_eq!((calls.read("EMPTY"), calls.read("SP")), (Some(0), Some(3)));
    calls.set("RET", 1); // It goes on after the line that called.
    for back in [12, 8, 4] {
        assert_eq!(calls.read("TOP"), Some(back));
        calls.push("CLK");
    }
    assert_eq!(calls.read("EMPTY"), Some(1));
}

#[test]
fn a_disk_waits_for_its_sector_and_keeps_what_is_written() {
    let mut disk = Bench::new(CircuitKind::Disk);
    disk.set("ADDR", 5);
    assert_eq!(disk.wait(0.05).read("READY"), Some(0), "the sector is not here yet");
    assert_eq!(disk.wait(2.2).read("READY"), Some(1));
    assert_eq!(disk.read("Q"), Some(32));
    disk.set("D", 77).set("WE", 1).wait(2.2).set("WE", 0).wait(2.2);
    assert_eq!(disk.read("Q"), Some(77));
    assert_eq!(disk.set("ADDR", 0).wait(2.2).read("Q"), Some(68), "the others stay");
}
