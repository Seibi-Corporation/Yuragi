use std::io::{self, Seek, SeekFrom, Write};

use super::mp4_boxes::{STRAIGHT, boxed, full, number, numbers, shorts};

/// All that a track has: where each piece is, and how long it lasts.
#[derive(Debug, Default)]
pub struct Mp4Track {
    pub is_picture: bool,
    /// How many parts a second has.
    pub parts: u32,
    /// How many of them each piece lasts.
    pub each: u32,
    /// What is skipped at the start.
    pub skipped: u32,
    /// The size to be seen.
    pub size: [u16; 2],
    /// How its pieces are, made by `mp4_boxes`.
    pub entry: Vec<u8>,
    pub sizes: Vec<u32>,
    pub places: Vec<u64>,
    pub whole: Vec<u32>,
}

/// Writes the pieces as they come, and at the end where each one is.
pub struct Mp4File<W> {
    out: W,
    place: u64,
    start: u64,
}

/// The size of the box of the pieces is written in its long way.
const LONG: u64 = 8;

impl<W: Write + Seek> Mp4File<W> {
    pub fn new(mut out: W) -> io::Result<Self> {
        let kind = boxed("ftyp", &[b"isom", &numbers(&[512]), b"isomiso2avc1mp41"]);
        out.write_all(&kind)?;
        let start = kind.len() as u64;
        out.write_all(&boxed("mdat", &[&[0; LONG as usize]]))?;
        Ok(Self { out, place: start + LONG * 2, start })
    }

    pub fn add(&mut self, track: &mut Mp4Track, bytes: &[u8], is_whole: bool) -> io::Result<()> {
        self.out.write_all(bytes)?;
        track.sizes.push(u32::try_from(bytes.len()).unwrap_or(u32::MAX));
        track.places.push(self.place);
        if is_whole {
            track.whole.push(u32::try_from(track.sizes.len()).unwrap_or(u32::MAX));
        }
        self.place += bytes.len() as u64;
        Ok(())
    }

    /// `seconds` is how long it all lasts.
    pub fn finish(mut self, tracks: &[Mp4Track], seconds: f64) -> io::Result<()> {
        let time = (seconds * f64::from(THOUSAND)).round() as u32;
        let next = number(tracks.len() + 1);
        let head = [
            numbers(&[0, 0, THOUSAND, time, 0x1_0000]),
            shorts(&[0x100, 0, 0, 0, 0, 0]),
            numbers(&STRAIGHT),
            numbers(&[0; 6]),
        ];
        let head = full("mvhd", 0, &[&head.concat(), &next]);
        let tracks = tracks.iter().enumerate().map(|(index, track)| track.boxed(index + 1, time));
        let all = [head].into_iter().chain(tracks).collect::<Vec<_>>().concat();
        self.out.write_all(&boxed("moov", &[&all]))?;
        // Now it is known how much there is.
        self.out.seek(SeekFrom::Start(self.start))?;
        self.out.write_all(&numbers(&[1]))?;
        self.out.seek(SeekFrom::Start(self.start + LONG))?;
        self.out.write_all(&(self.place - self.start).to_be_bytes())?;
        self.out.flush()
    }
}

const THOUSAND: u32 = 1000;
/// It is on, and it is part of the film.
const SEEN: u32 = 3;
/// No language.
const NONE: u16 = 0x55c4;

impl Mp4Track {
    fn boxed(&self, id: usize, time: u32) -> Vec<u8> {
        let loud = if self.is_picture { 0 } else { 0x100 };
        let sizes = self.size.map(|side| u32::from(side) << 16);
        let head = [
            &numbers(&[0, 0])[..],
            &number(id),
            &numbers(&[0, time, 0, 0]),
            &shorts(&[0, 0, loud, 0]),
            &numbers(&STRAIGHT),
            &numbers(&sizes),
        ];
        let head = full("tkhd", SEEN, &head);
        let trim = numbers(&[1, time, self.skipped, 0x1_0000]);
        let trim = boxed("edts", &[&full("elst", 0, &[&trim])]);
        let long = u32::try_from(self.sizes.len()).unwrap_or(u32::MAX).saturating_mul(self.each);
        let about = [&numbers(&[0, 0, self.parts, long])[..], &shorts(&[NONE, 0])];
        let about = full("mdhd", 0, &about);
        let kind: &[u8; 4] = if self.is_picture { b"vide" } else { b"soun" };
        let who = full("hdlr", 0, &[&[0; 4], kind, &[0; 12], b"yuragi\0"]);
        let look =
            if self.is_picture { full("vmhd", 1, &[&[0; 8]]) } else { full("smhd", 0, &[&[0; 4]]) };
        let here = full("dref", 0, &[&numbers(&[1]), &full("url ", 1, &[])]);
        let here = boxed("dinf", &[&here]);
        let inside = boxed("minf", &[&look, &here, &self.pieces()]);
        boxed("trak", &[&head, &trim, &boxed("mdia", &[&about, &who, &inside])])
    }

    /// Where each piece is, how large and how long.
    fn pieces(&self) -> Vec<u8> {
        let count = number(self.sizes.len());
        let one = numbers(&[1]);
        let places: Vec<u8> = self.places.iter().flat_map(|place| place.to_be_bytes()).collect();
        let each = self.each.to_be_bytes();
        let whole = full("stss", 0, &[&number(self.whole.len()), &numbers(&self.whole)]);
        let whole = if self.is_picture { whole } else { Vec::new() };
        let entry = full("stsd", 0, &[&one, &self.entry]);
        let times = full("stts", 0, &[&one, &count, &each]);
        let groups = full("stsc", 0, &[&numbers(&[1, 1, 1, 1])]);
        let sizes = full("stsz", 0, &[&[0; 4], &count, &numbers(&self.sizes)]);
        let places = full("co64", 0, &[&count, &places]);
        boxed("stbl", &[&entry, &times, &whole, &groups, &sizes, &places])
    }
}
