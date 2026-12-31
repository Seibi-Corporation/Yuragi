use egui::{Vec2, vec2};

/// How far it lets itself be pulled out of shape, as a part of its size.
const MOST: f32 = 0.35;
/// How much each size it travels in a second pulls.
const PULL: f32 = 0.045;
/// How fast it wants to come back, and how soon it stops trembling.
const STIFFNESS: f32 = 420.0;
const DAMPING: f32 = 13.0;
/// The time goes in little steps, or a slow frame would throw it away.
const STEP: f32 = 1.0 / 240.0;
const LONGEST: f32 = 0.05;
/// Less than this is not seen.
const REST: f32 = 0.002;

/// Something soft that is carried around. It gets longer in the direction it
/// speeds up, narrower across, and squashes and trembles when it stops.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SoftBody {
    /// The bend, with the angle of its direction twice: one way and the
    /// opposite are the same bend, and a negative one is a squash.
    bend: Vec2,
    speed: Vec2,
}

impl SoftBody {
    /// `travel` is how fast it is carried, in its own sizes in a second.
    pub fn go_on(&mut self, travel: Vec2, seconds: f32) {
        let much = (travel.length() * PULL).min(MOST);
        let angle = 2.0 * travel.angle();
        let wanted = much * Vec2::angled(angle);
        let mut left = seconds.clamp(0.0, LONGEST);
        while left > 0.0 {
            let step = left.min(STEP);
            self.speed += ((wanted - self.bend) * STIFFNESS - self.speed * DAMPING) * step;
            self.bend += self.speed * step;
            left -= STEP;
        }
        let much = self.bend.length();
        if much > MOST {
            self.bend *= MOST / much;
        }
    }

    #[must_use]
    pub fn is_still(&self) -> bool {
        self.bend.length() < REST && self.speed.length() < REST * DAMPING
    }

    /// Where a point goes, from the center. The size of the whole is kept.
    #[must_use]
    pub fn moved(&self, point: Vec2) -> Vec2 {
        let Vec2 { x: along, y: across } = self.bend;
        vec2(point.x * (1.0 + along) + point.y * across, point.x * across + point.y * (1.0 - along))
    }

    /// The same without leaning, for what has to stay straight.
    #[must_use]
    pub fn scale(&self) -> Vec2 {
        vec2(1.0 + self.bend.x, 1.0 - self.bend.x)
    }
}
