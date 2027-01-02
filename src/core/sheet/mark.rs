use std::sync::Arc;

use egui::epaint::PaintCallback;
use egui::{Color32, Context, Id, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use kurbo::BezPath;

use crate::core::theme::YuragiWeight;

/// What fills a figure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ink {
    Flat(Color32),
    /// It goes from one color to another between two points.
    Fade {
        ends: [Pos2; 2],
        colors: [Color32; 2],
    },
    /// From a point to all the sides, more to the side that is longer.
    Round {
        middle: Pos2,
        reach: Vec2,
        colors: [Color32; 2],
    },
}

/// A figure with its curves. An inner line is a hole.
#[derive(Debug, Clone)]
pub struct Way {
    pub path: BezPath,
    pub fill: Option<Ink>,
    pub line: Option<Stroke>,
    /// The corners of its line are round.
    pub is_round: bool,
}

/// A letter, and where it starts in its line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Letter {
    pub sign: char,
    pub at: f32,
}

/// A line of words.
#[derive(Debug, Clone, PartialEq)]
pub struct Words {
    pub letters: Vec<Letter>,
    /// Where its first letter stands.
    pub start: Pos2,
    pub width: f32,
    pub size: f32,
    pub weight: YuragiWeight,
    pub color: Color32,
    /// How much it is turned, in radians, and around what.
    pub turn: (f32, Pos2),
}

/// Something that is made of points, as a photo.
#[derive(Debug, Clone)]
pub struct Patch {
    pub place: Rect,
    pub size: [usize; 2],
    pub pixels: Vec<Color32>,
}

#[derive(Debug, Clone)]
pub enum Mark {
    Way(Way),
    Words(Words),
    Patch(Patch),
}

/// Everything that is painted on a page, from the bottom to the top.
#[derive(Debug, Clone, Default)]
pub struct Sheet {
    /// What it is, for who cannot see it.
    pub name: String,
    pub size: Vec2,
    /// Each one with the part where it is seen, when it is not all the page.
    pub marks: Vec<(Option<Rect>, Mark)>,
    /// The places that take somewhere else when they are pressed.
    pub links: Vec<SheetLink>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SheetLink {
    pub place: Rect,
    /// What it is, for who cannot see it.
    pub name: String,
    pub goal: LinkGoal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkGoal {
    Web(String),
    /// Another sheet of the same file.
    Sheet(usize),
}

impl Words {
    #[must_use]
    pub fn text(&self) -> String {
        self.letters.iter().map(|letter| letter.sign).collect()
    }
}

impl Way {
    /// From now on the figures are painted with their curves, and not as
    /// triangles. No window can paint them so.
    pub fn use_in(ctx: &Context, is_used: bool) {
        ctx.data_mut(|data| data.insert_temp(Id::unique("yuragi_ways"), is_used));
    }

    #[must_use]
    pub fn is_used(ctx: &Context) -> bool {
        ctx.data(|data| data.get_temp(Id::unique("yuragi_ways"))).unwrap_or_default()
    }

    /// Leaves it in its place among the rest.
    pub fn paint(self, painter: &Painter) {
        let rect = self.bounds();
        painter.add(Shape::Callback(PaintCallback { rect, callback: Arc::new(self) }));
    }

    fn bounds(&self) -> Rect {
        let bounds = kurbo::Shape::bounding_box(&self.path);
        let corner = |x: f64, y: f64| Pos2::new(x as f32, y as f32);
        let bounds = Rect::from_min_max(corner(bounds.x0, bounds.y0), corner(bounds.x1, bounds.y1));
        bounds.expand(self.line.map_or(0.0, |line| line.width / 2.0))
    }

    /// The same one in another place.
    #[must_use]
    pub fn moved(&self, by: Vec2) -> Self {
        let mut way = self.clone();
        way.path.apply_affine(kurbo::Affine::translate((by.x.into(), by.y.into())));
        match &mut way.fill {
            Some(Ink::Fade { ends, .. }) => *ends = ends.map(|end| end + by),
            Some(Ink::Round { middle, .. }) => *middle += by,
            Some(Ink::Flat(_)) | None => {}
        }
        way
    }
}
