use openh264::encoder::{
    BitRate, Complexity, Encoder, EncoderConfig, FrameRate, IntraFramePeriod, Profile, QpRange,
    RateControlMode, UsageType, VuiConfig,
};
use openh264::{OpenH264API, Timestamp};

use super::VideoQuality;
use super::yuv_picture::YuvPicture;
use crate::core::errors::Failure;

/// Makes the pictures small, one after another.
pub struct H264Track {
    encoder: Encoder,
    /// What a player has to know before the first picture.
    pub about: [Vec<u8>; 2],
    pictures: u64,
    rate: u32,
}

/// A picture that is ready to be written.
pub struct Sample {
    pub bytes: Vec<u8>,
    /// It does not need the ones before.
    pub is_whole: bool,
}

/// The kinds of the pieces of a video that say how it is.
const ABOUT: [u8; 2] = [7, 8];
const KIND: u8 = 0x1f;
const WHOLE: u8 = 5;

impl H264Track {
    pub fn new(quality: VideoQuality, rate: u32) -> Result<Self, Failure> {
        let [finest, coarsest] = quality.coarse();
        let config = EncoderConfig::new()
            .bitrate(BitRate::from_bps(quality.bits()))
            .max_frame_rate(FrameRate::from_hz(rate as f32))
            .rate_control_mode(RateControlMode::Quality)
            .qp(QpRange::new(finest, coarsest))
            .usage_type(UsageType::CameraVideoRealTime)
            .complexity(Complexity::High)
            .profile(Profile::High)
            .intra_frame_period(IntraFramePeriod::from_num_frames(rate * 2))
            .skip_frames(false)
            .vui(VuiConfig::bt709());
        let encoder = Encoder::with_api_config(OpenH264API::from_source(), config);
        let encoder = encoder.map_err(|_| Failure::VideoFailed)?;
        Ok(Self { encoder, about: [Vec::new(), Vec::new()], pictures: 0, rate })
    }

    pub fn add(&mut self, picture: &YuvPicture) -> Result<Sample, Failure> {
        let time = Timestamp::from_millis(self.pictures * 1000 / u64::from(self.rate.max(1)));
        self.pictures += 1;
        let made = self.encoder.encode_at(picture, time).map_err(|_| Failure::VideoFailed)?;
        let mut sample = Sample { bytes: Vec::new(), is_whole: false };
        let layers = (0..made.num_layers()).filter_map(|index| made.layer(index));
        for layer in layers {
            for piece in (0..layer.nal_count()).filter_map(|index| layer.nal_unit(index)) {
                // It comes with a mark in front, and the file wants its size.
                let start = piece.iter().position(|byte| *byte == 1).map_or(0, |at| at + 1);
                let piece = &piece[start..];
                let kind = piece.first().map_or(0, |first| first & KIND);
                if let Some(index) = ABOUT.iter().position(|one| *one == kind) {
                    piece.clone_into(&mut self.about[index]);
                    continue;
                }
                sample.is_whole |= kind == WHOLE;
                let size = u32::try_from(piece.len()).map_err(|_| Failure::VideoFailed)?;
                sample.bytes.extend(size.to_be_bytes());
                sample.bytes.extend(piece);
            }
        }
        if sample.bytes.is_empty() { Err(Failure::VideoFailed) } else { Ok(sample) }
    }
}
