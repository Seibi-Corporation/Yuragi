use egui::{Rect, Vec2, vec2};

/// Ways to put several things in line, by a side or by their middle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aligning {
    Left,
    Center,
    Right,
    Top,
    Middle,
    Bottom,
    /// The same gap between each one and the next.
    Across,
    Down,
}

impl Aligning {
    pub const SIDES: [Self; 6] =
        [Self::Left, Self::Center, Self::Right, Self::Top, Self::Middle, Self::Bottom];
    pub const GAPS: [Self; 2] = [Self::Across, Self::Down];

    /// How far each one has to go.
    #[must_use]
    pub fn moves(self, frames: &[Rect]) -> Vec<Vec2> {
        let Some(all) = frames.iter().copied().reduce(Rect::union) else { return Vec::new() };
        let each = |by: &dyn Fn(&Rect) -> Vec2| frames.iter().map(by).collect();
        match self {
            Self::Left => each(&|one| vec2(all.left() - one.left(), 0.0)),
            Self::Center => each(&|one| vec2(all.center().x - one.center().x, 0.0)),
            Self::Right => each(&|one| vec2(all.right() - one.right(), 0.0)),
            Self::Top => each(&|one| vec2(0.0, all.top() - one.top())),
            Self::Middle => each(&|one| vec2(0.0, all.center().y - one.center().y)),
            Self::Bottom => each(&|one| vec2(0.0, all.bottom() - one.bottom())),
            Self::Across => gaps(frames, all.width(), |one| [one.left(), one.width()], Vec2::RIGHT),
            Self::Down => gaps(frames, all.height(), |one| [one.top(), one.height()], Vec2::DOWN),
        }
    }
}

/// The first and the last stay, and the others go between them. When they do not
/// fit, they cover each other the same.
fn gaps(frames: &[Rect], room: f32, side: impl Fn(&Rect) -> [f32; 2], way: Vec2) -> Vec<Vec2> {
    let mut moves = vec![Vec2::ZERO; frames.len()];
    if frames.len() < 3 {
        return moves;
    }
    let mut order: Vec<_> = (0..frames.len()).collect();
    let middle = |index: &usize| {
        let [start, long] = side(&frames[*index]);
        start + long / 2.0
    };
    order.sort_by(|one, two| middle(one).total_cmp(&middle(two)));
    let filled: f32 = frames.iter().map(|one| side(one)[1]).sum();
    let count = u16::try_from(frames.len() - 1).unwrap_or(u16::MAX);
    let gap = (room - filled) / f32::from(count);
    let mut place = frames.iter().map(|one| side(one)[0]).fold(f32::INFINITY, f32::min);
    for index in order {
        let [start, long] = side(&frames[index]);
        moves[index] = way * (place - start);
        place += long + gap;
    }
    moves
}
