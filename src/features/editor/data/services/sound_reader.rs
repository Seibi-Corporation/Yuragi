use std::fs;
use std::io::Cursor;
use std::panic::catch_unwind;
use std::path::Path;

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::default::{get_codecs, get_probe};

use super::super::models::{Sound, Wave};
use crate::core::errors::Failure;
use crate::core::theme::YuragiMotion;

/// Turns the bytes of a sound into something the app can keep and play.
pub struct SoundReader;

impl SoundReader {
    /// It can take a while with a long one: not for the thread that draws.
    pub fn file(path: &Path) -> Result<Sound, Failure> {
        let size = fs::metadata(path).map_err(|_| Failure::NotSound)?.len();
        if size > YuragiMotion::SOUND_BYTES {
            return Err(Failure::SoundTooLong);
        }
        Self::read(fs::read(path).map_err(|_| Failure::NotSound)?)
    }

    pub fn read(bytes: Vec<u8>) -> Result<Sound, Failure> {
        // Some files that are wrong break the decoder itself. The app stays.
        let wave = catch_unwind(|| decode(&bytes)).map_err(|_| Failure::NotSound)??;
        Ok(Sound::new(bytes, wave))
    }

    /// What a microphone heard, as the file it would be.
    #[must_use]
    pub fn from_voice(samples: &[f32], rate: u32) -> Sound {
        let samples = samples.iter().map(|one| (one.clamp(-1.0, 1.0) * Wave::LOUDEST) as i16);
        let wave = Wave { rate, sides: 1, samples: samples.collect() };
        Sound::new(wav(&wave), wave)
    }
}

fn decode(bytes: &[u8]) -> Result<Wave, Failure> {
    let stream = Cursor::new(bytes.to_vec());
    let stream = MediaSourceStream::new(Box::new(stream), Default::default());
    let format = FormatOptions::default();
    let found = get_probe().probe(&Hint::new(), stream, format, MetadataOptions::default());
    let mut format = found.map_err(|_| Failure::NotSound)?;
    let track = format.default_track(TrackType::Audio).ok_or(Failure::NotSound)?;
    let id = track.id;
    let codec = track.codec_params.as_ref().and_then(|codec| codec.audio());
    let decoder = get_codecs()
        .make_audio_decoder(codec.ok_or(Failure::NotSound)?, &AudioDecoderOptions::default());
    let mut decoder = decoder.map_err(|_| Failure::NotSound)?;
    let mut wave = Wave { rate: 0, sides: 1, samples: Vec::new() };
    let mut packet_samples: Vec<i16> = Vec::new();
    // A file that ends too soon gives what it had.
    while let Ok(Some(packet)) = format.next_packet() {
        if packet.track_id != id {
            continue;
        }
        let audio = match decoder.decode(&packet) {
            Ok(audio) => audio,
            Err(Error::DecodeError(_)) => continue,
            Err(_) => break,
        };
        let sides = audio.spec().channels().count().max(1);
        if wave.rate == 0 {
            (wave.rate, wave.sides) = (audio.spec().rate(), sides.min(2));
        }
        packet_samples.resize(audio.samples_interleaved(), 0);
        audio.copy_to_slice_interleaved(&mut packet_samples);
        // Of a sound of many sides, the first two.
        let frames = packet_samples.chunks_exact(sides);
        let kept = wave.sides.min(sides);
        wave.samples.extend(frames.flat_map(|frame| &frame[..kept]));
        if wave.seconds() > YuragiMotion::SOUND_LONGEST {
            return Err(Failure::SoundTooLong);
        }
    }
    if wave.rate == 0 || wave.frames() == 0 { Err(Failure::NotSound) } else { Ok(wave) }
}

/// The simplest file of sound there is: a head and the samples.
#[expect(clippy::byte_char_slices, reason = "text here is only for people")]
fn wav(wave: &Wave) -> Vec<u8> {
    const HEAD: u32 = 36;
    const FORMAT: u32 = 16;
    const BYTES: u16 = 2;
    // The samples as they are, not pressed.
    const PLAIN: u16 = 1;
    let number = |number: usize| u32::try_from(number).unwrap_or(u32::MAX);
    let sides = u16::try_from(wave.sides).unwrap_or(1);
    let size = number(wave.samples.len() * usize::from(BYTES));
    let mut file = Vec::with_capacity(wave.samples.len() * usize::from(BYTES));
    file.extend([b'R', b'I', b'F', b'F']);
    file.extend((size + HEAD).to_le_bytes());
    file.extend([b'W', b'A', b'V', b'E', b'f', b'm', b't', b' ']);
    file.extend(FORMAT.to_le_bytes());
    file.extend(PLAIN.to_le_bytes());
    file.extend(sides.to_le_bytes());
    file.extend(wave.rate.to_le_bytes());
    file.extend((wave.rate * u32::from(sides * BYTES)).to_le_bytes());
    file.extend((sides * BYTES).to_le_bytes());
    file.extend((BYTES * 8).to_le_bytes());
    file.extend([b'd', b'a', b't', b'a']);
    file.extend(size.to_le_bytes());
    file.extend(wave.samples.iter().flat_map(|sample| sample.to_le_bytes()));
    file
}
