use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use serde::{Deserialize, Serialize};

use super::super::models::{Film, Sound, SoundClip};
use super::SoundReader;

/// The sounds of a timeline as they are written in a file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SoundsFile {
    clips: Vec<ClipEntry>,
    /// Each sound once, in base 64.
    sounds: Vec<String>,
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
}

impl SoundsFile {
    #[must_use]
    pub fn from_film(film: &Film) -> Option<Self> {
        let mut sounds: Vec<&Sound> = Vec::new();
        let clips = film.sounds.iter().map(|clip| {
            let place = sounds.iter().position(|one| **one == clip.sound);
            let sound = place.unwrap_or_else(|| {
                sounds.push(&clip.sound);
                sounds.len() - 1
            });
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
            }
        });
        let clips: Vec<_> = clips.collect();
        let sounds = sounds.iter().map(|one| BASE64_STANDARD.encode(one.bytes())).collect();
        (!clips.is_empty()).then_some(Self { clips, sounds })
    }

    /// Nothing when one of them is damaged. Each is read apart, because a long
    /// song takes its time.
    #[must_use]
    pub fn into_clips(self) -> Option<Vec<SoundClip>> {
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
            Some(SoundClip {
                id: clip.id,
                name: clip.name,
                sound: sounds.get(clip.sound)?.clone(),
                start: clip.start,
                from: clip.from,
                seconds: clip.seconds,
                volume: clip.volume,
                comes: clip.comes,
                goes: clip.goes,
                is_muted: clip.muted,
            })
        });
        clips.collect()
    }
}
