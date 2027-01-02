//! Screens, keys and the processor.

use egui::pos2;
use yuragi::features::editor::{
    Assembler, Chip, ChipKind, CodeProblemKind, DevicePlaces, Devices, DigitShape, EditorState,
    ObjectId, PinId as Id, Player, Reading,
};

use crate::helpers::bench::{Bench, part};
use crate::helpers::sample_logic::{draw_computer, gate, wire};

/// Runs a program and gives everything that it wrote, with its port.
fn run(code: &str, input: u64) -> Vec<(u64, u64)> {
    let mut state = EditorState::default();
    let clock = gate(&mut state, ChipKind::Push, 0.0, 0.0);
    let number =
        state.add_chip(Chip { value: input, ..part(ChipKind::Constant, 8) }, pos2(0.0, 200.0));
    let cpu = gate(&mut state, ChipKind::Cpu, 300.0, 0.0);
    state.set_code(cpu, code.to_owned());
    wire(&mut state, clock, cpu, Id::CLOCK);
    wire(&mut state, number, cpu, Id::FIRST);
    let mut player = Player::start(state.diagram());
    let read = |player: &Player, pin| match player.reading(cpu, Some(pin)).unwrap().0 {
        Reading::Value(value) => value,
        other => panic!("{other:?}"),
    };
    let mut written = Vec::new();
    for _ in 0..500 {
        player.hold(clock, true);
        player.hold(clock, false);
        if read(&player, Id::OUT_C) == 1 {
            written.push((read(&player, Id::OUT), read(&player, Id::OUT_B)));
        }
        if read(&player, Id::OUT_D) == 1 {
            return written;
        }
    }
    panic!("it never ends: {written:?}");
}

fn numbers(code: &str) -> Vec<u64> {
    run(code, 0).into_iter().map(|(value, _)| value).collect()
}

#[test]
fn a_program_that_adds_the_two_before() {
    let code = "
        mov a, 0        ; the first two
        mov b, 1
    again:
        out a
        mov c, a
        add c, b
        mov a, b
        mov b, c
        jnc again       ; until it does not fit
        hlt";
    assert_eq!(numbers(code), [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144]);
}

#[test]
fn a_program_that_calls_keeps_and_reads() {
    let code = "
        in d
        push d
        call double
        out d, 3
        pop d
        out d, 0x4
        mov [b], ','
        mov a, [0]
        out a
        out ';'
        hlt
    double: shl d, 1
        ret";
    assert_eq!(run(code, 21), [(42, 3), (21, 4), (44, 0), (59, 0)]);
}

#[test]
fn sums_in_a_program() {
    let code = "
        mov a, 200
        mul a, 2
        out a
        mov a, 7
        div a, 2
        out a
        div a, 0
        out a
        mov a, -1
        shr a, 4
        not a
        out a
        mov a, 0b1100
        and a, 0b1010
        or a, 1
        xor a, 0b11
        out a
        dec a
        cmp a, 9
        jz end
        out 99
    end: hlt";
    assert_eq!(numbers(code), [144, 3, 255, 240, 10]);
}

#[test]
fn a_mistake_says_its_line() {
    let problem = |code: &str| {
        let problem = Assembler::read(code).unwrap_err();
        (problem.line, problem.kind)
    };
    let word = |word: &str| word.to_owned();
    assert_eq!(problem("nop\n\njump a"), (3, CodeProblemKind::UnknownOrder(word("jump"))));
    assert_eq!(problem("mov a, e"), (1, CodeProblemKind::UnknownWord(word("e"))));
    assert_eq!(problem("jmp there"), (1, CodeProblemKind::UnknownWord(word("there"))));
    assert_eq!(problem("mov a"), (1, CodeProblemKind::WrongOperands(word("mov"))));
    assert_eq!(problem("inc 5"), (1, CodeProblemKind::WrongOperands(word("inc"))));
    assert_eq!(Assembler::read("; nothing\n\n"), Ok(Vec::new()));

    let mut state = EditorState::default();
    let cpu = gate(&mut state, ChipKind::Cpu, 0.0, 0.0);
    state.set_code(cpu, "what".to_owned());
    let player = Player::start(state.diagram());
    assert_eq!(player.reading(cpu, Some(Id::OUT)).unwrap().0, Reading::Fight);
}

fn written(player: &Player, screen: ObjectId) -> Vec<String> {
    Devices::lines(&player.circuit().unwrap().keeps(screen).unwrap().cells)
}

