use egui::Vec2;

use super::super::models::{Diagram, ObjectId, Pose};
use crate::core::codec::{FloatCodec, FloatReader};
use crate::core::errors::Failure;
use crate::core::theme::YuragiMotion;

/// The tracks of a film as they are seen, picture by picture, in a flat array of
/// floats that is kept small. Each track has six channels: the numbers of a pose.
/// What a movement does besides, as breaking in pieces, is not a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BakedFilm {
    /// In the order of their channels.
    objects: Vec<ObjectId>,
    bytes: Vec<u8>,
}

impl BakedFilm {
    /// The numbers of a pose.
    pub const CHANNELS: usize = 6;

    /// `None` when there is no track, or there are too many.
    #[must_use]
    pub fn of(diagram: &Diagram) -> Option<Self> {
        let film = diagram.film();
        let objects: Vec<_> = film.tracks.iter().map(|track| track.object).collect();
        let channels = u16::try_from(objects.len() * Self::CHANNELS).ok()?;
        let codec = FloatCodec::new(channels, FloatCodec::FRAMES)?;
        Some(Self { bytes: codec.encode(&Self::values(diagram, &objects))?, objects })
    }

    /// The flat array: all the objects in the first picture, then in the second.
    #[must_use]
    pub fn values(diagram: &Diagram, objects: &[ObjectId]) -> Vec<f32> {
        let film = diagram.film();
        let pictures = (film.seconds * YuragiMotion::FILM_FRAMES).ceil() as usize + 1;
        let mut values = Vec::with_capacity(pictures * objects.len() * Self::CHANNELS);
        for picture in 0..pictures {
            let time = (picture as f32 / YuragiMotion::FILM_FRAMES).min(film.seconds);
            for object in objects {
                let size = diagram.shape(*object).map_or(Vec2::ZERO, |shape| shape.frame.size());
                let pose = film.pose(*object, time, size, diagram.animations());
                values.extend(pose.unwrap_or(Pose::STILL).numbers());
            }
        }
        values
    }

    #[must_use]
    pub fn objects(&self) -> &[ObjectId] {
        &self.objects
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// How an object is in some pictures. Only the chunks where they are are read.
    pub fn poses(
        &self,
        object: ObjectId,
        pictures: std::ops::Range<usize>,
    ) -> Result<Vec<Pose>, Failure> {
        let place = self.objects.iter().position(|one| *one == object);
        let first = place.ok_or(Failure::Unreadable)? * Self::CHANNELS;
        let reader = FloatReader::open(&self.bytes)?;
        let values = reader.read(pictures)?;
        let (poses, _) = values.as_chunks::<{ Self::CHANNELS }>();
        let own = poses.iter().skip(first / Self::CHANNELS).step_by(self.objects.len());
        Ok(own.map(|numbers| Pose::from(*numbers)).collect())
    }
}
