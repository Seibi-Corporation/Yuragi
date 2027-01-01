use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use egui::Color32;
use rusty_aac::{AacEncoder, AacEncoderConfig, audio_specific_config_bytes};

use super::VideoQuality;
use super::h264_track::H264Track;
use super::mp4_boxes::{picture_entry, sound_entry};
use super::mp4_file::{Mp4File, Mp4Track};
use super::yuv_picture::YuvPicture;
use crate::core::errors::Failure;

/// How large a video is, and how fluid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoSize {
    pub width: u16,
    pub height: u16,
    /// Pictures in a second.
    pub rate: u32,
}

impl VideoSize {
    /// The one of almost every screen.
    pub const FULL: Self = Self { width: 1920, height: 1080, rate: 30 };

    #[must_use]
    pub fn pixels(self) -> [usize; 2] {
        [usize::from(self.width), usize::from(self.height)]
    }
}

/// Writes a video in a file, picture by picture, with its sound.
pub struct VideoWriter {
    size: VideoSize,
    file: Mp4File<BufWriter<File>>,
    pictures: H264Track,
    picture: YuvPicture,
    seen: Mp4Track,
    sound: AacEncoder,
    heard: Mp4Track,
    count: u32,
    sound_bits: u32,
}

impl VideoWriter {
    /// The samples of the sound in a second, for each side.
    pub const SOUND_RATE: u32 = 48_000;
    pub const SIDES: u16 = 2;
    /// The samples of each piece of the sound.
    const PIECE: u32 = 1024;

    pub fn new(path: &Path, size: VideoSize, quality: VideoQuality) -> Result<Self, Failure> {
        let file = File::create(path).map_err(|_| Failure::Storage)?;
        let sound_bits = quality.sound_bits();
        let config = AacEncoderConfig { bitrate_bps: sound_bits, ..AacEncoderConfig::default() };
        let mut sound = AacEncoder::new(config);
        sound.set_streaming(true);
        Ok(Self {
            size,
            file: Mp4File::new(BufWriter::new(file)).map_err(|_| Failure::Storage)?,
            pictures: H264Track::new(quality, size.rate)?,
            picture: YuvPicture::new(size.pixels()),
            seen: Mp4Track {
                is_picture: true,
                parts: size.rate,
                each: 1,
                size: [size.width, size.height],
                ..Mp4Track::default()
            },
            sound,
            heard: Mp4Track { parts: Self::SOUND_RATE, each: Self::PIECE, ..Mp4Track::default() },
            count: 0,
            sound_bits,
        })
    }

    /// How many samples of sound go with each picture, with both sides.
    #[must_use]
    pub const fn samples(size: VideoSize) -> usize {
        (Self::SOUND_RATE / size.rate) as usize * Self::SIDES as usize
    }

    /// A picture, and what is heard while it is seen.
    pub fn add(&mut self, pixels: &[Color32], sound: &[f32]) -> Result<(), Failure> {
        self.add_picture(pixels)?;
        self.add_sound(sound)
    }

    pub fn add_picture(&mut self, pixels: &[Color32]) -> Result<(), Failure> {
        self.picture.fill(pixels);
        let sample = self.pictures.add(&self.picture)?;
        let written = self.file.add(&mut self.seen, &sample.bytes, sample.is_whole);
        written.map_err(|_| Failure::Storage)?;
        self.count += 1;
        Ok(())
    }

    /// Both sides, one after the other. It can come before or after the picture
    /// of its moment.
    pub fn add_sound(&mut self, sound: &[f32]) -> Result<(), Failure> {
        let pushed = self.sound.push_pcm(sound, Self::SIDES, Self::SOUND_RATE);
        pushed.map_err(|_| Failure::VideoFailed)?;
        self.write_sound()
    }

    fn write_sound(&mut self) -> Result<(), Failure> {
        while let Ok(packet) = self.sound.next_packet() {
            let written = self.file.add(&mut self.heard, &packet.data, true);
            written.map_err(|_| Failure::Storage)?;
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), Failure> {
        self.sound.finish();
        self.write_sound()?;
        self.heard.skipped = self.sound.priming_samples();
        let size = [self.size.width, self.size.height];
        self.seen.entry = picture_entry(size, &self.pictures.about);
        let about = audio_specific_config_bytes(Self::SOUND_RATE, Self::SIDES);
        self.heard.entry = sound_entry(Self::SIDES, Self::SOUND_RATE, self.sound_bits, &about);
        let seconds = f64::from(self.count) / f64::from(self.size.rate.max(1));
        let done = self.file.finish(&[self.seen, self.heard], seconds);
        done.map_err(|_| Failure::Storage)
    }
}
