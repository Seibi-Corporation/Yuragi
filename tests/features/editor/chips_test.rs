//! Buses, choosers and sums.

use egui::pos2;
use yuragi::features::editor::{
    CellsText, Chip, ChipKind, DiagramFile, EditorState, Fork, PinId as Id, Reading, ShiftWay,
};

use crate::helpers::bench::{Bench, answer, part};

const A: u32 = Id::FIRST;
const B: u32 = Id::SECOND;

/// The first output of a part of 8 bits with these two numbers.
fn both(kind: ChipKind, a: u64, b: u64) -> Vec<u64> {
    answer(part(kind, 8), &[(A, a), (B, b)], &[Id::OUT, Id::OUT_B])
}

#[test]
fn a_bus_goes_in_parts_and_comes_back() {
    let splitter = Chip { inputs: 3, ..part(ChipKind::Splitter, 8) };
    // 8 bits in 3 parts: 2, 3 and 3.
    let widths: Vec<_> = (0..3).map(|index| splitter.portion(index)).collect();
    assert_eq!(widths, [(0, 2), (2, 3), (5, 3)]);
    let parts = answer(splitter, &[(A, 0b1010_1101)], &[Id::OUT, Id::OUT + 1, Id::OUT + 2]);
    assert_eq!(parts, [0b01, 0b011, 0b101]);
    let joiner = Chip { kind: ChipKind::Joiner, ..splitter };
    let bus = answer(joiner, &[(A, parts[0]), (B, parts[1]), (3, parts[2])], &[Id::OUT]);
    assert_eq!(bus, [0b1010_1101]);
}

#[test]
fn a_transceiver_goes_one_way_or_the_other() {
    let mut bench =
        Bench::new(part(ChipKind::Transceiver, 4), &[], &[A, Id::CONTROL, Id::CONTROL_B]);
    bench.set(A, 9);
    bench.set(Id::CONTROL, 1);
    assert_eq!(bench.reads(Id::OUT), Reading::Loose, "it is not told to speak");
    bench.set(Id::CONTROL_B, 1);
    assert_eq!(bench.value(Id::OUT), 9);
    bench.set(Id::CONTROL, 0);
    assert_eq!(bench.reads(Id::OUT), Reading::Loose);
}

#[test]
fn choosers_take_a_line_to_its_place() {
    let mux = Chip { choice: 2, ..part(ChipKind::Mux, 4) };
    let inputs = [(1, 3), (2, 5), (3, 7), (4, 9)];
    for (index, (_, value)) in (0_u64..).zip(inputs) {
        let all = [&inputs[..], &[(Id::CONTROL, index)]].concat();
        assert_eq!(answer(mux, &all, &[Id::OUT]), [value]);
    }
    let outputs = [101, 102, 103, 104];
    let demux = Chip { kind: ChipKind::Demux, ..mux };
    assert_eq!(answer(demux, &[(A, 6), (Id::CONTROL, 2)], &outputs), [0, 0, 6, 0]);
    let decoder = Chip::new(ChipKind::Decoder);
    assert_eq!(answer(decoder, &[(A, 3)], &outputs), [0, 0, 0, 1]);
    // The highest one wins, and it says if there was any.
    let encoder = Chip::new(ChipKind::Encoder);
    let ends = [Id::OUT, Id::OUT_B];
    assert_eq!(answer(encoder, &[(1, 1), (3, 1), (4, 0)], &ends), [2, 1]);
    assert_eq!(answer(encoder, &[(1, 0), (3, 0)], &ends), [0, 0]);
}

#[test]
fn sums_carry_what_does_not_fit() {
    let ends = [Id::OUT, Id::OUT_B];
    let half = Chip::new(ChipKind::HalfAdder);
    assert_eq!(answer(half, &[(A, 1), (B, 1)], &ends), [0, 1]);
    let full = Chip::new(ChipKind::FullAdder);
    assert_eq!(answer(full, &[(A, 1), (B, 1), (Id::CARRY, 1)], &ends), [1, 1]);
    assert_eq!(both(ChipKind::Adder, 200, 100), [44, 1]);
    assert_eq!(both(ChipKind::Subtractor, 5, 7), [254, 1]);
    assert_eq!(both(ChipKind::Subtractor, 7, 5), [2, 0]);
    assert_eq!(both(ChipKind::Multiplier, 200, 100), [32, 78]);
    assert_eq!(both(ChipKind::Divider, 200, 30), [6, 20]);
    assert_eq!(answer(part(ChipKind::Negator, 8), &[(A, 1)], &[Id::OUT]), [255]);
}

#[test]
fn numbers_with_sign_are_other_numbers() {
    let signed = |kind| Chip { is_signed: true, ..part(kind, 8) };
    let ends = [Id::OUT, Id::OUT_B];
    // 254 is -2, and 253 is -3.
    let inputs = [(A, 254), (B, 3)];
    assert_eq!(answer(signed(ChipKind::Multiplier), &inputs, &ends), [250, 255]);
    let inputs = [(A, 249), (B, 2)];
    assert_eq!(answer(signed(ChipKind::Divider), &inputs, &ends), [253, 255]);
    let order = [Id::OUT, Id::OUT_B, Id::OUT_C];
    assert_eq!(answer(part(ChipKind::Comparator, 8), &inputs, &order), [1, 0, 0]);
    assert_eq!(answer(signed(ChipKind::Comparator), &inputs, &order), [0, 0, 1]);
    let extender = part(ChipKind::Extender, 8);
    assert_eq!(answer(extender, &[(A, 254)], &[Id::OUT]), [254]);
    assert_eq!(answer(signed(ChipKind::Extender), &[(A, 254)], &[Id::OUT]), [0xFFFE]);
}

