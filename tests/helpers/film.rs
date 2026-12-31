//! The app as a person uses it, picture by picture.

use std::fs;
use std::path::PathBuf;

use egui::{Color32, Event as Input, Key, Modifiers, PointerButton, Pos2, pos2, vec2};
use yuragi::core::l10n::AppLanguage;
use yuragi::core::motion::YuragiCurve;
use yuragi::features::editor::SoundReader;
use yuragi::features::settings::{Appearance, Motion};

use super::fake_sound::FakeSound;
use super::{AppHarness, Scene};

/// A person at work, with a camera on them.
pub struct Film {
    pub harness: AppHarness,
    folder: PathBuf,
    pictures: u32,
    pointer: Pos2,
    /// The last place that the app knows.
    told: Option<Pos2>,
    modifiers: Modifiers,
    /// The speakers, and what came out of them until now.
    pub sound: FakeSound,
    heard: Vec<f32>,
}

impl Film {
    const RATE: u32 = 24_000;

    pub fn new(name: &str, appearance: Appearance) -> Self {
        Self::with(name, |size| {
            let (language, motion) = (AppLanguage::Spanish, Motion::Full);
            Scene { size, appearance, language, motion, ..Scene::default() }.open_editor()
        })
    }

    /// The same for the app as it is opened by somebody else.
    pub fn with(name: &str, open: impl FnOnce(egui::Vec2) -> AppHarness) -> Self {
        let folder = PathBuf::from("build/films").join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let mut harness = open(vec2(1280.0, 720.0));
        let sound = FakeSound::default();
        harness.state_mut().editor_mut().room = sound.room();
        Self {
            harness,
            folder,
            pictures: 0,
            pointer: pos2(640.0, 560.0),
            told: None,
            modifiers: Modifiers::NONE,
            sound,
            heard: Vec::new(),
        }
    }

    /// Leaves what was heard beside the pictures.
    pub fn save_sound(&self) {
        let sound = SoundReader::from_voice(&self.heard, Self::RATE);
        fs::write(self.folder.join("sound.wav"), sound.bytes()).unwrap();
    }

    pub fn step(&mut self) {
        // At rest it says nothing, or no help would ever come.
        if self.told != Some(self.pointer) {
            self.harness.hover_at(self.pointer);
            self.told = Some(self.pointer);
        }
        self.harness.step();
        let one = Self::RATE as usize / 30;
        self.heard.extend(self.sound.hear_at(one, Self::RATE));
        self.pictures += 1;
        // To try a film without waiting for its pictures.
        if std::env::var_os("YURAGI_DRY").is_some() {
            return;
        }
        let mut picture = self.harness.render().unwrap();
        // The harness has no arrow of its own: a dot takes its place.
        let scale = self.harness.ctx.pixels_per_point();
        let wide = (9.0 * scale) as i32;
        let at = self.pointer * scale;
        for y in -wide..=wide {
            for x in -wide..=wide {
                let far = (x * x + y * y) as f32 / (scale * scale);
                if far <= 81.0 {
                    let color = if far <= 49.0 { Color32::WHITE } else { Color32::BLACK };
                    let place = |place: f32, add: i32| (place as i32 + add).max(0) as u32;
                    let (x, y) = (place(at.x, x), place(at.y, y));
                    if x < picture.width() && y < picture.height() {
                        picture.put_pixel(x, y, image::Rgba(color.to_array()));
                    }
                }
            }
        }
        picture.save(self.folder.join(format!("{:04}.png", self.pictures - 1))).unwrap();
    }

    /// How many pictures it has until now.
    pub const fn length(&self) -> u32 {
        self.pictures
    }

    pub const fn pointer(&self) -> Pos2 {
        self.pointer
    }

    pub fn wait(&mut self, pictures: u32) {
        (0..pictures).for_each(|_| self.step());
    }

    pub fn go(&mut self, to: Pos2, pictures: u32) {
        let from = self.pointer;
        for number in 1..=pictures {
            let done = number as f32 / pictures as f32;
            self.pointer = from.lerp(to, YuragiCurve::EASE_IN_OUT.at(done));
            self.step();
        }
    }

    pub fn button(&mut self, pressed: bool) {
        let (pos, modifiers) = (self.pointer, self.modifiers);
        let button = PointerButton::Primary;
        self.harness.event(Input::PointerButton { pos, button, pressed, modifiers });
        self.step();
    }

    pub fn key(&mut self, key: Key, pressed: bool) {
        self.modifiers = if pressed { Modifiers::COMMAND } else { Modifiers::NONE };
        let modifiers = self.modifiers;
        self.harness.event(Input::ModifiersChanged(modifiers));
        self.harness.event(Input::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
        self.step();
    }

    pub fn click(&mut self) {
        self.button(true);
        self.button(false);
    }
}
