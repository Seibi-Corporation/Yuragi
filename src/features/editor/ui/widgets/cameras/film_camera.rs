use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use egui::{Color32, Context, Ui, Vec2};

use super::super::super::super::data::models::{Diagram, Film};
use super::super::super::super::data::services::story_steps;
use super::super::super::state::{EditorState, SoundRoom, VideoProgress, VideoWork};
use super::super::drawing::play_canvas::PlayCanvas;
use super::darkroom::{Darkroom, ExportLooks};
use crate::core::errors::Failure;
use crate::core::l10n::YuragiTexts;
use crate::core::platform::{SoundFormat, SoundSource, Speaker};
use crate::core::theme::{YuragiCanvas, YuragiMotion, YuragiSizes};
use crate::core::video::{GifWriter, Raster, VideoQuality, VideoSize, VideoWriter};

/// What a video is made of.
#[derive(Clone)]
pub struct FilmOrder {
    pub diagram: Diagram,
    pub looks: ExportLooks,
    pub size: VideoSize,
    /// How many pixels each point has.
    pub scale: f32,
    pub quality: VideoQuality,
    /// Without sound, and it plays by itself in any chat.
    pub is_gif: bool,
}

impl FilmOrder {
    /// What is open now, as it is seen in the window.
    #[must_use]
    pub fn of(ctx: &Context, state: &EditorState, texts: &'static YuragiTexts) -> Self {
        let size = VideoSize::FULL;
        Self {
            diagram: state.diagram().shared(),
            looks: ExportLooks::of(ctx, texts),
            size,
            scale: f32::from(size.height) / YuragiSizes::VIDEO_HEIGHT,
            quality: state.video.quality,
            is_gif: false,
        }
    }

    /// An animation as large as what it shows. `side` is its longest one, in
    /// pixels.
    #[must_use]
    pub fn gif(diagram: Diagram, looks: ExportLooks, side: f32) -> Self {
        let bounds = diagram.bounds().map_or(Vec2::splat(1.0), |bounds| bounds.size());
        let (size, scale) = Self::gif_size(bounds, side);
        let diagram = Self::alive(diagram);
        Self { diagram, looks, size, scale, quality: VideoQuality::default(), is_gif: true }
    }

    /// Without a timeline, its stories are told by themselves, all of them.
    #[must_use]
    pub fn alive(mut diagram: Diagram) -> Diagram {
        let has_film = !diagram.film().is_empty();
        if has_film {
            return diagram;
        }
        let mut longest: f32 = 0.0;
        let ids: Vec<_> = diagram.shapes().iter().map(|shape| shape.id).collect();
        for id in ids {
            if let Some(plan) = diagram.shape_mut(id).and_then(|shape| shape.plan.as_mut()) {
                plan.repeats = true;
                longest = longest.max(YuragiMotion::PLAN_RUNS + YuragiMotion::STORY_RESTS as f32);
            }
            if let Some(story) = diagram.shape_mut(id).and_then(|shape| shape.story.as_mut()) {
                story.repeats = true;
                let seconds = story_steps(story) as f32 / story.pace.max(f32::EPSILON);
                longest = longest.max(seconds + YuragiMotion::STORY_RESTS as f32);
            }
        }
        if longest > 0.0 {
            let film = Film { seconds: longest, ..diagram.film().clone() };
            diagram.set_film(film);
        }
        diagram
    }

    /// Also how many pixels each point has.
    #[must_use]
    pub fn gif_size(bounds: Vec2, side: f32) -> (VideoSize, f32) {
        let view = bounds + Vec2::splat(2.0 * YuragiCanvas::FIT_MARGIN);
        // What is small is not made so large that it looks like another thing.
        let scale = (side / view.max_elem()).min(YuragiSizes::GIF_SCALE_MOST);
        let [width, height] = [view.x, view.y].map(|one| (one * scale).round() as u16);
        let size = VideoSize { width, height, rate: GifWriter::RATE };
        (size, scale)
    }
}

/// Plays the timeline apart, as when it is presented, and looks at it picture
/// by picture. It does not hurry: each one has all the time that it needs.
pub struct FilmCamera {
    room: Darkroom,
    state: EditorState,
    texts: &'static YuragiTexts,
    tape: Tape,
    raster: Raster,
    size: VideoSize,
    scale: f32,
    time: f64,
}

