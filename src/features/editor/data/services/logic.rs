use super::super::models::{ChipKind, Signal};

/// What each gate answers. A bit that is not known makes the answer unknown
/// only when it could change it.
pub struct Logic;

impl Logic {
    /// `inputs` has only the ones that are joined to something.
    #[must_use]
    pub fn gate(kind: ChipKind, inputs: &[Signal], bits: u8) -> Signal {
        if inputs.is_empty() {
            return Signal::unknown(bits);
        }
        let all_on = inputs.iter().fold(u64::MAX, |all, one| all & one.on());
        let all_off = inputs.iter().fold(u64::MAX, |all, one| all & one.off());
        let any_on = inputs.iter().fold(0, |any, one| any | one.on());
        let any_off = inputs.iter().fold(0, |any, one| any | one.off());
        let (on, off) = match kind {
            ChipKind::And | ChipKind::Nand => (all_on, any_off),
            ChipKind::Or | ChipKind::Nor => (any_on, all_off),
            ChipKind::Xor | ChipKind::Xnor | ChipKind::Parity => {
                let known = inputs.iter().fold(u64::MAX, |all, one| all & (one.on() | one.off()));
                let odd = inputs.iter().fold(0, |odd, one| odd ^ one.on());
                (odd & known, !odd & known)
            }
            _ => (all_on, all_off),
        };
        let (on, off) = if kind.negates() { (off, on) } else { (on, off) };
        Signal::sure(on, off, bits)
    }

    /// The line is let go while the control is off.
    #[must_use]
    pub fn three_states(input: Signal, control: Signal, bits: u8) -> Signal {
        match control.value(1) {
            Some(0) => Signal::LOOSE,
            Some(_) => Signal::sure(input.on(), input.off(), bits),
            None => Signal::unknown(bits),
        }
    }

    /// On over two thirds, off under one, and as it was in between.
    #[must_use]
    pub fn schmitt(input: Signal, was: Signal, bits: u8) -> Signal {
        let Some(value) = input.value(bits) else { return was };
        let third = Signal::mask(bits) / 3;
        if value > Signal::mask(bits) - third {
            Signal::bit(true)
        } else if value < third.max(1) {
            Signal::bit(false)
        } else {
            was
        }
    }
}
