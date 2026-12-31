//! The parts that remember.

use yuragi::features::editor::{Chip, ChipKind, PinId as Id, Reading};

use crate::helpers::bench::{Bench, part};

const D: u32 = Id::FIRST;

fn bench(chip: Chip, inputs: &[u32]) -> Bench {
    Bench::new(chip, &[], inputs)
}

#[test]
fn a_flip_flop_looks_only_when_its_clock_goes_up() {
    let mut flip = bench(Chip::new(ChipKind::FlipD), &[D, Id::CLOCK, Id::CLEAR]);
    let both = |flip: &Bench| [flip.value(Id::OUT), flip.value(Id::OUT_B)];
    assert_eq!(both(&flip), [0, 1]);
    flip.set(D, 1);
    assert_eq!(both(&flip), [0, 1]);
    flip.set(Id::CLOCK, 1);
    assert_eq!(both(&flip), [1, 0]);
    flip.set(D, 0);
    flip.set(Id::CLOCK, 0);
    assert_eq!(both(&flip), [1, 0]);
    flip.set(Id::CLEAR, 1);
    assert_eq!(both(&flip), [0, 1], "it does not wait for the clock");
}

#[test]
fn a_latch_looks_all_the_time_it_is_open() {
    let mut latch = bench(Chip::new(ChipKind::LatchD), &[D, Id::ENABLE]);
    latch.set(D, 1);
    assert_eq!(latch.value(Id::OUT), 0);
    latch.set(Id::ENABLE, 1);
    assert_eq!(latch.value(Id::OUT), 1);
    latch.set(D, 0);
    assert_eq!(latch.value(Id::OUT), 0);

    let mut latch = bench(Chip::new(ChipKind::LatchSr), &[Id::SET, Id::RESET]);
    latch.set(Id::SET, 1);
    latch.set(Id::SET, 0);
    assert_eq!(latch.value(Id::OUT), 1);
    latch.set(Id::RESET, 1);
    assert_eq!(latch.value(Id::OUT), 0);
    latch.set(Id::SET, 1);
    assert_eq!(latch.reads(Id::OUT), Reading::Fight, "told two things at once");
}

#[test]
fn the_other_flip_flops() {
    // With nothing in its input, it turns around each time.
    let mut flip = bench(Chip::new(ChipKind::FlipT), &[Id::CLOCK]);
    let seen = [(); 4].map(|()| {
        flip.tick();
        flip.value(Id::OUT)
    });
    assert_eq!(seen, [1, 0, 1, 0]);

    let mut flip = bench(Chip::new(ChipKind::FlipJk), &[Id::SET, Id::RESET, Id::CLOCK]);
    let seen = [(1, 0), (0, 0), (1, 1), (1, 1), (0, 1)].map(|(set, reset)| {
        flip.set(Id::SET, set);
        flip.set(Id::RESET, reset);
        flip.tick();
        flip.value(Id::OUT)
    });
    assert_eq!(seen, [1, 1, 0, 1, 0]);
}

#[test]
fn a_register_takes_a_number_when_it_is_told() {
    let mut register = bench(part(ChipKind::Register, 8), &[D, Id::ENABLE, Id::CLOCK, Id::CLEAR]);
    register.set(D, 77);
    register.tick();
    assert_eq!(register.value(Id::OUT), 0);
    register.set(Id::ENABLE, 1);
    register.tick();
    assert_eq!(register.value(Id::OUT), 77);
    register.set(Id::CLEAR, 1);
    assert_eq!(register.value(Id::OUT), 0);
}

#[test]
fn a_shift_register_passes_its_bits_along() {
    let mut register = bench(part(ChipKind::ShiftRegister, 4), &[D, Id::CLOCK]);
    let seen = [1, 0, 1, 1, 0].map(|bit| {
        register.set(D, bit);
        register.tick();
        (register.value(Id::OUT), register.value(Id::OUT_B))
    });
    assert_eq!(seen, [(1, 0), (0b10, 0), (0b101, 0), (0b1011, 1), (0b0110, 0)]);
}

