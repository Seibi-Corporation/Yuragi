//! What the codec writes comes back bit by bit.

use yuragi::core::codec::{FloatCodec, FloatReader};
use yuragi::core::errors::Failure;

fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|value| value.to_bits()).collect()
}

fn encode(values: &[f32], channels: u16, frames: u32) -> Vec<u8> {
    FloatCodec::new(channels, frames).unwrap().encode(values).unwrap()
}

/// The same in any machine.
fn random(seed: &mut u64) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 32) as u32
}

/// Positions, sizes and a turn that go along the time, as the ones of a track.
fn track(frames: usize) -> Vec<f32> {
    let of = |frame: usize| {
        let time = frame as f32 / 30.0;
        let eased = time.sin().mul_add(0.5, 0.5);
        [eased * 320.0, eased.powi(2) * -80.0, 1.0, 1.0, time * 0.1, eased.min(1.0)]
    };
    (0..frames).flat_map(of).collect()
}

#[test]
fn every_bit_comes_back() {
    let odd = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        f32::MIN_POSITIVE,
        f32::from_bits(1),
        -f32::from_bits(1),
        f32::MAX,
        f32::MIN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::from_bits(0x7F80_0001),
        f32::from_bits(0xFFFF_FFFF),
        f32::EPSILON,
        0.1,
    ];
    let mut seed = 0x9E37_79B9_7F4A_7C15;
    let noise: Vec<_> = (0..3000).map(|_| f32::from_bits(random(&mut seed))).collect();
    let steps: Vec<_> = (0..3000).map(|step| (step / 7) as f32 * 0.25).collect();
    for values in [odd.to_vec(), noise, steps, track(500), vec![4.5; 3000], Vec::new()] {
        for channels in [1, 2, 4] {
            let whole = values.len() / channels * channels;
            let values = &values[..whole];
            for frames in [1, 2, 3, 31, 32, 33, 256, 65_536] {
                let bytes = encode(values, channels as u16, frames);
                let back = FloatReader::open(&bytes).unwrap().decode().unwrap();
                assert_eq!(bits(&back), bits(values), "{channels} channels in {frames}");
            }
        }
    }
}

#[test]
fn a_track_takes_much_less_room_and_noise_almost_the_same() {
    let values = track(3000);
    let whole = values.len() * 4;
    let bytes = encode(&values, 6, FloatCodec::FRAMES).len();
    assert!(bytes * 2 < whole, "{bytes} of {whole}");
    let still = encode(&vec![1.0; 60_000], 6, FloatCodec::FRAMES).len();
    assert!(still * 50 < 240_000, "{still}");
    let mut seed = 7;
    let noise: Vec<_> = (0..60_000).map(|_| f32::from_bits(random(&mut seed))).collect();
    let bytes = encode(&noise, 6, FloatCodec::FRAMES).len();
    assert!(bytes < 240_000 * 103 / 100, "{bytes}");
}

#[test]
fn some_frames_are_read_without_the_others() {
    let values = track(1000);
    let mut bytes = encode(&values, 6, 100);
    let reader = FloatReader::open(&bytes).unwrap();
    assert_eq!((reader.frames(), reader.channels(), reader.chunks()), (1000, 6, 10));
    for range in [0..0, 0..1, 99..101, 250..777, 999..1000, 1000..1000, 300..400] {
        let back = reader.read(range.clone()).unwrap();
        assert_eq!(bits(&back), bits(&values[range.start * 6..range.end * 6]), "{range:?}");
    }
    assert_eq!(bits(&reader.chunk(3).unwrap()), bits(&values[1800..2400]));
    assert!(reader.chunk(10).is_err() && reader.read(0..1001).is_err());
    // The last chunk is damaged, and the first ones are still there.
    *bytes.last_mut().unwrap() ^= 1;
    let reader = FloatReader::open(&bytes).unwrap();
    assert_eq!(bits(&reader.read(0..900).unwrap()), bits(&values[..5400]));
    assert_eq!(reader.read(0..901), Err(Failure::Unreadable));
}

#[test]
fn what_is_damaged_is_never_taken_as_good() {
    let values = track(70);
    let good = encode(&values, 6, 16);
    let read = |bytes: &[u8]| FloatReader::open(bytes).and_then(|reader| reader.decode());
    assert!(read(&good).is_ok());
    for place in 0..good.len() {
        for change in [1, 0x80, 0xFF] {
            let mut bytes = good.clone();
            bytes[place] ^= change;
            assert!(read(&bytes).is_err(), "byte {place}");
        }
        assert!(read(&good[..place]).is_err(), "cut at {place}");
    }
    let longer = [good.as_slice(), &[0]].concat();
    assert!(read(&longer).is_err());
    let mut later = good;
    later[4] = 2;
    assert_eq!(read(&later), Err(Failure::TooNew));
    let mut seed = 99;
    for size in 0..400 {
        let noise: Vec<_> = (0..size).map(|_| random(&mut seed) as u8).collect();
        assert!(read(&noise).is_err());
    }
}

#[test]
fn it_says_no_to_what_has_no_sense() {
    assert!(FloatCodec::new(0, 256).is_none() && FloatCodec::new(1, 0).is_none());
    assert!(FloatCodec::new(FloatCodec::MOST_CHANNELS + 1, 1).is_none());
    assert!(FloatCodec::new(1, FloatCodec::MOST_FRAMES + 1).is_none());
    let codec = FloatCodec::new(4, 8).unwrap();
    assert!(codec.encode(&[0.0; 7]).is_none(), "the last frame is not whole");
}

#[test]
fn a_small_file_never_asks_for_a_lot_of_memory() {
    // It says that it has as much as it can, with sums that are right.
    let sum = |bytes: &[u8]| {
        bytes
            .iter()
            .fold(0x811C_9DC5_u32, |sum, byte| (sum ^ u32::from(*byte)).wrapping_mul(0x0100_0193))
    };
    let chunk = [0_u8; 6];
    let mut bytes = [b"yflt".as_slice(), &[1], &1024_u16.to_le_bytes()].concat();
    bytes.extend(65_536_u32.to_le_bytes());
    bytes.extend((65_536_u64 * 1000).to_le_bytes());
    for index in 0..1000 {
        let own: &[u8] = if index == 0 { &chunk } else { &[] };
        bytes.extend((own.len() as u32).to_le_bytes());
        bytes.extend(sum(own).to_le_bytes());
    }
    bytes.extend(sum(&bytes).to_le_bytes());
    bytes.extend(chunk);
    let reader = FloatReader::open(&bytes).unwrap();
    assert_eq!(reader.decode(), Err(Failure::Unreadable));
}

#[test]
#[ignore = "it only says how small and how fast it is"]
fn how_small_it_is() {
    let values = track(9000);
    let start = std::time::Instant::now();
    let bytes = encode(&values, 6, FloatCodec::FRAMES);
    let written = start.elapsed();
    let start = std::time::Instant::now();
    let back = FloatReader::open(&bytes).unwrap().decode().unwrap();
    println!("{} -> {} bytes, {written:?}, {:?}", back.len() * 4, bytes.len(), start.elapsed());
}
