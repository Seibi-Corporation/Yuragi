use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{Color32, Context, Pos2, RawInput, Rect, Vec2, ViewportId};

use super::super::super::data::models::{Diagram, Picture, Skin};
use super::super::super::data::services::{CubePack, LogoPack};
use super::super::state::{EditorState, SoundRoom, VideoProgress, VideoWork};
use super::cube_painter::CubePainter;
use super::photo_cache::PhotoCache;
use super::play_canvas::PlayCanvas;
use super::tech_painter::TechPainter;
use crate::core::constants::FileNames;
use crate::core::errors::Failure;
use crate::core::l10n::YuragiTexts;
use crate::core::platform::{SoundFormat, SoundSource, Speaker};
use crate::core::theme::{YuragiSizes, YuragiTheme, YuragiTypography};
use crate::core::video::{Raster, VideoQuality, VideoSize, VideoWriter};

/// What a video is made of.
#[derive(Clone)]
pub struct FilmOrder {
    pub diagram: Diagram,
    pub theme: YuragiTheme,
    pub texts: &'static YuragiTexts,
    pub size: VideoSize,
    pub quality: VideoQuality,
    /// The textures of the blocks, when they are not the ones of the app.
    pub pack: Option<Arc<CubePack>>,
    /// The logos of the cards, of who makes the video.
    pub logos: Option<Arc<LogoPack>>,
}

impl FilmOrder {
    /// What is open now, as it is seen in the window.
    #[must_use]
    pub fn of(ctx: &Context, state: &EditorState, texts: &'static YuragiTexts) -> Self {
        Self {
            diagram: state.diagram().clone(),
            theme: YuragiTheme::current(ctx),
            texts,
            size: VideoSize::FULL,
            quality: state.video.quality,
            pack: CubePainter::pack(ctx),
            logos: TechPainter::pack(ctx),
        }
    }
}

/// Plays the timeline apart, as when it is presented, and looks at it picture
/// by picture. It does not hurry: each one has all the time that it needs.
pub struct FilmCamera {
    ctx: Context,
    state: EditorState,
    texts: &'static YuragiTexts,
    tape: Tape,
    raster: Raster,
    size: VideoSize,
    photos: Vec<(Picture, bool)>,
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
        let ctx = Context::default();
        YuragiTypography::install(&ctx);
        order.theme.apply(&ctx);
        order.texts.use_in(&ctx);
        CubePainter::use_pack(&ctx, order.pack.clone());
        TechPainter::use_pack(&ctx, order.logos.clone());
        let photos = order.diagram.shapes().iter().filter_map(|shape| {
            let repeats = shape.texture.is_some_and(|texture| texture.skin == Skin::Photo);
            Some((shape.picture.clone()?, repeats))
        });
        let photos = photos.collect();
        let tape = Tape::default();
        let mut state = EditorState::default();
        state.replace(order.diagram.clone());
        state.room = SoundRoom::silent_of_voice(Box::new(tape.clone()));
        let (texts, size) = (order.texts, order.size);
        let raster = Raster::new(size.pixels());
        let mut camera = Self { ctx, state, texts, tape, raster, size, photos, time: 0.0 };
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
            let is_ready = self.photos.iter().all(|one| self.look_at(one));
            if is_ready || PhotoCache::rests(&self.ctx) {
                break;
            }
            std::thread::sleep(Duration::from_millis(u64::from(self.size.rate)));
        }
    }

    fn look_at(&self, (picture, repeats): &(Picture, bool)) -> bool {
        let found = if *repeats {
            PhotoCache::repeated(&self.ctx, picture)
        } else {
            PhotoCache::texture(&self.ctx, picture)
        };
        found.is_some()
    }

    fn turn(&mut self) {
        let one = f64::from(self.size.rate).recip();
        self.time += one;
        let size = self.size.pixels().map(|side| side as f32);
        let scale = size[1] / YuragiSizes::VIDEO_HEIGHT;
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::from(size) / scale);
        let mut input = RawInput {
            screen_rect: Some(screen),
            time: Some(self.time),
            predicted_dt: one as f32,
            ..RawInput::default()
        };
        if let Some(view) = input.viewports.get_mut(&ViewportId::ROOT) {
            view.native_pixels_per_point = Some(scale);
        }
        // A photo that is not seen for a while is not forgotten.
        for photo in &self.photos {
            self.look_at(photo);
        }
        let (state, texts) = (&mut self.state, self.texts);
        let mut made = self.ctx.run_ui(input, |ui| PlayCanvas::show(ui, texts, state));
        let meshes = self.ctx.tessellate(made.shapes, made.pixels_per_point);
        self.raster.paint(&mut made.textures_delta, &meshes, made.pixels_per_point);
    }

    /// Makes the video in another thread, so the person goes on.
    #[must_use]
    pub fn start(ctx: &Context, order: FilmOrder, path: PathBuf) -> VideoWork {
        let (sender, answer) = channel();
        let progress = Arc::new(VideoProgress::default());
        let work = VideoWork {
            path: path.clone(),
            progress: Arc::clone(&progress),
            started: ctx.input(|input| input.time),
            answer,
        };
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let made = Self::write(&order, &path, &progress, || ctx.request_repaint());
            // It only fails when the app has closed: there is nobody to tell.
            let _ = sender.send(made);
            ctx.request_repaint();
        });
        work
    }

    /// It has another name until it is complete, so a file with its own name is
    /// always a whole video.
    pub fn write(
        order: &FilmOrder,
        path: &Path,
        progress: &VideoProgress,
        tell: impl Fn(),
    ) -> Result<(), Failure> {
        let undone = path.with_extension(FileNames::UNDONE);
        let made = Self::film(order, &undone, progress, tell);
        if made.is_err() || progress.is_left() {
            // There is nothing to erase when it could not even start.
            let _ = std::fs::remove_file(&undone);
            return made;
        }
        std::fs::rename(&undone, path).map_err(|_| Failure::Storage)
    }

    fn film(
        order: &FilmOrder,
        path: &Path,
        progress: &VideoProgress,
        tell: impl Fn(),
    ) -> Result<(), Failure> {
        let mut writer = VideoWriter::new(path, order.size, order.quality)?;
        let mut camera = Self::new(order);
        let all = Self::pictures(order).max(1);
        for done in 0..all {
            if progress.is_left() {
                return Ok(());
            }
            let (pixels, sound) = camera.next_picture();
            writer.add(pixels, &sound)?;
            progress.tell(done + 1, all);
            tell();
        }
        writer.finish()
    }
}
