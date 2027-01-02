use std::collections::BTreeMap;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use serde::{Deserialize, Serialize};

use super::super::models::{Diagram, KeptNoise, NoiseId, Sound, SoundClip};
use super::{PulseFinder, SoundReader};

/// The sounds of a diagram as they are written in a file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SoundsFile {
    clips: Vec<ClipEntry>,
    /// Each sound once, in base 64.
    sounds: Vec<String>,
    /// The ones that the rules use.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    noises: Vec<NoiseEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct NoiseEntry {
    id: NoiseId,
    name: String,
    sound: usize,
}

/// What a file has to be heard.
pub struct Heard {
    pub clips: Vec<SoundClip>,
    pub noises: BTreeMap<NoiseId, KeptNoise>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct ClipEntry {
    id: u32,
    #[serde(default)]
    name: String,
    /// Its place in the list of sounds.
    sound: usize,
    start: f32,
    from: f32,
    seconds: f32,
    volume: f32,
    #[serde(default)]
    comes: f32,
    #[serde(default)]
    goes: f32,
    #[serde(default)]
    muted: bool,
    /// Its rhythm is in view: it is found again when it is opened.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    rhythm: bool,
}

impl SoundsFile {
    #[must_use]
    pub fn from_diagram(diagram: &Diagram) -> Option<Self> {
        let mut sounds: Vec<&Sound> = Vec::new();
        let mut place = |sound| {
            sounds.iter().position(|one| *one == sound).unwrap_or_else(|| {
                sounds.push(sound);
                sounds.len() - 1
            })
        };
        let noises = diagram.noises().iter().map(|(id, kept)| NoiseEntry {
            id: *id,
            name: kept.name.clone(),
            sound: place(&kept.sound),
        });
        let noises: Vec<_> = noises.collect();
        let clips = diagram.film().sounds.iter().map(|clip| {
            let sound = place(&clip.sound);
            ClipEntry {
                id: clip.id,
                name: clip.name.clone(),
                sound,
                start: clip.start,
                from: clip.from,
                seconds: clip.seconds,
                volume: clip.volume,
                comes: clip.comes,
                goes: clip.goes,
                muted: clip.is_muted,
                rhythm: clip.pulses.is_some(),
            }
        });
        let clips: Vec<_> = clips.collect();
        let sounds = sounds.iter().map(|one| BASE64_STANDARD.encode(one.bytes())).collect();
        (!(clips.is_empty() && noises.is_empty())).then_some(Self { clips, sounds, noises })
    }

    /// Nothing when one of them is damaged. Each is read apart, because a long
    /// song takes its time.
    #[must_use]
    pub fn read(self) -> Option<Heard> {
        let read = |text: String| {
            let bytes = BASE64_STANDARD.decode(text).ok()?;
            SoundReader::read(bytes).ok()
        };
        let sounds = std::thread::scope(|scope| {
            let all: Vec<_> =
                self.sounds.into_iter().map(|text| scope.spawn(move || read(text))).collect();
            let all = all.into_iter().map(|one| one.join().ok().flatten());
            all.collect::<Option<Vec<_>>>()
        })?;
        let clips = self.clips.into_iter().map(|clip| {
            let sound = sounds.get(clip.sound)?;
            Some(SoundClip {
                pulses: clip.rhythm.then(|| PulseFinder::find(sound.wave())),
                id: clip.id,
                name: clip.name,
                sound: sound.clone(),
                start: clip.start,
                from: clip.from,
                seconds: clip.seconds,
                volume: clip.volume,
                comes: clip.comes,
                goes: clip.goes,
                is_muted: clip.muted,
            })
        });
        let clips = clips.collect::<Option<Vec<_>>>()?;
        let noises = self.noises.into_iter().map(|one| {
            let sound = sounds.get(one.sound)?.clone();
            Some((one.id, KeptNoise { name: one.name, sound }))
        });
        Some(Heard { clips, noises: noises.collect::<Option<_>>()? })
    }
}
