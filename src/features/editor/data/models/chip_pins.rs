//! Where the lines of each part arrive and leave, and how big it is.

use egui::{Vec2, vec2};

use super::{Chip, ChipKind, DevicePlaces, Pin, PinPlan, Side};
use crate::core::theme::YuragiCanvas;

impl Chip {
    /// How big it is. More lines need more height.
    #[must_use]
    pub fn size(&self) -> Vec2 {
        let plan = self.plan();
        let count = |side: Side| plan.iter().filter(|pin| pin.side == side).count();
        let most = count(Side::Left).max(count(Side::Right));
        let most = f32::from(u8::try_from(most).unwrap_or(u8::MAX));
        let (size, gap, header): ([f32; 2], f32, f32) = match self.kind {
            ChipKind::Power | ChipKind::Ground | ChipKind::PullUp | ChipKind::PullDown => {
                (YuragiCanvas::CHIP_SMALL, 0.0, 0.0)
            }
            ChipKind::Push | ChipKind::Clock | ChipKind::Wave | ChipKind::Constant => {
                (YuragiCanvas::CHIP_SOURCE, 0.0, 0.0)
            }
            ChipKind::Alu => (YuragiCanvas::CHIP_ALU, 0.0, 0.0),
            ChipKind::Tunnel => (YuragiCanvas::CHIP_TUNNEL, 0.0, 0.0),
            ChipKind::Transceiver => (YuragiCanvas::CHIP_TRANSCEIVER, 0.0, 0.0),
            ChipKind::Cpu => {
                (YuragiCanvas::CHIP_CPU, YuragiCanvas::CHIP_CARD_GAP, YuragiCanvas::CHIP_HEADER)
            }
            kind if kind.is_device() => {
                (DevicePlaces::size(self), YuragiCanvas::CHIP_CARD_GAP, 0.0)
            }
            ChipKind::Nmos | ChipKind::Pmos => (YuragiCanvas::CHIP_TRANSISTOR, 0.0, 0.0),
            ChipKind::Transmission | ChipKind::Relay | ChipKind::Block => {
                let is_card = self.kind == ChipKind::Relay;
                let header = if is_card { YuragiCanvas::CHIP_HEADER } else { 0.0 };
                let size = if is_card { YuragiCanvas::CHIP_CARD } else { YuragiCanvas::CHIP };
                (size, YuragiCanvas::CHIP_PIN_GAP, header)
            }
            kind if kind.is_electric() => (YuragiCanvas::CHIP_PASSIVE, 0.0, 0.0),
            kind if kind.has_parts() => {
                (YuragiCanvas::CHIP_SPLIT, YuragiCanvas::CHIP_CARD_GAP, 0.0)
            }
            kind if kind.is_chooser() => {
                (YuragiCanvas::CHIP_CHOOSER, YuragiCanvas::CHIP_PIN_GAP, 0.0)
            }
            kind if kind.is_flip() => (YuragiCanvas::CHIP, YuragiCanvas::CHIP_CARD_GAP, 0.0),
            kind if kind.is_card() => {
                (YuragiCanvas::CHIP_CARD, YuragiCanvas::CHIP_CARD_GAP, YuragiCanvas::CHIP_HEADER)
            }
            _ => (YuragiCanvas::CHIP, YuragiCanvas::CHIP_PIN_GAP, 0.0),
        };
        vec2(size[0], size[1].max(header + most * gap))
    }

    /// Where its lines arrive and leave.
    #[must_use]
    pub fn pins(&self) -> Vec<Pin> {
        let plan = self.plan();
        let header =
            if self.kind.is_card() { YuragiCanvas::CHIP_HEADER / self.size().y } else { 0.0 };
        let count = |side: Side| plan.iter().filter(|pin| pin.side == side).count();
        // In a card the two sides go in the same rows.
        let rows = count(Side::Left).max(count(Side::Right));
        let mut seen = [0_u8; 4];
        let of = |part: u8, all: u8| f32::from(part) / f32::from(all);
        let mut place = |pin: &PinPlan| {
            let index = seen[pin.side as usize];
            seen[pin.side as usize] += 1;
            let own = f32::from(u8::try_from(count(pin.side)).unwrap_or(u8::MAX));
            let along = match pin.side {
                // Away from the notch, and from the sides that go down.
                Side::Left if self.kind == ChipKind::Alu => of(index * 3 + 1, 5),
                Side::Right if self.kind == ChipKind::Alu => of(index * 3 + 7, 20),
                Side::Top | Side::Bottom
                    if matches!(self.kind, ChipKind::Nmos | ChipKind::Pmos) =>
                {
                    of(3, 4)
                }
                _ if self.kind.is_card() && pin.side.is_horizontal() => {
                    let rows = f32::from(u8::try_from(rows).unwrap_or(u8::MAX));
                    header + (1.0 - header) * (f32::from(index) + 0.5) / rows
                }
                _ => (f32::from(index) + 0.5) / own,
            };
            Pin { id: pin.id, name: pin.name.clone(), flow: pin.flow, side: pin.side, along }
        };
        plan.iter().map(&mut place).collect()
    }
}