#[test]
fn a_counter_goes_up_down_and_around() {
    let inputs = [D, Id::LOAD, Id::DOWN, Id::CLOCK];
    let mut counter = bench(part(ChipKind::Counter, 2), &inputs);
    let tick = |counter: &mut Bench| {
        counter.tick();
        (counter.value(Id::OUT), counter.value(Id::OUT_B))
    };
    let up = [(); 5].map(|()| tick(&mut counter));
    assert_eq!(up, [(1, 0), (2, 0), (3, 1), (0, 0), (1, 0)]);
    counter.set(Id::DOWN, 1);
    assert_eq!([(); 2].map(|()| tick(&mut counter)), [(0, 1), (3, 0)]);
    counter.set(D, 2);
    counter.set(Id::LOAD, 1);
    assert_eq!(tick(&mut counter), (2, 0));
}

#[test]
fn a_memory_writes_and_reads_by_its_address() {
    let inputs = [D, Id::ADDRESS, Id::WRITE, Id::CLOCK];
    let mut ram = Bench::new(part(ChipKind::Ram, 8), &[7, 8], &inputs);
    assert_eq!(ram.value(Id::OUT), 7);
    for (address, value) in [(1, 11), (15, 255)] {
        ram.set(Id::ADDRESS, address);
        ram.set(D, value);
        ram.set(Id::WRITE, 1);
        ram.tick();
        ram.set(Id::WRITE, 0);
        ram.set(D, 0);
        ram.tick();
    }
    let seen = [0, 1, 2, 15].map(|address| {
        ram.set(Id::ADDRESS, address);
        ram.value(Id::OUT)
    });
    assert_eq!(seen, [7, 11, 0, 255]);

    let mut rom = Bench::new(part(ChipKind::Rom, 8), &[1, 2, 3], &[Id::ADDRESS]);
    rom.set(Id::ADDRESS, 2);
    assert_eq!(rom.value(Id::OUT), 3);
}

#[test]
fn a_bank_reads_two_at_once() {
    let inputs = [D, Id::WRITE_ADDRESS, Id::WRITE, Id::CLOCK, Id::ADDRESS, Id::ADDRESS_B];
    let mut bank = bench(part(ChipKind::Bank, 8), &inputs);
    bank.set(Id::WRITE, 1);
    for (address, value) in [(1, 40), (3, 2)] {
        bank.set(Id::WRITE_ADDRESS, address);
        bank.set(D, value);
        bank.tick();
    }
    bank.set(Id::ADDRESS, 1);
    bank.set(Id::ADDRESS_B, 3);
    assert_eq!([Id::OUT, Id::OUT_B].map(|pin| bank.value(pin)), [40, 2]);
}

#[test]
fn a_row_and_a_stack() {
    for (kind, order) in [(ChipKind::Fifo, [5, 6]), (ChipKind::Stack, [6, 5])] {
        let chip = Chip { choice: 1, ..part(kind, 8) };
        let mut queue = bench(chip, &[D, Id::PUSH, Id::POP, Id::CLOCK]);
        let ends = |queue: &Bench| [Id::OUT_B, Id::OUT_C].map(|pin| queue.value(pin));
        assert_eq!(ends(&queue), [1, 0], "empty");
        queue.set(Id::PUSH, 1);
        // The third one does not fit.
        for value in [5, 6, 7] {
            queue.set(D, value);
            queue.tick();
        }
        assert_eq!(ends(&queue), [0, 1], "full");
        queue.set(Id::PUSH, 0);
        queue.set(Id::POP, 1);
        let seen = [(); 2].map(|()| {
            let next = queue.value(Id::OUT);
            queue.tick();
            next
        });
        assert_eq!(seen, order, "{kind:?}");
        assert_eq!(ends(&queue), [1, 0]);
    }
}