#[test]
fn a_processor_writes_in_a_screen() {
    let mut state = EditorState::default();
    let [clock, _, screen, digits] = draw_computer(&mut state);
    state.set_chip(clock, Chip::new(ChipKind::Push));
    let mut player = Player::start(state.diagram());
    for _ in 0..40 {
        player.hold(clock, true);
        player.hold(clock, false);
    }
    assert_eq!(written(&player, screen), ["Hey!"]);
    assert_eq!(player.reading(digits, Some(1)).unwrap().0, Reading::Value(33));
}

#[test]
fn a_screen_goes_up_when_it_is_full() {
    let mut screen = Bench::new(
        Chip::new(ChipKind::TextScreen),
        &[],
        &[Id::FIRST, Id::WRITE, Id::CLOCK, Id::CLEAR],
    );
    screen.set(Id::WRITE, 1);
    let letters = "one\ntwo\nthree\nfour\nfive-is-longer-than-a-line\x08!";
    for letter in letters.bytes() {
        screen.set(Id::FIRST, letter.into());
        screen.tick();
    }
    let lines = written(screen.player(), screen.part);
    assert_eq!(lines, ["three", "four", "five-is-longer-t", "han-a-lin!"]);
    screen.set(Id::CLEAR, 1);
    assert_eq!(written(screen.player(), screen.part), [""]);
}

#[test]
fn a_matrix_is_written_row_by_row() {
    let inputs = [Id::ADDRESS, Id::FIRST, Id::WRITE, Id::CLOCK];
    let mut matrix = Bench::new(part(ChipKind::Matrix, 8), &[], &inputs);
    matrix.set(Id::WRITE, 1);
    for (row, value) in [(0, 0xFF), (5, 0x81)] {
        matrix.set(Id::ADDRESS, row);
        matrix.set(Id::FIRST, value);
        matrix.tick();
    }
    let keep = matrix.player().circuit().unwrap().keeps(matrix.part).unwrap();
    assert_eq!(keep.cells, [0xFF, 0, 0, 0, 0, 0x81, 0, 0]);
}

#[test]
fn keys_say_what_they_are() {
    let mut state = EditorState::default();
    let [dip, keypad, keyboard] = [ChipKind::Dip, ChipKind::Keypad, ChipKind::Keyboard]
        .map(|kind| gate(&mut state, kind, 0.0, 0.0));
    let clock = gate(&mut state, ChipKind::Push, -300.0, 0.0);
    let on = gate(&mut state, ChipKind::Power, -300.0, 200.0);
    wire(&mut state, clock, keyboard, Id::CLOCK);
    wire(&mut state, on, keyboard, Id::POP);
    let mut player = Player::start(state.diagram());
    let read = |player: &Player, id, pin| player.reading(id, Some(pin)).unwrap().0;
    player.set_keys(dip, 0b101);
    assert_eq!(read(&player, dip, Id::OUT), Reading::Value(5));
    player.set_keys(keypad, 1 << 11);
    assert_eq!(read(&player, keypad, Id::OUT_B), Reading::Value(1));
    player.set_keys(keypad, 0);
    assert_eq!(read(&player, keypad, Id::OUT), Reading::Value(11), "the last one stays");
    assert_eq!(read(&player, keypad, Id::OUT_B), Reading::Value(0));
    player.type_in(keyboard, b"hi");
    assert_eq!(read(&player, keyboard, Id::OUT), Reading::Value(u64::from(b'h')));
    player.hold(clock, true);
    assert_eq!(read(&player, keyboard, Id::OUT), Reading::Value(u64::from(b'i')));
    player.hold(clock, false);
    player.hold(clock, true);
    assert_eq!(read(&player, keyboard, Id::OUT_B), Reading::Value(0));
}

#[test]
fn every_light_and_key_is_inside_its_device() {
    for kind in ChipKind::DEVICES {
        let chip = Chip::new(kind);
        let frame = egui::Rect::from_min_size(pos2(0.0, 0.0), chip.size());
        let screen = DevicePlaces::screen(&chip, frame);
        let ([across, down], size) = DevicePlaces::grid(&chip);
        for index in 0..across * down {
            let place = DevicePlaces::place(&chip, screen, index);
            assert!(frame.expand(0.01).contains_rect(place), "{kind:?} {index}");
        }
        // WCAG 2.5.8: what is pressed has 24 pixels at least.
        if matches!(kind, ChipKind::Dip | ChipKind::Keypad | ChipKind::Keyboard) {
            assert!(size.min_elem() >= 24.0, "{kind:?}");
        }
    }
}

#[test]
fn every_digit_is_another_one() {
    let mut all: Vec<_> = (0..16).map(DigitShape::strokes_of).collect();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 16);
}
