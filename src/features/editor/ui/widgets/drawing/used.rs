use egui::{Rect, Vec2};

use super::super::super::super::data::models::ObjectId;
use super::super::super::super::data::services::Player;

/// A button of a story.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StoryKey {
    Back,
    Play,
    Next,
}

/// What the person did in this frame.
pub enum Used {
    Pressed(ObjectId),
    Slid(ObjectId, f32),
    Held(ObjectId, bool),
    /// The keys of a device that are down now, one in each bit.
    Keys(ObjectId, u64),
    Typed(ObjectId, Vec<u8>),
    Told(ObjectId, StoryKey),
    /// It was taken this far, and if the person let go of it.
    Dragged(ObjectId, Vec2, bool),
    /// The keyboard went to a part, that can be out of view.
    Reached(Rect),
}

impl Used {
    /// Does it in the diagram that is used.
    pub fn go(self, player: &mut Player) {
        match self {
            Used::Pressed(id) => player.press(id),
            Used::Slid(id, level) => player.slide(id, level),
            Used::Held(id, is_down) => player.hold(id, is_down),
            Used::Keys(id, keys) => player.set_keys(id, keys),
            Used::Dragged(id, by, is_over) => {
                if by != Vec2::ZERO {
                    player.drag(id, by);
                }
                if is_over {
                    player.drop_it(id);
                }
            }
            Used::Told(id, StoryKey::Play) => {
                player.start_or_rest(id);
            }
            Used::Told(id, key) => player.step_story(id, key == StoryKey::Back),
            Used::Typed(id, letters) => player.type_in(id, &letters),
            Used::Reached(_) => {}
        }
    }
}
