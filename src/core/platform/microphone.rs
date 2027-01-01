use std::sync::mpsc::{Receiver, Sender, channel};

use cpal::traits::{DeviceTrait as _, HostTrait as _, StreamTrait as _};
use cpal::{Device, FromSample, Sample as _, SampleFormat, SizedSample, Stream, StreamConfig};

use crate::core::errors::Failure;

/// Who hears the voice of a person.
pub trait Microphone {
    /// The ones that are plugged in, by their names.
    fn names(&self) -> Vec<String> {
        Vec::new()
    }
    /// The next time it listens with this one, or with the usual one.
    fn use_one(&mut self, _name: Option<String>) {}
    /// Starts to listen. Gives how many samples there are in a second.
    fn start(&mut self) -> Result<u32, Failure>;
    /// What it heard since the last time, from -1 to 1, of one side.
    fn heard(&mut self) -> Vec<f32>;
    fn stop(&mut self);
}

/// The one that the computer uses now, until another one is chosen.
#[derive(Default)]
pub struct NativeMicrophone {
    chosen: Option<String>,
    open: Option<(Stream, Receiver<Vec<f32>>)>,
}

impl Microphone for NativeMicrophone {
    fn names(&self) -> Vec<String> {
        let devices = cpal::default_host().input_devices();
        let mut names: Vec<_> =
            devices.into_iter().flatten().filter_map(|one| name(&one)).collect();
        names.sort();
        names.dedup();
        names
    }

    fn use_one(&mut self, name: Option<String>) {
        self.chosen = name;
    }

    fn start(&mut self) -> Result<u32, Failure> {
        self.stop();
        let host = cpal::default_host();
        // One that was unplugged gives its place to the usual one.
        let chosen = self.chosen.as_ref().and_then(|chosen| {
            host.input_devices().ok()?.find(|one| name(one).as_ref() == Some(chosen))
        });
        let device = chosen.or_else(|| host.default_input_device()).ok_or(Failure::NoMicrophone)?;
        let found = device.default_input_config().map_err(|_| Failure::NoMicrophone)?;
        let (format, config) = (found.sample_format(), StreamConfig::from(found));
        let rate = config.sample_rate;
        let (sender, receiver) = channel();
        let stream = match format {
            SampleFormat::F32 => open::<f32>(&device, config, sender),
            SampleFormat::I16 => open::<i16>(&device, config, sender),
            SampleFormat::U16 => open::<u16>(&device, config, sender),
            SampleFormat::I32 => open::<i32>(&device, config, sender),
            _ => None,
        };
        // The person can also have said no to it in their system.
        let stream = stream.ok_or(Failure::NoMicrophone)?;
        stream.play().map_err(|_| Failure::NoMicrophone)?;
        self.open = Some((stream, receiver));
        Ok(rate)
    }

    fn heard(&mut self) -> Vec<f32> {
        self.open.iter().flat_map(|(_, receiver)| receiver.try_iter()).flatten().collect()
    }

    fn stop(&mut self) {
        self.open = None;
    }
}

fn name(device: &Device) -> Option<String> {
    Some(device.description().ok()?.name().to_owned())
}

fn open<S: SizedSample>(
    device: &Device,
    config: StreamConfig,
    sender: Sender<Vec<f32>>,
) -> Option<Stream>
where
    f32: FromSample<S>,
{
    let sides = usize::from(config.channels.max(1));
    let hear = move |heard: &[S], _: &_| {
        // One side is enough for a voice: the middle of all of them.
        let frames = heard.chunks(sides).map(|frame| {
            let all: f32 = frame.iter().map(|sample| f32::from_sample(*sample)).sum();
            all / frame.len() as f32
        });
        // It only fails when nobody listens any more.
        let _ = sender.send(frames.collect());
    };
    device.build_input_stream(config, hear, |_| {}, None).ok()
}
