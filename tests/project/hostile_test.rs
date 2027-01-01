//! Nothing that comes from outside can close the app: texts, files, pictures
//! and sounds that are wrong in many ways.

use egui::{Pos2, Rect, vec2};
use serde_json::{Value, to_string, to_value};
use yuragi::features::editor::{
    Assembler, Compiled, Diagram, DiagramFile, Drawio, EditorState, LibraryFile, MotionText,
    Player, SoundReader, SvgReader, TruthTable, Typesetter,
};

use crate::helpers::hostile::{Chance, spoil, spoil_bytes, spoil_values, survive, tries};
use crate::helpers::math_scenes::{SQUARES, add_formula};
use crate::helpers::sample_sound::draw_sounds;
use crate::helpers::{
    Scene, beat_scenes, idea_scenes, lane_scenes, sample_circuit, sample_cubes, sample_diagram,
    sample_drawing, sample_film, sample_lever, sample_library, sample_logic, sample_picture,
    sample_texts, sample_uml,
};

/// A button, its dust, and what it moves.
const CUBES: [&str; 3] = ["L d R>2 d l", "B d s> S ..", "E C> V> D X"];

/// One diagram of each kind of thing that the app knows.
fn samples() -> Vec<Value> {
    let draw = |draw: &dyn Fn(&mut EditorState)| {
        let mut state = EditorState::default();
        draw(&mut state);
        state.diagram().clone()
    };
    let all = [
        draw(&|state| _ = sample_diagram::draw_sample(state)),
        draw(&|state| _ = sample_circuit::draw_circuit(state)),
        draw(&|state| {
            sample_circuit::draw_circuit(state);
            sample_circuit::draw_script(state);
        }),
        draw(&|state| _ = sample_drawing::draw_bitten(state)),
        draw(&|state| _ = sample_film::draw_film(state)),
        draw(&|state| _ = sample_film::draw_curves(state)),
        draw(&|state| _ = sample_lever::draw_lever(state, None)),
        draw(&|state| _ = sample_logic::draw_adder(state)),
        draw(&|state| _ = sample_logic::draw_computer(state)),
        draw(&|state| _ = sample_uml::draw_uml(state)),
        draw(&draw_sounds),
        draw(&|state| {
            sample_diagram::draw_sample(state);
            state.add_page();
            sample_diagram::draw_sample(state);
        }),
        draw(&|state| _ = add_formula(state, SQUARES)),
        draw(&|state| {
            state.set_view(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0)));
            beat_scenes::draw_beats(state);
        }),
        draw(&|state| _ = idea_scenes::draw_map(state)),
        draw(&|state| _ = lane_scenes::draw_lanes(state)),
        sample_cubes::world(&CUBES),
    ];
    all.iter().map(|one| to_value(DiagramFile::from_diagram(one)).unwrap()).collect()
}

#[test]
fn the_texts_of_other_tools() {
    for seed in tries(6000) {
        let mut chance = Chance::new(seed);
        let (kind, text) = *chance.one(&sample_texts::ALL);
        let text = spoil(text, &mut chance);
        survive("a text", seed, &|| format!("{kind:?}\n{text}"), || _ = kind.read(&text));
    }
}

#[test]
fn the_code_that_a_person_writes() {
    const PROGRAM: &str = "let total = 0;\nfor i in 1..10 { if i % 2 == 0 { total += i * 3; } \
         else { total = total - (i << 1); } }\nwhile total > 5 { total -= 1; }\nprint(total);";
    const MOTION: &str = "at 0.0: scale 1, turn 0\nat 0.3: scale 1.3 0.8, turn 5\nat 1: move 4 -3";
    for seed in tries(6000) {
        let mut chance = Chance::new(seed);
        let text = spoil(PROGRAM, &mut chance);
        survive("a program", seed, &|| text.clone(), || {
            if let Ok(done) = Compiled::of(&text, 8) {
                _ = (done.assembly(), done.picture());
            }
        });
        let text = spoil(sample_logic::GREETING, &mut chance);
        survive("some assembly", seed, &|| text.clone(), || _ = Assembler::read(&text));
        let text = spoil(MOTION, &mut chance);
        survive("an animation", seed, &|| text.clone(), || _ = MotionText::read(&text));
    }
}

#[test]
fn the_files_of_draw_io() {
    for seed in tries(1500) {
        let mut chance = Chance::new(seed);
        let text = spoil(sample_texts::DRAWIO, &mut chance);
        survive("a file of draw.io", seed, &|| text.clone(), || _ = Drawio::read(text.as_bytes()));
    }
}

#[test]
fn the_formulas() {
    const FORMULAS: [&str; 5] = [
        SQUARES,
        r"\left( \begin{bmatrix} a & b \\ c & d \end{bmatrix} \right)^{-1}_{i,j} \overbrace{x}^{n}",
        r"\sum_{n=1}^{\infty} \text{opción } \frac{1}{n^2} \color{#ff0000} \boxed{\hat{x}} \rule{2em}{1em}",
        r"\begin{array}{c|c:c} 1 & 2 & 3 \\ \hdashline 4 & 5 & 6 \end{array} \hspace{3em} \Huge \tag{1}",
        r"\def\f#1{\sqrt{#1 + #1}} \f{\f{x}} \ce{2H2 + O2 -> 2H2O} \xrightarrow[abc]{def}",
    ];
    for seed in tries(4000) {
        let mut chance = Chance::new(seed);
        let text = spoil(chance.one(&FORMULAS), &mut chance);
        survive("a formula", seed, &|| text.clone(), || _ = Typesetter::set(&text));
    }
}

