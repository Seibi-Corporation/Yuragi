use egui::{Color32, Pos2, Rect, Stroke as Line};
use krilla::Document;
use krilla::action::LinkAction;
use krilla::annotation::{Annotation, LinkAnnotation, Target};
use krilla::color::rgb;
use krilla::destination::XyzDestination;
use krilla::geom::{Path, PathBuilder, Point, Size, Transform};
use krilla::image::Image;
use krilla::metadata::Metadata;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{
    Fill, FillRule, LineJoin, LinearGradient, RadialGradient, SpreadMethod, Stop, Stroke,
};
use krilla::surface::Surface;
use krilla::tagging::{ContentTag, Node, Tag, TagGroup, TagTree};
use kurbo::{BezPath, PathEl};

use super::mark::{Ink, LinkGoal, Mark, Patch, Sheet, SheetLink, Way, Words};
use super::pdf_fonts::PdfFonts;
use crate::core::errors::Failure;
use crate::core::theme::{YuragiBrand, YuragiSizes};

/// Some sheets as a PDF, each one in a page of its size.
pub struct PdfSheet;

impl PdfSheet {
    /// `language` is the code of the one that its words have.
    pub fn write(sheets: &[Sheet], title: &str, language: &str) -> Result<Vec<u8>, Failure> {
        let mut fonts = PdfFonts::new(language);
        let mut file = Document::new();
        let mut tree = TagTree::new();
        for sheet in sheets {
            let size = sheet.size * YuragiSizes::PAPER_POINT;
            let page = PageSettings::from_wh(size.x, size.y).ok_or(Failure::ExportFailed)?;
            let mut page = file.start_page_with(page);
            let mut surface = page.surface();
            // Who hears it gets the name of the drawing and then its words.
            let drawn = surface.start_tagged(ContentTag::Other);
            let point = YuragiSizes::PAPER_POINT;
            surface.push_transform(&Transform::from_scale(point, point));
            for (clip, mark) in &sheet.marks {
                let is_cut = clip.and_then(whole).inspect(|path| {
                    surface.push_clip_path(path, &FillRule::NonZero);
                });
                match mark {
                    Mark::Way(way) => figure(&mut surface, way),
                    Mark::Words(line) => words(&mut surface, line, &mut fonts),
                    Mark::Patch(one) => patch(&mut surface, one),
                }
                if is_cut.is_some() {
                    surface.pop();
                }
            }
            surface.pop();
            surface.end_tagged();
            surface.finish();
            let links: Vec<_> = sheet
                .links
                .iter()
                .filter_map(|one| {
                    let link = LinkAnnotation::new(scaled(one.place)?, target(one, sheets.len())?);
                    let link = Annotation::new_link(link, Some(one.name.clone()));
                    Some(Node::from(page.add_tagged_annotation(link)))
                })
                .collect();
            page.finish();
            let name = Some(sheet.name.clone());
            tree.push(TagGroup::with_children(Tag::Figure(name), vec![Node::from(drawn)]));
            for link in links {
                tree.push(TagGroup::with_children(Tag::Link, vec![link]));
            }
        }
        file.set_tag_tree(tree);
        let about = Metadata::new().title(title.to_owned()).language(language.to_owned());
        file.set_metadata(about.creator(YuragiBrand::NAME.to_owned()));
        file.finish().map_err(|_| Failure::ExportFailed)
    }
}

fn scaled(rect: Rect) -> Option<krilla::geom::Rect> {
    let rect = rect * YuragiSizes::PAPER_POINT;
    krilla::geom::Rect::from_ltrb(rect.left(), rect.top(), rect.right(), rect.bottom())
}

/// Nothing when it goes to a sheet that is not in the file.
fn target(one: &SheetLink, sheets: usize) -> Option<Target> {
    Some(match &one.goal {
        LinkGoal::Web(address) => Target::Action(LinkAction::new(address.clone()).into()),
        LinkGoal::Sheet(index) if *index < sheets => {
            let top = Point::from_xy(0.0, 0.0);
            Target::Destination(XyzDestination::new(*index, top).into())
        }
        LinkGoal::Sheet(_) => return None,
    })
}

fn whole(rect: Rect) -> Option<Path> {
    let mut path = PathBuilder::new();
    path.push_rect(krilla::geom::Rect::from_ltrb(
        rect.left(),
        rect.top(),
        rect.right(),
        rect.bottom(),
    )?);
    path.finish()
}

