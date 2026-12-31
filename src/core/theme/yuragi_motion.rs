//! How long each movement of the interface takes.

use egui::{Context, Id};

/// Durations in seconds.
pub struct YuragiMotion;

impl YuragiMotion {
    /// Hover and pressed.
    pub const FAST: f32 = 0.10;
    /// Checkbox, switch, tooltip.
    pub const SHORT: f32 = 0.16;
    /// Menus, panels, notices.
    pub const MEDIUM: f32 = 0.24;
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
    pub const TIMES_SPAN: f64 = 8.0;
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
