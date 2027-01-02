//! How long each movement of the interface takes.

use egui::{Context, Id};

/// Durations in seconds.
pub struct YuragiMotion;

impl YuragiMotion {
    /// What an arrow moves a slider, alone and with Shift.
    pub const SLIDER_STEPS: [f32; 2] = [0.01, 0.1];
    /// Hover and pressed.
    pub const FAST: f32 = 0.10;
    /// Checkbox, switch, tooltip.
    pub const SHORT: f32 = 0.16;
    /// Menus, panels, notices.
    pub const MEDIUM: f32 = 0.24;
    /// How long the keyboard waits on a control before its name shows.
    pub const TOOLTIP: f32 = 0.6;
    /// Full screen, change of page.
    pub const LONG: f32 = 0.40;

    /// What a person can ask an animation to take.
    pub const SHORTEST: f32 = 0.1;
    pub const LONGEST: f32 = 10.0;
    /// How much of its half a clock waits, so it has surely changed.
    pub const CLOCK_SURE: f64 = 1e-6;
    /// How long a new timeline is, how long it can be, and its pictures in a
    /// second.
    pub const FILM_SECONDS: f32 = 5.0;
    pub const FILM_LONGEST: f32 = 3600.0;
    pub const FILM_FRAMES: f32 = 30.0;
    /// What the values of the timeline are read as, and how far they go.
    pub const HUNDRED: f32 = 100.0;
    pub const FILM_FARTHEST: f32 = 10_000.0;
    pub const FILM_MOST_TURN: f32 = 3600.0;
    /// How many stretches of a sound are measured in a second, to draw it, and
    /// how long the softest edge of a cut is.
    pub const SOUND_PEAKS: f32 = 200.0;
    pub const SOUND_EDGE: f32 = 0.004;
    /// How long the movement of a card of a technology takes to come back, and
    /// how far it goes, in parts of its logo.
    pub const TECH_TURN: f64 = 2.4;
    pub const TECH_REACH: f32 = 0.09;
    /// The part of a step of a story that moves. The rest is to look at it.
    /// The seconds that a plan takes to be drawn.
    pub const PLAN_RUNS: f32 = 5.0;
    pub const STORY_MOVES: f32 = 0.7;
    /// The slowest and the fastest story, in steps in each second.
    pub const STORY_PACES: [f32; 2] = [0.1, 10.0];
    /// Before a story that repeats begins again.
    pub const STORY_RESTS: f64 = 2.5;
    /// The pieces of a story that was taken apart: how long they go from one
    /// state to the next one, and how long they stay.
    pub const UNFOLDED_MOVES: f32 = 0.7;
    pub const UNFOLDED_RESTS: f32 = 0.9;
    /// How many times the blocks with energy go on in a second.
    pub const CUBE_TICKS: f64 = 10.0;
    /// How long the head of a piston takes to go out.
    pub const PISTON: f32 = 0.12;
    /// How long what explodes is seen, and how loud the blocks work.
    pub const BLAST: f32 = 0.7;
    pub const CUBE_VOLUME: f32 = 35.0;
    /// How long the ring of a lesson takes to open.
    pub const GUIDE: f32 = 1.4;
    /// How long the small film of a tool is, and how many times it is seen.
    /// Less than five seconds in all (WCAG 2.2.2).
    pub const DEMO: f32 = 1.8;
    pub const DEMO_TIMES: f64 = 2.0;
    /// Between one look and the next at the photos that are not open yet.
    pub const DARKROOM: f32 = 0.03;
    /// How long a page takes to go out while another one comes in.
    pub const PAGE_TURN: f32 = 0.55;
    /// What a person has to get ready before it records.
    pub const RECORD_SOON: f64 = 3.0;
    /// How much of the level of a voice is left in the next picture.
    pub const RECORD_FALL: f32 = 0.85;
    /// What the app waits for a video when it closes.
    pub const RECORD_CLOSE: std::time::Duration = std::time::Duration::from_secs(10);
    /// How long a video is made before it says how much is left.
    pub const VIDEO_GUESS: f32 = 1.0;
    /// How long the bar of a presentation stays after the pointer rests.
    pub const SHOW_BAR: f64 = 2.5;
    /// The lowest and the highest tone that a person hears, how loud a buzzer
    /// is, and how fast it comes and goes, to make no click.
    pub const TONES: [f32; 2] = [20.0, 20_000.0];
    /// The number that keyboards give to that A, and the halves of a tone that
    /// go in the double.
    pub const NOTE_A: f32 = 69.0;
    pub const HALF_TONES: f32 = 12.0;
    pub const BUZZER_LOUD: f32 = 0.22;
    pub const BUZZER_EDGE: f32 = 0.008;
    /// How many waves leave it in a second, to be seen.
    pub const BUZZER_WAVES: f64 = 1.5;
    /// The longest sound that fits, in seconds, and the largest file.
    pub const SOUND_LONGEST: f32 = 900.0;
    pub const SOUND_BYTES: u64 = 64 * 1024 * 1024;
    /// Louder than this, a sound is pressed instead of broken.
    pub const SOUND_SOFT: f32 = 0.8;
    /// How far the picture can be from the sound before it jumps to it, and how
    /// much of a smaller distance goes away in each picture.
    pub const SOUND_APART: f32 = 0.25;
    pub const SOUND_PULL: f32 = 0.08;
    /// The shortest stretch of a timeline that fills the panel, and how much a
    /// turn of the wheel looks closer.
    pub const FILM_LEAST_VIEW: f32 = 0.5;
    pub const FILM_ZOOM: f32 = 0.01;
    /// How many pictures the arrows jump with Shift.
    pub const FILM_STRIDE: f32 = 10.0;
    /// How long a movement is when it is added.
    pub const FILM_CLIP: f32 = 0.6;
    /// How much is seen of what is not there at this moment.
    pub const FILM_GHOST: f32 = 0.18;
    /// The speeds of a test.
    pub const PACES: [f32; 5] = [0.1, 0.25, 0.5, 1.0, 4.0];
    /// How many seconds a diagram of times shows.
    pub const TIMES_SPANS: [f64; 7] = [0.5, 1.0, 2.0, 4.0, 8.0, 20.0, 60.0];
    /// The one of them that is seen first, and each how much a time is written.
    pub const TIMES_FIRST: usize = 4;
    pub const TIMES_TICKS: [f64; 8] = [0.05, 0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0];
    /// How many times a second a clock can go.
    pub const CLOCK_FASTEST: f32 = 1000.0;
    pub const CLOCK_SLOWEST: f32 = 0.05;
    /// How often a wave is looked at, each second.
    pub const WAVE_LOOKS: f64 = 30.0;
    /// Between one part and the next when several come in.
    pub const PARADE: f32 = 0.12;
    /// A new animation, and the pause of a preview before it starts again.
    pub const NORMAL: f32 = 0.8;
    pub const REST: f32 = 0.5;

