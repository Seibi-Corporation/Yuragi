//! Somebody who presses everything, with no order: the app never breaks, and
//! its history always goes all the way back and forward.

use egui::{Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, TouchPhase, pos2, vec2};
use yuragi::features::settings::Motion;

use crate::helpers::{AppHarness, Scene};

const SIZE: egui::Vec2 = vec2(1000.0, 700.0);

/// Numbers that look without order, and are always the same.
struct Luck(u64);

impl Luck {
    fn next(&mut self, most: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 8) % most
    }

    fn place(&mut self) -> Pos2 {
        pos2(self.next(1000) as f32, self.next(700) as f32)
    }
}

fn act(harness: &mut AppHarness, luck: &mut Luck) -> String {
    let modifiers = [
        Modifiers::NONE,
        Modifiers::NONE,
        Modifiers::COMMAND,
        Modifiers::SHIFT,
        Modifiers::ALT,
        Modifiers::COMMAND | Modifiers::SHIFT,
    ][luck.next(6) as usize];
    let press = |harness: &mut AppHarness, pos, button, pressed| {
        harness.event(Event::PointerButton { pos, button, pressed, modifiers });
    };
    match luck.next(10) {
        0..=3 => {
            let key = Key::ALL[luck.next(Key::ALL.len() as u64) as usize];
            harness.key_press_modifiers(modifiers, key);
            format!("{modifiers:?} {key:?}")
        }
        4 => {
            let words = ["a", "42", "x_1^2", "graph TD; A-->B", "-", "{", "ñ漢", ""];
            let words = words[luck.next(words.len() as u64) as usize];
            harness.event(Event::Text(words.to_owned()));
            format!("writes {words}")
        }
        5..=6 => {
            let (from, to) = (luck.place(), luck.place());
            harness.event(Event::PointerMoved(from));
            harness.step();
            press(harness, from, PointerButton::Primary, true);
            harness.step();
            harness.event(Event::PointerMoved(to));
            harness.step();
            press(harness, to, PointerButton::Primary, false);
            format!("drags {from:?} {to:?}")
        }
        7 => {
            let (unit, phase) = (MouseWheelUnit::Point, TouchPhase::Move);
            let source = egui::MouseWheelSource::Wheel;
            let delta = vec2(0.0, luck.next(400) as f32 - 200.0);
            harness.event(Event::MouseWheel { unit, delta, modifiers, phase, source });
            format!("rolls {delta:?}")
        }
        which => {
            let pos = luck.place();
            let is_other = which == 9 && luck.next(3) == 0;
            let button = if is_other { PointerButton::Secondary } else { PointerButton::Primary };
            harness.event(Event::PointerMoved(pos));
            harness.step();
            press(harness, pos, button, true);
            harness.step();
            press(harness, pos, button, false);
            format!("presses {pos:?} {button:?}")
        }
    }
}

type Opens = fn(Scene) -> AppHarness;

fn play(seed: u64, open: Opens, times: u32) {
    let mut luck = Luck(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let motion = if seed.is_multiple_of(2) { Motion::Full } else { Motion::Reduced };
    let mut harness = open(Scene { size: SIZE, motion, ..Scene::default() });
    let mut last = Vec::new();
    for number in 0..times {
        let said = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let said = act(&mut harness, &mut luck);
            harness.run_steps(2);
            let editor = harness.state().editor();
            let camera = editor.camera;
            let is_right = camera.zoom().is_finite() && camera.seen().is_finite();
            assert!(is_right, "the camera after {said}");
            let odd = editor.diagram().shapes().iter().find(|shape| !shape.frame.is_finite());
            assert!(odd.is_none(), "{odd:?} after {said}");
            said
        }));
        match said {
            Ok(said) => last.push(said),
            Err(_) => {
                panic!("seed {seed}, after {number}: {:#?}", &last[last.len().max(25) - 25..])
            }
        }
    }
    let editor = harness.state_mut().editor_mut();
    editor.stop_test();
    for _ in 0..1000 {
        editor.undo();
    }
    for _ in 0..1000 {
        editor.redo();
    }
    harness.run_steps(4);
}

const OPENS: [Opens; 12] = [
    Scene::open_sample,
    Scene::open_editor,
    Scene::open_plan,
    Scene::open_lanes,
    Scene::open_rhythm,
    Scene::open_logic,
    Scene::open_blocks,
    Scene::open_cubes,
    Scene::open_ideas,
    Scene::open_links,
    Scene::open_curve,
    Scene::open_animation,
];

#[test]
fn pressing_everything_never_breaks_it() {
    for (seed, open) in OPENS.into_iter().enumerate() {
        play(seed as u64, open, 150);
    }
}

#[test]
#[ignore = "it takes long: to look for what nobody found yet"]
fn pressing_everything_for_a_long_time() {
    let from = std::env::var("MONKEY").map_or(100, |from| from.parse().unwrap());
    let many = std::env::var("MONKEYS").map_or(120, |many| many.parse().unwrap());
    for seed in from..from + many {
        play(seed, OPENS[seed as usize % OPENS.len()], 1200);
    }
}
