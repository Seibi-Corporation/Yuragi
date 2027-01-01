use egui::{Rect, Vec2, vec2};
use usvg::{Fill, Opacity, Paint, RadialGradient, Stop, Transform};

use super::super::super::models::Fade;

/// A color, or the one in the middle of several.
pub fn color(paint: &Paint, opacity: f32) -> [u8; 4] {
    let stops = match paint {
        Paint::Color(color) => return solid(*color, opacity),
        Paint::LinearGradient(gradient) => gradient.stops(),
        Paint::RadialGradient(gradient) => gradient.stops(),
        Paint::Pattern(_) => &[],
    };
    let middle = stops.get(stops.len() / 2);
    middle.map_or_else(
        || solid(usvg::Color::black(), opacity),
        |stop| solid(stop.color(), stop.opacity().get() * opacity),
    )
}

/// A fill that goes from one color to another, in a frame of the drawing. The
/// colors are the ones at the corners, so what is between two is not lost.
pub fn fade(fill: &Fill, transform: Transform, frame: Rect) -> Option<([u8; 4], Fade)> {
    let gradient = match fill.paint() {
        Paint::LinearGradient(gradient) => gradient,
        Paint::RadialGradient(gradient) => return round(gradient, fill, transform, frame),
        _ => return None,
    };
    // How far along the gradient a place of the frame is, where it was made.
    let back = transform.pre_concat(gradient.transform()).invert()?;
    let start = vec2(gradient.x1(), gradient.y1());
    let way = vec2(gradient.x2(), gradient.y2()) - start;
    let long = way.length_sq();
    if long <= f32::EPSILON {
        return None;
    }
    let done = |at: Vec2| {
        let at = frame.min + at * frame.size();
        let mut at = usvg::tiny_skia_path::Point::from_xy(at.x, at.y);
        back.map_point(&mut at);
        (vec2(at.x, at.y) - start).dot(way) / long
    };
    let way = vec2(done(Vec2::RIGHT), done(Vec2::DOWN)) - Vec2::splat(done(Vec2::ZERO));
    let angled = Fade { to: [0; 4], degrees: way.angle().to_degrees(), round: None };
    let [from, to] = angled.ends().map(|end| at(gradient.stops(), done(end), fill.opacity()));
    Some((from?, Fade { to: to?, ..angled }))
}

/// From its middle to the corners of the frame.
fn round(
    gradient: &RadialGradient,
    fill: &Fill,
    transform: Transform,
    frame: Rect,
) -> Option<([u8; 4], Fade)> {
    let whole = transform.pre_concat(gradient.transform());
    let back = whole.invert()?;
    let mut middle = usvg::tiny_skia_path::Point::from_xy(gradient.cx(), gradient.cy());
    whole.map_point(&mut middle);
    let middle = (vec2(middle.x, middle.y) - frame.min.to_vec2()) / frame.size();
    // A middle that is out of the figure gives the one of its edge.
    let middle = middle.clamp(Vec2::ZERO, Vec2::splat(1.0));
    let done = |at: Vec2| {
        let at = frame.min + at * frame.size();
        let mut at = usvg::tiny_skia_path::Point::from_xy(at.x, at.y);
        back.map_point(&mut at);
        vec2(at.x - gradient.cx(), at.y - gradient.cy()).length() / gradient.r().get()
    };
    let far = |at: f32| if at < 0.5 { 1.0 } else { 0.0 };
    let corner = vec2(far(middle.x), far(middle.y));
    let [from, to] =
        [middle, corner].map(|place| at(gradient.stops(), done(place), fill.opacity()));
    Some((from?, Fade { to: to?, degrees: 0.0, round: Some(middle.into()) }))
}

/// The color at some point of the way.
fn at(stops: &[Stop], done: f32, opacity: Opacity) -> Option<[u8; 4]> {
    let after = stops.iter().position(|stop| stop.offset().get() >= done);
    let after = after.unwrap_or(stops.len().checked_sub(1)?);
    let (one, two) = (stops.get(after.saturating_sub(1))?, stops.get(after)?);
    let [from, to] = [one, two].map(|stop| {
        let solid = stop.opacity().get() * opacity.get();
        (stop.offset().get(), self::solid(stop.color(), solid))
    });
    let room = (to.0 - from.0).max(f32::EPSILON);
    let along = ((done - from.0) / room).clamp(0.0, 1.0);
    let mix = |part: usize| egui::lerp(f32::from(from.1[part])..=f32::from(to.1[part]), along);
    Some([0, 1, 2, 3].map(|part| mix(part).round() as u8))
}

fn solid(color: usvg::Color, opacity: f32) -> [u8; 4] {
    [color.red, color.green, color.blue, Opacity::new_clamped(opacity).to_u8()]
}