/// Speakers that keep what they would play.
#[derive(Clone, Default)]
struct Tape(Arc<Mutex<Option<SoundSource>>>);

impl Speaker for Tape {
    fn play(&mut self, source: SoundSource) -> Result<(), Failure> {
        *self.0.lock().map_err(|_| Failure::NoSpeaker)? = Some(source);
        Ok(())
    }

    fn stop(&mut self) {
        if let Ok(mut source) = self.0.lock() {
            *source = None;
        }
    }
}

impl FilmCamera {
    #[must_use]
    pub fn new(order: &FilmOrder) -> Self {
        let room = Darkroom::new(&order.looks, [&order.diagram]);
        let tape = Tape::default();
        let mut state = EditorState::default();
        state.replace(order.diagram.clone());
        state.room = SoundRoom::silent_of_voice(Box::new(tape.clone()));
        let (texts, size, scale) = (order.looks.texts, order.size, order.scale);
        let raster = Raster::new(size.pixels());
        let mut camera = Self { room, state, texts, tape, raster, size, scale, time: 0.0 };
        camera.warm_up();
        camera.state.start_show(false);
        camera
    }

    /// How many pictures the timeline has.
    #[must_use]
    pub fn pictures(order: &FilmOrder) -> u32 {
        (order.diagram.film().seconds * order.size.rate as f32).round() as u32
    }

    /// The next picture, and what is heard while it is seen.
    pub fn next_picture(&mut self) -> (&[Color32], Vec<f32>) {
        self.turn();
        let mut sound = vec![0.0; VideoWriter::samples(self.size)];
        let format =
            SoundFormat { rate: VideoWriter::SOUND_RATE, sides: usize::from(VideoWriter::SIDES) };
        if let Ok(mut source) = self.tape.0.lock()
            && let Some(source) = source.as_mut()
        {
            source(&mut sound, format);
        }
        (self.raster.pixels(), sound)
    }

    /// The letters and the photos have to be here before the first picture.
    fn warm_up(&mut self) {
        loop {
            self.turn();
            if self.room.is_ready() {
                break;
            }
        }
    }

    fn turn(&mut self) {
        let one = f64::from(self.size.rate).recip();
        self.time += one;
        let size = Vec2::from(self.size.pixels().map(|side| side as f32)) / self.scale;
        let (state, texts) = (&mut self.state, self.texts);
        let paint = |ui: &mut Ui| PlayCanvas::show(ui, texts, state);
        let mut made = self.room.run(size, self.scale, [self.time, one], paint);
        let meshes = self.room.ctx.tessellate(made.shapes, made.pixels_per_point);
        self.raster.paint(&mut made.textures_delta, &meshes, made.pixels_per_point);
    }

    /// Makes the video in another thread, so the person goes on.
    #[must_use]
    pub fn start(ctx: &Context, order: FilmOrder, path: PathBuf) -> VideoWork {
        VideoWork::begin(ctx, path, move |path, progress, tell| {
            Self::film(&order, path, progress, tell)
        })
    }

    pub fn write(
        order: &FilmOrder,
        path: &Path,
        progress: &VideoProgress,
        tell: impl Fn(),
    ) -> Result<(), Failure> {
        VideoWork::write(path, progress, |path| Self::film(order, path, progress, &tell))
    }

    fn film(
        order: &FilmOrder,
        path: &Path,
        progress: &VideoProgress,
        tell: &dyn Fn(),
    ) -> Result<(), Failure> {
        let mut writer = if order.is_gif {
            FilmWriter::Gif(GifWriter::new(path, order.size)?)
        } else {
            FilmWriter::Video(Box::new(VideoWriter::new(path, order.size, order.quality)?))
        };
        let mut camera = Self::new(order);
        let all = Self::pictures(order).max(1);
        for done in 0..all {
            if progress.is_left() {
                return Ok(());
            }
            let (pixels, sound) = camera.next_picture();
            match &mut writer {
                FilmWriter::Gif(writer) => writer.add(pixels)?,
                FilmWriter::Video(writer) => writer.add(pixels, &sound)?,
            }
            progress.tell(done + 1, all);
            tell();
        }
        match writer {
            FilmWriter::Gif(writer) => writer.finish(),
            FilmWriter::Video(writer) => writer.finish(),
        }
    }
}

/// What each picture goes to.
enum FilmWriter {
    Gif(GifWriter),
    Video(Box<VideoWriter>),
}
