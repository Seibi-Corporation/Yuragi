use egui::{Rect, Vec2, pos2, vec2};

use super::{Chip, ChipKind};
use crate::core::theme::YuragiCanvas;

/// Where each light, letter or key of a device is. Whoever paints it and
/// whoever answers to the pointer look here.
pub struct DevicePlaces;

impl DevicePlaces {
    /// How many there are across and down, and how big each one is.
    #[must_use]
    pub fn grid(chip: &Chip) -> ([usize; 2], Vec2) {
        let bits = usize::from(chip.bits);
        let (count, size): ([usize; 2], [f32; 2]) = match chip.kind {
            ChipKind::Digits => ([bits.div_ceil(4), 1], YuragiCanvas::DIGIT),
            ChipKind::Segments => ([1, 1], YuragiCanvas::DIGIT_LARGE),
            ChipKind::LedBar => ([bits, 1], YuragiCanvas::BAR_LIGHT),
            ChipKind::Matrix => ([bits, chip.ways()], YuragiCanvas::MATRIX_LIGHT),
            ChipKind::TextScreen => (Chip::LETTERS, YuragiCanvas::LETTER),
            ChipKind::Dip => ([bits, 1], YuragiCanvas::DIP_KEY),
            ChipKind::Keypad => ([4, usize::from(Chip::KEYS) / 4], YuragiCanvas::KEY),
            ChipKind::Keyboard => ([1, 1], YuragiCanvas::KEYBOARD),
            ChipKind::Buzzer => ([1, 1], YuragiCanvas::BUZZER),
            _ => ([1, 1], YuragiCanvas::RGB_LIGHT),
        };
        (count, size.into())
    }

    /// The room for the names of its lines, on each side.
    fn names(chip: &Chip) -> [f32; 2] {
        let room = YuragiCanvas::DEVICE_NAMES;
        match chip.kind {
            ChipKind::Rgb | ChipKind::Matrix | ChipKind::TextScreen | ChipKind::Buzzer => {
                [room, 0.0]
            }
            ChipKind::Keyboard => [room, room],
            _ => [0.0, 0.0],
        }
    }

    /// The legs are only on the sides with lines.
    fn legs(chip: &Chip) -> [f32; 2] {
        let leg = YuragiCanvas::CHIP_LEG;
        match chip.kind {
            ChipKind::Dip | ChipKind::Keypad => [0.0, leg],
            ChipKind::Keyboard => [leg, leg],
            _ => [leg, 0.0],
        }
    }

    #[must_use]
    pub fn size(chip: &Chip) -> [f32; 2] {
        let screen = Self::screen_size(chip) + Vec2::splat(YuragiCanvas::DEVICE_EDGE * 2.0);
        let more: f32 = Self::names(chip).into_iter().chain(Self::legs(chip)).sum();
        [screen.x + more, screen.y]
    }

    fn screen_size(chip: &Chip) -> Vec2 {
        let ([across, down], size) = Self::grid(chip);
        let count = |count: usize| f32::from(u16::try_from(count).unwrap_or(u16::MAX));
        vec2(count(across) * size.x, count(down) * size.y)
    }

    /// Where its lights are, in the body that is seen.
    #[must_use]
    pub fn screen(chip: &Chip, body: Rect) -> Rect {
        let [left, right] = Self::names(chip);
        let own = Self::screen_size(chip) + Vec2::splat(YuragiCanvas::DEVICE_EDGE * 2.0);
        let scale = vec2(body.width() / (own.x + left + right), body.height() / own.y);
        let scale = scale.min_elem();
        let room = Rect::from_min_max(
            pos2(body.left() + left * scale, body.top()),
            pos2(body.right() - right * scale, body.bottom()),
        );
        Rect::from_center_size(room.center(), Self::screen_size(chip) * scale)
    }

    /// One of them, by rows.
    #[must_use]
    pub fn place(chip: &Chip, screen: Rect, index: usize) -> Rect {
        let ([across, down], _) = Self::grid(chip);
        let count = |count: usize| f32::from(u16::try_from(count).unwrap_or(u16::MAX));
        let size = vec2(screen.width() / count(across), screen.height() / count(down));
        let at = vec2(count(index % across) * size.x, count(index / across) * size.y);
        Rect::from_min_size(screen.min + at, size)
    }
}