    /// How many of its own sizes an animation can go, grow or turn.
    pub const FARTHEST: f32 = 10.0;
    /// How far a piece of a script can move an object.
    pub const FAR_AWAY: f32 = 10_000.0;
    /// More flashes than these in a second can hurt who looks at them.
    pub const FLASHES: f32 = 3.0;
    /// A change of opacity from here on is a flash.
    pub const FLASH: f32 = 0.1;
    /// Back to rest, when an animation ends in another pose.
    pub const BACK: f32 = 0.4;
    /// When the line of a figure that draws itself is done, and when its color
    /// begins.
    pub const DRAWN: [f32; 2] = [0.7, 0.55];
    /// How late a sign of a formula starts to be written after the one before,
    /// as a part of the time of one, and how many are written at once.
    pub const WRITTEN: [f32; 2] = [0.2, 4.0];
    /// In a page of the internet: its time goes in thousandths, and how many
    /// pictures of a movement it has in a second, and at most.
    pub const SECOND: f32 = 1000.0;
    pub const WEB_FRAMES: f32 = 30.0;
    pub const WEB_MOST: f32 = 240.0;
    /// How long the camera takes to go to a beat, and its words to come.
    pub const BEAT_TRAVEL: f32 = 1.2;
    pub const BEAT_WORDS: f32 = 0.25;
    /// How often a table is looked at, in seconds.
    pub const TABLE: f64 = 2.0;
    /// How much more the camera sees in the middle of a long way.
    pub const BEAT_BACK: f32 = 0.8;
    /// How long one at the end of a timeline is, and when there is no room.
    pub const BEAT_SECONDS: f32 = 3.0;
    pub const BEAT_LEAST: f32 = 0.5;
    /// How long the trail of the light of who presents is seen.
    pub const LIGHT_TRAIL: f64 = 0.45;
    /// How long a formula takes to turn into another one.
    pub const FORMULA_TURNS: f32 = 1.0;
    /// How long a new formula takes to be written: with no signs, for each one,
    /// and at most. It goes at the same pace, as a hand does.
    pub const WRITING: [f32; 3] = [0.9, 0.05, 3.0];
    /// When a mark by hand is done, and when it begins to go away.
    pub const MARKED: [f32; 2] = [0.4, 0.82];
    /// How late the second ring comes.
    pub const SECOND_RING: f32 = 0.25;
    /// How fast the movements of the gestures can go, how long a new one is, and
    /// how long a connector takes to draw itself.
    pub const GESTURE_PACES: [f32; 4] = [0.25, 0.5, 1.0, 2.0];
    pub const GESTURE_SECONDS: f32 = 0.8;
    pub const LINE_DRAWN: f32 = 0.45;
    /// The least time between two answers of something that is dragged.
    pub const DRAG_AGAIN: f64 = 0.2;
    /// How long the movement of a small picture takes.
    pub const PICTURED: f32 = 1.4;
    /// The smallest step of time in a line of points.
    pub const POINT_STEP: f32 = 0.01;

    /// When more objects than these change at once, they do not move one by one.
    pub const CROWD: usize = 300;

    /// A copy that comes out of its original.
    pub const SPLIT: f32 = 0.60;

    /// How soon the canvas gets where it was sent: most of the way is done in
    /// this time.
    pub const CAMERA: f32 = 0.07;

    /// How fast the drops of the start screen float: turns of a circle, in
    /// radians per second.
    pub const DRIFT: f32 = 0.35;

    /// Whether the person asked for less movement.
    #[must_use]
    pub fn is_reduced(ctx: &Context) -> bool {
        ctx.data(|data| data.get_temp(id())).unwrap_or_default()
    }

    pub fn set_reduced(ctx: &Context, reduced: bool) {
        ctx.data_mut(|data| data.insert_temp(id(), reduced));
    }
}

fn id() -> Id {
    Id::unique("yuragi_reduced_motion")
}
