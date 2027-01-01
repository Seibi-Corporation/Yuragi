//! Makes a video without a window: it paints each picture by itself, and
//! writes it down with its sound.

mod gif_writer;
mod h264_track;
mod mp4_boxes;
mod mp4_file;
mod picture_fit;
mod raster;
mod raster_texture;
mod raster_triangle;
mod recorder;
mod sound_line;
mod video_quality;
mod video_writer;
mod yuv_picture;

pub use gif_writer::GifWriter;
pub use picture_fit::PictureFit;
pub use raster::Raster;
pub use recorder::{Recorder, Taped, Ticket};
pub use sound_line::SoundLine;
pub use video_quality::VideoQuality;
pub use video_writer::{VideoSize, VideoWriter};
