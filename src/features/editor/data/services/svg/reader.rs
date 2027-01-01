use egui::{Rect, Vec2, vec2};
use kurbo::{BezPath, Point};
use usvg::roxmltree::{Document, ParsingOptions};
use usvg::tiny_skia_path::PathSegment;
use usvg::{Error, ImageHrefResolver, ImageKind, Node, Options, Resolvers, Transform, Tree};

use super::super::super::models::{Contour, Diagram, Paint, Shape, ShapeKind};
use super::super::{DrawingMaker, PictureReader};
use super::colors::{color, fade};
use super::fonts::FONTS;
use super::guard::is_safe;
use crate::core::constants::FileNames;
use crate::core::errors::Failure;
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

/// Why the code of a drawing is not understood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvgProblem {
    /// Something is not closed, or is not in its place, in this line.
    Line(u32),
    /// It does not say how large it is.
    NoSize,
    /// It has nothing that is seen.
    Empty,
    TooMuch,
}

/// Brings an SVG as parts that can be moved one by one.
pub struct SvgReader;

impl SvgReader {
    /// What was copied is the code of a drawing.
    #[must_use]
    pub fn is_svg(text: &str) -> bool {
        let text = text.trim_start();
        text.starts_with('<') && text.split('<').any(|tag| tag.starts_with(FileNames::SVG_TAG))
    }

    /// Its parts as large as they say, and how wide and tall it is.
    pub fn parts(text: &str) -> Result<(Vec<Shape>, Vec2), SvgProblem> {
        // A drawing never opens other files of the computer.
        let images = ImageHrefResolver {
            resolve_data: ImageHrefResolver::default_data_resolver(),
            resolve_string: Box::new(|_, _, _| None),
        };
        let options = Options::default();
        let resolvers = Resolvers { image_href: images, font: &*FONTS };
        let wrong = |error: Error| match error {
            Error::ParsingFailed(error) => SvgProblem::Line(error.pos().row),
            _ => SvgProblem::NoSize,
        };
        let way = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
        let document = Document::parse_with_options(text, way);
        let document = document.map_err(|error| wrong(Error::ParsingFailed(error)))?;
        if !is_safe(&document) {
            return Err(SvgProblem::TooMuch);
        }
        let tree = Tree::from_xmltree(&document, &options, &resolvers).map_err(wrong)?;
        let mut parts = Vec::new();
        collect(tree.root().children(), "", &mut parts);
        match parts.len() {
            0 => Err(SvgProblem::Empty),
            count if count > YuragiCanvas::SVG_PARTS => Err(SvgProblem::TooMuch),
            _ => Ok((parts, vec2(tree.size().width(), tree.size().height()))),
        }
    }

    /// As a picture that is brought: neither very small nor very large.
    pub fn read(text: &str) -> Result<Diagram, Failure> {
        let (parts, _) = Self::parts(text).map_err(|_| Failure::NotPicture)?;
        let bounds = parts.iter().map(|part| part.frame).reduce(Rect::union);
        let largest = bounds.map_or(1.0, |bounds| bounds.size().max_elem().max(1.0));
        // A small icon grows, and a large poster shrinks.
        let scale = (YuragiCanvas::PICTURE / largest).min(YuragiCanvas::SVG_GROWS);
        let mut diagram = Diagram::default();
        for mut part in parts {
            part.frame = Rect::from_min_max(
                (part.frame.min.to_vec2() * scale).to_pos2(),
                (part.frame.max.to_vec2() * scale).to_pos2(),
            );
            if let Some(drawing) = &part.drawing
                && let Some(paint) = drawing.paint()
            {
                let paint = Paint { width: paint.width * scale, ..paint };
                part.drawing = Some(drawing.painted(Some(paint)));
            }
            diagram.copy_of(&part);
        }
        Ok(diagram)
    }
}

/// `name` is the one of the group where they are.
fn collect(nodes: &[Node], name: &str, parts: &mut Vec<Shape>) {
    for node in nodes {
        let own = if node.id().is_empty() { name } else { node.id() };
        let part = match node {
            Node::Group(group) => {
                collect(group.children(), own, parts);
                None
            }
            Node::Path(path) if path.is_visible() => drawing(path),
            // The letters are figures too, with the fonts that the app brings.
            Node::Text(text) => {
                collect(text.flattened().children(), own, parts);
                None
            }
            Node::Image(image) if image.is_visible() => photo(image),
            _ => None,
        };
        parts.extend(part.map(|part| Shape { name: own.to_owned(), ..part }));
    }
}

fn drawing(node: &usvg::Path) -> Option<Shape> {
    let transform = node.abs_transform();
    let contours = DrawingMaker::from_path(&placed(node.data(), transform));
    let fill = node.fill().map(|fill| color(fill.paint(), fill.opacity().get()));
    let line = node.stroke().map(|stroke| color(stroke.paint(), stroke.opacity().get()));
    let grows = (transform.sx * transform.sy - transform.kx * transform.ky).abs().sqrt();
    let width = node.stroke().map_or(0.0, |stroke| stroke.width().get() * grows);
    // Here only what is closed is filled, and there anything is.
    let contours: Vec<_> = contours
        .into_iter()
        .map(|one| Contour {
            is_closed: one.is_closed || (fill.is_some() && line.is_none()),
            ..one
        })
        .collect();
    let (drawing, frame) = DrawingMaker::fit(&contours, None)?;
    let faded = node.fill().and_then(|fill| fade(fill, transform, frame));
    let (fill, fade) = faded.map_or((fill, None), |(from, fade)| (Some(from), Some(fade)));
    let drawing = drawing.painted(Some(Paint { fill, fade, line, width, ..Paint::default() }));
    let mut shape = Shape::sample(ShapeKind::Drawing, frame, YuragiSwatch::default());
    shape.drawing = Some(drawing);
    Some(shape)
}

fn photo(node: &usvg::Image) -> Option<Shape> {
    let (ImageKind::JPEG(bytes)
    | ImageKind::PNG(bytes)
    | ImageKind::GIF(bytes)
    | ImageKind::WEBP(bytes)) = node.kind()
    else {
        return None;
    };
    let picture = PictureReader::read(bytes.to_vec()).ok()?;
    let place = node.abs_bounding_box();
    let frame =
        Rect::from_min_size(egui::pos2(place.x(), place.y()), vec2(place.width(), place.height()));
    let mut shape = Shape::sample(ShapeKind::Picture, frame, YuragiSwatch::default());
    shape.picture = Some(picture);
    Some(shape)
}

fn placed(path: &usvg::tiny_skia_path::Path, transform: Transform) -> BezPath {
    let place = |mut at: usvg::tiny_skia_path::Point| {
        transform.map_point(&mut at);
        Point::new(at.x.into(), at.y.into())
    };
    let mut placed = BezPath::new();
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(to) => placed.move_to(place(to)),
            PathSegment::LineTo(to) => placed.line_to(place(to)),
            PathSegment::QuadTo(middle, to) => placed.quad_to(place(middle), place(to)),
            PathSegment::CubicTo(leave, arrive, to) => {
                placed.curve_to(place(leave), place(arrive), place(to));
            }
            PathSegment::Close => placed.close_path(),
        }
    }
    placed
}
