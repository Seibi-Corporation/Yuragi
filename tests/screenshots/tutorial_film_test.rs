//! A person learns the app, picture by picture, with the moments where a voice
//! says each line: `cargo test --release film_of_the_tutorial -- --ignored`.
//! The length of each line is read from `build/voice/times.txt`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use egui::{Event, Pos2, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::{AppLanguage, YuragiTexts};
use yuragi::core::widgets::YuragiSpot;
use yuragi::features::editor::{Recipe, ShapeKind};
use yuragi::features::settings::{Appearance, Motion};

use crate::helpers::Scene;
use crate::helpers::film::Film;

struct Tutorial {
    film: Film,
    /// How long each line of the voice is.
    lines: BTreeMap<String, f32>,
    /// When each one starts, in seconds.
    said: String,
    /// The picture where the voice rests again.
    busy_until: u32,
}

impl Tutorial {
    fn say(&mut self, line: &str) {
        self.rest();
        let start = self.film.length();
        writeln!(self.said, "{line} {:.3}", start as f32 / 30.0).unwrap();
        self.busy_until = start + (self.lines[line] * 30.0) as u32 + 8;
    }

    /// Waits for the voice.
    fn rest(&mut self) {
        self.film.wait(self.busy_until.saturating_sub(self.film.length()));
    }

    fn click(&mut self, place: Pos2) {
        let far = self.film.pointer().distance(place);
        self.film.go(place, (far / 28.0).clamp(8.0, 26.0) as u32);
        self.film.click();
    }

    fn press(&mut self, name: &str) {
        if let Some(node) = self.film.harness.query_all_by_label_contains(name).next() {
            node.scroll_to_me();
        }
        self.film.wait(12);
        let place = self.film.harness.query_all_by_label_contains(name).next();
        let place = place.unwrap_or_else(|| {
            let step = self.film.harness.state().editor().learning().map(|one| one.step());
            panic!("there is no {name} in {step:?}")
        });
        let place = place.rect().center();
        self.click(place);
        self.film.wait(10);
    }

    /// Presses what the guide points at.
    fn follow(&mut self) {
        self.film.wait(14);
        let place = YuragiSpot::found(&self.film.harness.ctx).unwrap().center();
        self.click(place);
        self.film.wait(12);
    }

    fn shape(&self, kind: ShapeKind) -> Pos2 {
        let editor = self.film.harness.state().editor();
        let scene = editor.player().map_or_else(|| editor.scene(), |player| player.diagram());
        let shape = scene.shapes().iter().find(|shape| shape.kind == kind).unwrap();
        editor.camera.to_screen(shape.frame.center())
    }

    /// Another lesson, from the end of this one.
    fn next_lesson(&mut self, texts: &YuragiTexts, name: &str) {
        self.rest();
        self.film.wait(16);
        self.press(texts.learn_more);
        self.press(name);
        let harness = &self.film.harness;
        if harness.query_by_label(texts.editor_discard).is_some() {
            self.press(texts.editor_discard);
        }
        self.film.wait(8);
    }
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_the_tutorial() {
    let texts = AppLanguage::Spanish.texts();
    let times = std::fs::read_to_string("build/voice/times.txt").unwrap();
    let lines = times.lines().filter_map(|line| line.split_once(' '));
    let lines = lines.map(|(name, time)| (name.to_owned(), time.parse().unwrap())).collect();
    let film = Film::with("tutorial", |size| {
        let (language, appearance) = (AppLanguage::Spanish, Appearance::Light);
        let motion = Motion::Full;
        Scene { size, scale: 1.5, appearance, language, motion, ..Scene::default() }.open()
    });
    let mut show = Tutorial { film, lines, said: String::new(), busy_until: 0 };

    show.film.wait(20);
    show.say("intro");
    show.film.wait(50);
    show.rest();
    show.say("learn");
    show.press(texts.learn_title);
    show.film.go(pos2(300.0, 330.0), 20);
    show.rest();
    show.press(texts.learn_first);

    // Two figures, and what joins them.
    show.say("add");
    show.follow();
    show.say("write");
    let place = show.shape(ShapeKind::Rounded);
    show.click(place);
    show.film.click();
    show.film.wait(8);
    for letter in "Idea".chars() {
        show.film.harness.event(Event::Text(letter.to_string()));
        show.film.wait(4);
    }
    let outside = show.film.harness.state().editor().camera.view().center_top();
    show.click(outside + vec2(0.0, 40.0));
    show.film.wait(6);
    show.say("another");
    show.follow();
    show.say("both");
    let editor = show.film.harness.state().editor();
    let around = editor.camera.rect_to_screen(editor.diagram().bounds().unwrap()).expand(34.0);
    show.film.go(around.left_top(), 18);
    show.film.button(true);
    show.film.go(around.right_bottom(), 34);
    show.film.button(false);
    show.say("connect");
    show.follow();
    show.say("paint");
    show.follow();
    show.film.wait(20);

    // A diagram that is written.
    show.next_lesson(texts, texts.learn_text);
    show.say("text1");
    show.follow();
    show.say("text2");
    show.follow();
    show.film.wait(30);
    show.say("text3");
    show.follow();
    show.film.wait(30);

    // Something that moves.
    show.next_lesson(texts, texts.learn_moves);
    show.say("move1");
    show.follow();
    show.follow();
    show.say("move2");
    show.follow();
    show.say("move3");
    show.follow();
    show.film.go(show.film.pointer() + vec2(20.0, 60.0), 12);
    show.film.wait(50);
    show.press(Recipe::Pop.name(texts));
    show.say("move4");
    show.follow();
    show.film.wait(70);

    // A diagram that works.
    show.next_lesson(texts, texts.learn_rules);
    show.say("rule1");
    show.follow();
    show.follow();
    show.film.harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    show.film.wait(10);
    show.say("rule2");
    show.follow();
    show.follow();
    show.say("rule3");
    let place = show.shape(ShapeKind::Switch);
    show.click(place);
    show.film.wait(26);
    show.film.click();
    show.film.wait(16);
    show.film.click();
    show.film.wait(26);
    show.follow();

    // The help of a tool, and the video.
    show.say("tools");
    let button = show.film.harness.get_by_label(texts.editor_duplicate).rect().center();
    show.film.go(button, 24);
    show.film.wait(120);
    show.say("video");
    show.film.go(pos2(640.0, 420.0), 14);
    show.film.harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
    show.film.wait(40);
    show.rest();
    show.press(texts.common_cancel);
    show.say("end");
    show.film.go(pos2(640.0, 600.0), 20);
    show.rest();
    show.film.wait(24);
    show.film.save_sound();
    std::fs::write("build/films/tutorial/said.txt", &show.said).unwrap();
}