#[test]
fn the_drawings() {
    for seed in tries(3000) {
        let mut chance = Chance::new(seed);
        let text = spoil(sample_drawing::ROBOT, &mut chance);
        survive("a drawing", seed, &|| text.clone(), || _ = SvgReader::read(&text));
    }
}

#[test]
fn the_pictures_and_the_sounds() {
    use image::ImageFormat::{Jpeg, Png};
    let pictures = [Png, Jpeg].map(|format| sample_picture::sunset(24, 16, format));
    let sound = crate::helpers::sample_sound::sound(0.2, 440.0);
    for seed in tries(1500) {
        let mut chance = Chance::new(seed);
        let bytes = spoil_bytes(chance.one(&pictures), &mut chance);
        survive("a picture", seed, &|| format!("{bytes:?}"), || {
            _ = yuragi::features::editor::PictureReader::read(bytes.clone());
        });
        let bytes = spoil_bytes(sound.bytes(), &mut chance);
        survive("a sound", seed, &|| format!("{} bytes", bytes.len()), || {
            _ = SoundReader::read(bytes.clone());
        });
    }
}

#[test]
fn the_files_of_diagrams() {
    let samples = samples();
    let (mut opened, mut count) = (0, 0);
    for seed in tries(4000) {
        let mut chance = Chance::new(seed);
        let mut value = chance.one(&samples).clone();
        spoil_values(&mut value, &mut chance);
        count += 1;
        survive("a diagram", seed, &|| to_string(&value).unwrap(), || {
            let Ok(file) = serde_json::from_value::<DiagramFile>(value.clone()) else { return };
            let Ok(draft) = file.into_draft() else { return };
            opened += 1;
            use_it(draft.diagram);
        });
    }
    assert!(opened * 5 > count, "only {opened} of {count} were opened: it proves nothing");
}

/// What the app does with any diagram that it opens, without its window.
fn use_it(diagram: Diagram) {
    let again = DiagramFile::from_diagram(&diagram).into_draft();
    assert!(again.is_ok(), "what was opened can be saved and opened");
    _ = TruthTable::of(&diagram);
    let mut player = Player::start(&diagram);
    for shape in diagram.shapes() {
        player.press(shape.id);
    }
    for tenth in 1..20 {
        player.go_on(f64::from(tenth) / 10.0);
    }
    let mut state = EditorState::default();
    state.replace(diagram);
    state.select_all();
    state.arrange();
    state.fit_all();
    state.undo();
}

#[test]
fn the_files_of_the_library() {
    let library = to_value(LibraryFile::from_library(&sample_library::sample_library())).unwrap();
    for seed in tries(1500) {
        let mut chance = Chance::new(seed);
        let mut value = library.clone();
        spoil_values(&mut value, &mut chance);
        survive("a library", seed, &|| to_string(&value).unwrap(), || {
            if let Ok(file) = serde_json::from_value::<LibraryFile>(value.clone()) {
                _ = file.into_library();
            }
        });
    }
}

/// The same files, now in the window.
#[test]
fn the_window_draws_what_it_opens() {
    let samples = samples();
    let mut harness = Scene::default().open_editor();
    // As in a real window: a letter that no font has is a box.
    harness.ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Tofu);
    for seed in tries(250) {
        let mut chance = Chance::new(seed);
        let mut value = chance.one(&samples).clone();
        spoil_values(&mut value, &mut chance);
        let text = to_string(&value).unwrap();
        let Ok(file) = serde_json::from_value::<DiagramFile>(value) else { continue };
        let Ok(draft) = file.into_draft() else { continue };
        survive("the window", seed, &|| text.clone(), || {
            let editor = harness.state_mut().editor_mut();
            editor.replace(draft.diagram);
            editor.fit_all();
            harness.run_steps(2);
            harness.state_mut().editor_mut().select_all();
            harness.run_steps(1);
            harness.state_mut().editor_mut().start_test();
            harness.run_steps(3);
            harness.state_mut().editor_mut().stop_test();
        });
    }
}

/// Small files that would be endless work.
#[test]
fn the_drawings_that_never_end() {
    let wrap = |inside: &str| {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9">{inside}</svg>"#)
    };
    let rect = r#"<rect id="u0" width="1" height="1"/>"#;
    let mut laughs = rect.to_owned();
    for step in 1..30 {
        let used = format!(r##"<use href="#u{}"/>"##, step - 1).repeat(10);
        laughs += &format!(r#"<g id="u{step}">{used}</g>"#);
    }
    let deep = "<g>".repeat(50_000) + rect + &"</g>".repeat(50_000);
    let all = [
        ("a very large arc", r#"<path d="M0 8A81e39 8 0 0 1 8 0"/>"#.to_owned()),
        ("a very long line", r#"<path stroke="red" d="M0 0H99999999999999"/>"#.to_owned()),
        ("copies of copies", laughs),
        ("groups in groups", deep),
        ("one that uses itself", r##"<g id="a"><use href="#a"/></g>"##.to_owned()),
    ];
    for (name, inside) in all {
        survive(name, 0, &|| name.to_owned(), || _ = SvgReader::read(&wrap(&inside)));
    }
    // And one that is small and right is still read.
    let fine = r#"<path d="M0 8a1.5e1 8 0 0 1 8 0H00000000001.123456789012e-3z"/>"#;
    assert!(SvgReader::read(&wrap(fine)).is_ok());
}
