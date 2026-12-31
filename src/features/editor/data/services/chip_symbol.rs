use std::collections::BTreeMap;
use std::sync::LazyLock;

use super::super::models::{Chip, ChipKind, Contour, Drawing, WaveForm};
use super::chip_figures::{
    ALU_SLOPE, BEHIND, CHOOSER_SLOPE, TRIANGLE_SLOPE, alu, and, back, bar, both_ways, chooser,
    circle, flag, ground, hollow, hysteresis, or, power, rectangle, resistor, sign, square_wave,
    triangle, wave,
};
use super::electric_figures::electric;

/// How a part is drawn. Everything goes from 0 to 1 in its body, which is what
/// is left of its frame without the legs and the bubble.
#[derive(Debug, Clone)]
pub struct ChipSymbol {
    pub body: Drawing,
    /// Lines over it, or beside it.
    pub lines: Drawing,
    /// The sign inside a rectangle.
    pub sign: &'static str,
}

/// The kind, if it is a rectangle, and its wave or its side.
type Key = (ChipKind, bool, u8);

static SYMBOLS: LazyLock<BTreeMap<Key, ChipSymbol>> = LazyLock::new(|| {
    let mut all = BTreeMap::new();
    for kind in ChipKind::all().chain([ChipKind::Own]) {
        for is_box in [false, true] {
            for wave in WaveForm::ALL {
                let is_reversed = is_box;
                let chip = Chip { is_box, wave, is_reversed, ..Chip::new(kind) };
                all.entry(key(&chip)).or_insert_with(|| make(&chip));
            }
        }
    }
    all
});

fn key(chip: &Chip) -> Key {
    let wave = match chip.kind {
        ChipKind::Wave => chip.wave as u8,
        ChipKind::Tunnel => u8::from(chip.is_reversed),
        _ => 0,
    };
    (chip.kind, chip.is_box && chip.kind.has_shape(), wave)
}

impl ChipSymbol {
    /// Made once for each kind.
    #[must_use]
    pub fn of(chip: &Chip) -> Option<&'static Self> {
        SYMBOLS.get(&key(chip))
    }

    /// How far the back of a gate goes in at a height, both from 0 to 1.
    #[must_use]
    pub fn hollow(kind: Option<ChipKind>, along: f32) -> f32 {
        let is_hollow = matches!(
            kind,
            Some(ChipKind::Or | ChipKind::Nor | ChipKind::Xor | ChipKind::Xnor | ChipKind::Parity)
        );
        if is_hollow { hollow(along) } else { 0.0 }
    }

    /// How far the lower side is from the bottom, at a place along it.
    #[must_use]
    pub fn slope(kind: ChipKind, along: f32) -> f32 {
        match kind {
            ChipKind::TriState | ChipKind::Transmission => TRIANGLE_SLOPE * along,
            ChipKind::Mux | ChipKind::Encoder => CHOOSER_SLOPE * along,
            ChipKind::Demux | ChipKind::Decoder => CHOOSER_SLOPE * (1.0 - along),
            ChipKind::Alu => ALU_SLOPE * along,
            _ => 0.0,
        }
    }
}

fn make(chip: &Chip) -> ChipSymbol {
    let symbol = |body: Vec<Contour>, lines: Vec<Contour>, sign| ChipSymbol {
        body: Drawing::new(body, None),
        lines: Drawing::new(lines, None),
        sign,
    };
    if chip.is_box && chip.kind.has_shape() {
        return symbol(vec![rectangle()], vec![], sign(chip.kind));
    }
    match chip.kind {
        ChipKind::And | ChipKind::Nand => symbol(vec![and()], vec![], ""),
        ChipKind::Or | ChipKind::Nor => symbol(vec![or(0.0)], vec![], ""),
        ChipKind::Xor | ChipKind::Xnor => symbol(vec![or(BEHIND)], vec![back(0.0)], ""),
        ChipKind::Parity => symbol(vec![or(BEHIND)], vec![back(0.0)], sign(chip.kind)),
        ChipKind::Buffer | ChipKind::Not | ChipKind::TriState => {
            symbol(vec![triangle()], vec![], "")
        }
        ChipKind::Schmitt => symbol(vec![triangle()], hysteresis(), ""),
        ChipKind::Clock => symbol(vec![rectangle()], vec![square_wave()], ""),
        ChipKind::Wave => symbol(vec![rectangle()], vec![wave(chip.wave)], ""),
        ChipKind::Push => symbol(vec![rectangle()], vec![circle()], ""),
        ChipKind::Power => symbol(vec![], power(), ""),
        ChipKind::Ground => symbol(vec![], ground(), ""),
        ChipKind::PullUp => symbol(vec![], resistor(true), ""),
        ChipKind::PullDown => symbol(vec![], resistor(false), ""),
        ChipKind::Tunnel => symbol(vec![flag(chip.is_reversed)], vec![], ""),
        ChipKind::Relay => symbol(vec![rectangle()], vec![], sign(chip.kind)),
        kind if kind.is_electric() => {
            let (body, lines) = electric(kind);
            symbol(body, lines, "")
        }
        kind if kind.is_device() => symbol(vec![rectangle()], vec![], ""),
        ChipKind::Splitter => symbol(vec![bar(true)], vec![], ""),
        ChipKind::Joiner => symbol(vec![bar(false)], vec![], ""),
        ChipKind::Transceiver => symbol(vec![rectangle()], both_ways(), ""),
        ChipKind::Mux | ChipKind::Encoder => symbol(vec![chooser(true)], vec![], sign(chip.kind)),
        ChipKind::Demux | ChipKind::Decoder => {
            symbol(vec![chooser(false)], vec![], sign(chip.kind))
        }
        ChipKind::Alu => symbol(vec![alu()], vec![], sign(chip.kind)),
        kind if kind.is_card() => symbol(vec![rectangle()], vec![], sign(kind)),
        _ => symbol(vec![rectangle()], vec![], ""),
    }
}