fn figure(surface: &mut Surface<'_>, way: &Way) {
    let Some(path) = steps(&way.path) else { return };
    let fill = way.fill.map(|ink| {
        // Two lines one inside the other are a hole.
        let rule = FillRule::EvenOdd;
        match ink {
            Ink::Flat(color) => Fill { rule, ..flat(color) },
            Ink::Fade { ends: [from, to], colors } => {
                let fade = LinearGradient {
                    x1: from.x,
                    y1: from.y,
                    x2: to.x,
                    y2: to.y,
                    transform: Transform::default(),
                    spread_method: SpreadMethod::Pad,
                    stops: stops(colors),
                    anti_alias: true,
                };
                Fill { paint: fade.into(), opacity: NormalizedF32::ONE, rule }
            }
            Ink::Round { middle, reach, colors } => {
                let fade = RadialGradient {
                    fx: 0.0,
                    fy: 0.0,
                    fr: 0.0,
                    cx: 0.0,
                    cy: 0.0,
                    cr: 1.0,
                    transform: Transform::from_row(reach.x, 0.0, 0.0, reach.y, middle.x, middle.y),
                    spread_method: SpreadMethod::Pad,
                    stops: stops(colors),
                    anti_alias: true,
                };
                Fill { paint: fade.into(), opacity: NormalizedF32::ONE, rule }
            }
        }
    });
    if fill.is_none() && way.line.is_none() {
        return;
    }
    surface.set_fill(fill);
    surface.set_stroke(way.line.map(|line| stroke(line, way.is_round)));
    surface.draw_path(&path);
}

fn stops(colors: [Color32; 2]) -> Vec<Stop> {
    let places = [NormalizedF32::ZERO, NormalizedF32::ONE];
    let stop = |(offset, color): (NormalizedF32, Color32)| Stop {
        offset,
        color: ink_of(color).into(),
        opacity: solid(color),
    };
    places.into_iter().zip(colors).map(stop).collect()
}

fn stroke(line: Line, is_round: bool) -> Stroke {
    Stroke {
        paint: ink_of(line.color).into(),
        width: line.width,
        opacity: solid(line.color),
        line_join: if is_round { LineJoin::Round } else { LineJoin::Miter },
        ..Stroke::default()
    }
}

fn flat(color: Color32) -> Fill {
    Fill { paint: ink_of(color).into(), opacity: solid(color), rule: FillRule::NonZero }
}

fn ink_of(color: Color32) -> rgb::Color {
    let [red, green, blue, _] = color.to_srgba_unmultiplied();
    rgb::Color::new(red, green, blue)
}

fn solid(color: Color32) -> NormalizedF32 {
    NormalizedF32::new(f32::from(color.a()) / f32::from(u8::MAX)).unwrap_or(NormalizedF32::ONE)
}

fn words(surface: &mut Surface<'_>, line: &Words, fonts: &mut PdfFonts) {
    let (angle, around): (f32, Pos2) = line.turn;
    surface.push_transform(&Transform::from_rotate_at(angle.to_degrees(), around.x, around.y));
    surface.set_stroke(None);
    surface.set_fill(Some(flat(line.color)));
    for run in fonts.runs(line) {
        let start = Point::from_xy(line.start.x + run.at, line.start.y);
        surface.draw_glyphs(start, &run.glyphs, run.font.clone(), &run.text, line.size, false);
    }
    surface.pop();
}

fn patch(surface: &mut Surface<'_>, patch: &Patch) {
    let Some(size) = Size::from_wh(patch.place.width(), patch.place.height()) else { return };
    let pixels = patch.pixels.iter().flat_map(Color32::to_srgba_unmultiplied).collect();
    let [wide, tall] = patch.size.map(|side| u32::try_from(side).unwrap_or(u32::MAX));
    surface.push_transform(&Transform::from_translate(patch.place.min.x, patch.place.min.y));
    surface.draw_image(Image::from_rgba8(pixels, wide, tall), size);
    surface.pop();
}

fn steps(path: &BezPath) -> Option<Path> {
    let mut made = PathBuilder::new();
    let place = |at: kurbo::Point| (at.x as f32, at.y as f32);
    for step in path.elements() {
        match *step {
            PathEl::MoveTo(to) => {
                let (x, y) = place(to);
                made.move_to(x, y);
            }
            PathEl::LineTo(to) => {
                let (x, y) = place(to);
                made.line_to(x, y);
            }
            PathEl::QuadTo(by, to) => {
                let ((bx, by), (x, y)) = (place(by), place(to));
                made.quad_to(bx, by, x, y);
            }
            PathEl::CurveTo(from, by, to) => {
                let ((fx, fy), (bx, by), (x, y)) = (place(from), place(by), place(to));
                made.cubic_to(fx, fy, bx, by, x, y);
            }
            PathEl::ClosePath => made.close(),
        }
    }
    made.finish()
}
