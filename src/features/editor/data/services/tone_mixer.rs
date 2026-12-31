use super::super::models::{Chip, ChipKind, ObjectId, PinId, Reading, WaveForm};
use super::Player;
use super::sound_mixer::soft;
use crate::core::platform::SoundFormat;
use crate::core::theme::YuragiMotion;

/// A buzzer that sounds now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tone {
    pub id: ObjectId,
    pub hertz: f32,
    pub wave: WaveForm,
}

impl Tone {
    /// The ones of a circuit that is on.
    #[must_use]
    pub fn of(player: &Player) -> Vec<Self> {
        let shapes = player.diagram().shapes().iter();
        let buzzers = shapes.filter_map(|shape| {
            let chip = shape.chip.filter(|chip| chip.kind == ChipKind::Buzzer)?;
            let read = |pin| match player.reading(shape.id, Some(pin)) {
                Some((Reading::Value(value), _)) => Some(value),
                _ => None,
            };
            let is_on = read(PinId::FIRST) == Some(1);
            let [least, most] = Chip::TONES;
            let hertz = read(PinId::SECOND).map_or(chip.value as f32, |note| {
                Chip::TONE as f32
                    * ((note as f32 - YuragiMotion::NOTE_A) / YuragiMotion::HALF_TONES).exp2()
            });
            let hertz = hertz.clamp(least, most);
            is_on.then_some(Self { id: shape.id, hertz, wave: chip.wave })
        });
        buzzers.collect()
    }
}

/// A buzzer in the speakers: where its wave goes, and how loud it is now.
#[derive(Debug, Clone, Copy)]
struct Ringing {
    tone: Tone,
    along: f64,
    loud: f32,
    is_on: bool,
}

/// The buzzers of a circuit, heard together.
#[derive(Debug, Clone, Default)]
pub struct ToneMixer {
    ringing: Vec<Ringing>,
}

impl ToneMixer {
    /// The ones that sound from now on. The others go away softly.
    pub fn set(&mut self, tones: &[Tone]) {
        for one in &mut self.ringing {
            let tone = tones.iter().find(|tone| tone.id == one.tone.id);
            one.is_on = tone.is_some();
            one.tone = tone.copied().unwrap_or(one.tone);
        }
        for tone in tones {
            if !self.ringing.iter().any(|one| one.tone.id == tone.id) {
                self.ringing.push(Ringing { tone: *tone, along: 0.0, loud: 0.0, is_on: true });
            }
        }
    }

    /// Adds them to what is heard already.
    pub fn fill(&mut self, format: SoundFormat, out: &mut [f32]) {
        let rate = f64::from(format.rate.max(1));
        let step = 1.0 / (YuragiMotion::BUZZER_EDGE * format.rate.max(1) as f32);
        for frame in out.chunks_mut(format.sides.max(1)) {
            let mut sample = 0.0;
            for one in &mut self.ringing {
                let to = f32::from(u8::from(one.is_on));
                one.loud += (to - one.loud).clamp(-step, step);
                one.along = (one.along + f64::from(one.tone.hertz) / rate).fract();
                let height = (one.tone.wave.height(one.along) * 2.0 - 1.0) as f32;
                sample += height * one.loud * YuragiMotion::BUZZER_LOUD;
            }
            for heard in frame {
                *heard = (*heard + soft(sample)).clamp(-1.0, 1.0);
            }
        }
        self.ringing.retain(|one| one.is_on || one.loud > 0.0);
    }
}