#[test]
fn nobody_knows_how_many_times_zero_fits() {
    let mut bench = Bench::new(part(ChipKind::Divider, 8), &[], &[A, B]);
    bench.set(A, 7);
    assert_eq!(bench.reads(Id::OUT), Reading::Fight);
    bench.set(B, 7);
    assert_eq!(bench.value(Id::OUT), 1);
}

#[test]
fn a_shifter_moves_in_four_ways() {
    let shift = |shift| {
        let chip = Chip { shift, ..part(ChipKind::Shifter, 8) };
        answer(chip, &[(A, 0b1001_0110), (B, 2)], &[Id::OUT])[0]
    };
    assert_eq!(shift(ShiftWay::Left), 0b0101_1000);
    assert_eq!(shift(ShiftWay::Right), 0b0010_0101);
    assert_eq!(shift(ShiftWay::Signed), 0b1110_0101);
    assert_eq!(shift(ShiftWay::Around), 0b0101_1010);
}

#[test]
fn an_alu_does_what_its_number_says() {
    for (operation, expected) in
        [[15, 0, 0], [9, 0, 0], [0, 1, 0], [15, 0, 0], [15, 0, 0], [96, 0, 0], [1, 0, 0], [0, 1, 0]]
            .into_iter()
            .enumerate()
    {
        let inputs = [(A, 12), (B, 3), (Id::CONTROL, operation as u64)];
        let ends = [Id::OUT, Id::OUT_B, Id::OUT_C];
        assert_eq!(answer(part(ChipKind::Alu, 8), &inputs, &ends), expected, "{operation}");
    }
}

#[test]
fn every_part_has_its_pins_inside_and_apart() {
    for kind in ChipKind::all() {
        let most = kind.most_choice().map(|most| most.min(5));
        for chip in [Chip::new(kind), Chip { choice: most.unwrap_or(1), ..Chip::new(kind) }] {
            assert!(chip.is_right(), "{kind:?}");
            let frame = egui::Rect::from_min_size(pos2(0.0, 0.0), chip.size());
            let pins = chip.pins();
            for (index, pin) in pins.iter().enumerate() {
                assert!(pin.is_right(), "{kind:?} {pin:?}");
                for other in &pins[..index] {
                    assert_ne!(pin.id, other.id, "{kind:?}");
                    let apart = pin.place(frame).distance(other.place(frame));
                    assert!(apart >= 15.9, "{kind:?}: {pin:?} {other:?}, {apart}");
                }
            }
        }
    }
}

#[test]
fn a_line_that_forks_has_one_dot() {
    let start = pos2(0.0, 0.0);
    let turn = |x, y| vec![start, pos2(x, 0.0), pos2(x, y), pos2(100.0, y)];
    assert_eq!(Fork::of(&turn(40.0, 50.0), &turn(60.0, 80.0)), Some(pos2(40.0, 0.0)));
    assert_eq!(Fork::of(&turn(40.0, 50.0), &turn(40.0, -50.0)), Some(pos2(40.0, 0.0)));
    assert_eq!(Fork::of(&turn(40.0, 50.0), &turn(40.0, 80.0)), Some(pos2(40.0, 50.0)));
    assert_eq!(Fork::of(&turn(40.0, 50.0), &turn(40.0, 50.0)), None);
    assert_eq!(Fork::of(&turn(40.0, 50.0), &turn(-40.0, 50.0)), None);
    // One that only ends before the other one.
    assert_eq!(Fork::of(&[start, pos2(40.0, 0.0)], &[start, pos2(90.0, 0.0)]), None);
}

#[test]
fn what_a_memory_has_is_written_in_hexadecimal() {
    assert_eq!(CellsText::write(&[0, 10, 255, 4096]), "00 0A FF 1000");
    assert_eq!(CellsText::read("3f, 0A\n1", 255, 4), Ok(vec![63, 10, 1]));
    assert_eq!(CellsText::read("3f xy", 255, 4), Err("xy".to_owned()));
    assert_eq!(CellsText::read("100", 255, 4), Err("100".to_owned()));
    assert_eq!(CellsText::read("1 2 3", 255, 2), Err("3".to_owned()));
}

#[test]
fn every_part_goes_in_the_file() {
    let mut state = EditorState::default();
    for (index, kind) in ChipKind::all().enumerate() {
        let id = state.add_chip(Chip::new(kind), pos2(index as f32 * 200.0, 0.0));
        if kind.has_cells() {
            state.set_cells(id, vec![1, 2, 255]);
        }
    }
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = |text: &str| serde_json::from_str::<DiagramFile>(text).unwrap().into_draft();
    assert_eq!(&read(&text).unwrap().diagram, state.diagram());
    // More words than any memory can have.
    let many = ["255,"; Chip::MOST_CELLS + 1].concat();
    assert!(read(&text.replacen("[1,2,255]", &format!("[{many}1]"), 1)).is_err());
}
