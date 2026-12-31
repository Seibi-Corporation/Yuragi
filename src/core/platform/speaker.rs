use cpal::traits::{DeviceTrait as _, HostTrait as _, StreamTrait as _};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};

use crate::core::errors::Failure;

/// How the speakers want the samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundFormat {
    /// How many of each side go in a second.
    pub rate: u32,
    pub sides: usize,
}

/// Who gives the samples when the speakers ask for them, from another thread.
pub type SoundSource = Box<dyn FnMut(&mut [f32], SoundFormat) + Send>;

/// Where the sound of the app comes out.
pub trait Speaker {
    /// From now on they ask this source, until `stop`.
    fn play(&mut self, source: SoundSource) -> Result<(), Failure>;
    fn stop(&mut self);
}

/// The ones that the computer uses now.
#[derive(Default)]
pub struct NativeSpeaker {
    stream: Option<Stream>,
}

impl Speaker for NativeSpeaker {
    fn play(&mut self, source: SoundSource) -> Result<(), Failure> {
        self.stop();
        let device = cpal::default_host().default_output_device().ok_or(Failure::NoSpeaker)?;
        let found = device.default_output_config().map_err(|_| Failure::NoSpeaker)?;
        let (format, config) = (found.sample_format(), found.into());
        let stream = match format {
            SampleFormat::F32 => open::<f32>(&device, config, source),
            SampleFormat::I16 => open::<i16>(&device, config, source),
            SampleFormat::U16 => open::<u16>(&device, config, source),
            SampleFormat::I32 => open::<i32>(&device, config, source),
            _ => None,
        };
        let stream = stream.ok_or(Failure::NoSpeaker)?;
        stream.play().map_err(|_| Failure::NoSpeaker)?;
        self.stream = Some(stream);
        Ok(())
    }

    fn stop(&mut self) {
        self.stream = None;
    }
}

fn open<S: SizedSample + FromSample<f32>>(
    device: &Device,
    config: StreamConfig,
    mut source: SoundSource,
) -> Option<Stream> {
    let format = SoundFormat { rate: config.sample_rate, sides: usize::from(config.channels) };
    let mut samples = Vec::new();
    let fill = move |out: &mut [S], _: &_| {
        samples.resize(out.len(), 0.0);
        source(&mut samples, format);
        for (out, sample) in out.iter_mut().zip(&samples) {
            *out = S::from_sample(*sample);
        }
    };
    // Speakers that go away are silent, and the film goes on without them.
    device.build_output_stream(config, fill, |_| {}, None).ok()
}
