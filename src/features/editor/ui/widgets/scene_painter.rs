use egui::{
    Align2, Color32, FontId, Galley, Painter, Pos2, Rect, Shape as Drawing, Stroke, StrokeKind,
    Vec2,
};

use super::super::super::data::services::{Figure, Link, Mood, STORY_SIZE, Scene, Token};
use super::tale_names::label_words;
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSwatch, YuragiSwatchColors,
    YuragiTheme, YuragiTypography,
};

/// Paints one scene, or what is between it and the next one: each token goes
/// from one place to the other.
pub struct ScenePainter<'a> {
    pub painter: &'a Painter,
    pub room: Rect,
    /// What is behind, for what is written over a line.
    pub background: Color32,
}

/// A token at a moment.
struct Seen {
    key: u32,
    frame: Rect,
    figure: Figure,
    words: String,
    colors: YuragiSwatchColors,
    opacity: f32,
}

impl ScenePainter<'_> {
    pub fn paint(&self, scenes: &[Scene], index: usize, part: f32) {
        let Some(now) = scenes.get(index) else { return };
        let next = scenes.get(index + 1).filter(|_| part > 0.0).unwrap_or(now);
        let done = YuragiCurve::EASE_IN_OUT.at((part / YuragiMotion::STORY_MOVES).min(1.0));
        let mut seen: Vec<_> = now
            .tokens
            .iter()
            .map(|token| self.between(token, find(next, token.key), done))
            .collect();
        let new = next.tokens.iter().filter(|token| find(now, token.key).is_none());
        seen.extend(new.map(|token| self.alone(token, done)));
        // The places are behind what goes in them.
        seen.sort_by_key(|one| one.figure != Figure::Frame);
        self.links(now, next, done, &seen);
        for one in &seen {
            self.token(one);
        }
    }

    /// A name of the app goes in its language.
    fn said(&self, token: &Token) -> String {
        token.label.map_or_else(
            || token.words.clone(),
            |label| label_words(label, YuragiTexts::of(self.painter.ctx())).to_owned(),
        )
    }

    fn scale(&self) -> f32 {
        self.room.width() / STORY_SIZE[0]
    }

    fn frame(&self, token: &Token) -> Rect {
        let center = self.room.min + Vec2::from(token.place) * self.scale();
        Rect::from_center_size(center, Vec2::from(token.size) * self.scale())
    }

    fn colors(&self, tone: Mood) -> YuragiSwatchColors {
        let swatch = match tone {
            Mood::Rest | Mood::Faint => YuragiSwatch::Paper,
            Mood::Look => YuragiSwatch::Amber,
            Mood::Move => YuragiSwatch::Vermilion,
            Mood::Done => YuragiSwatch::Green,
            Mood::Pick => YuragiSwatch::Blue,
        };
        let colors = swatch.colors(YuragiTheme::current(self.painter.ctx()));
        if tone != Mood::Faint {
            return colors;
        }
        let quiet = YuragiColors::of(self.painter.ctx());
        YuragiSwatchColors {
            fill: self.background,
            outline: quiet.divider,
            text: quiet.muted,
            ..colors
        }
    }

    fn between(&self, now: &Token, next: Option<&Token>, done: f32) -> Seen {
        let Some(next) = next else { return self.alone(now, 1.0 - done) };
        let [was, will] = [self.colors(now.tone), self.colors(next.tone)];
        let mix = |from: Color32, to: Color32| from.lerp_to_gamma(to, done);
        let words = self.said(if done < 0.5 { now } else { next });
        Seen {
            key: now.key,
            frame: self.frame(now).lerp_towards(&self.frame(next), done),
            figure: next.figure,
            words,
            colors: YuragiSwatchColors {
                fill: mix(was.fill, will.fill),
                outline: mix(was.outline, will.outline),
                text: mix(was.text, will.text),
                ..will
            },
            opacity: 1.0,
        }
    }

    /// One that comes or goes: it grows from its middle.
    fn alone(&self, token: &Token, done: f32) -> Seen {
        let grown = f32::midpoint(1.0, done);
        Seen {
            key: token.key,
            frame: self.frame(token).scale_from_center(grown),
            figure: token.figure,
            words: self.said(token),
            colors: self.colors(token.tone),
            opacity: done,
        }
    }

    fn token(&self, one: &Seen) {
        let mut painter = self.painter.clone();
        painter.multiply_opacity(one.opacity);
        let scale = self.scale();
        let line = Stroke::new((scale / 2.0).clamp(1.0, 2.0), one.colors.outline);
        let radius = YuragiRadius::CONTROL.min(scale * 2.0);
        match one.figure {
            Figure::Box => {
                painter.rect(one.frame, radius, one.colors.fill, line, StrokeKind::Inside);
            }
            Figure::Round => {
                let radius = one.frame.size().min_elem() / 2.0;
                painter.circle(one.frame.center(), radius, one.colors.fill, line);
            }
            Figure::Frame => {
                painter.rect_stroke(one.frame, radius, line, StrokeKind::Inside);
            }
            Figure::Pill => {
                let radius = one.frame.height() / 2.0;
                painter.rect(one.frame, radius, one.colors.fill, line, StrokeKind::Inside);
            }
            Figure::Words => {}
        }
        self.words(&painter, one);
    }

    fn words(&self, painter: &Painter, one: &Seen) {
        if one.words.is_empty() {
            return;
        }
        let scale = self.scale();
        let [wide, tall] = YuragiCanvas::TOKEN_WORDS;
        let room = one.frame.size() * Vec2::new(wide, tall);
        let most = room.y.min(YuragiCanvas::TOKEN_TALL * scale).round();
        let lay_out = |words: &str, size: f32| {
            let font = FontId { size, ..YuragiTypography::LABEL.font() };
            painter.layout_no_wrap(words.to_owned(), font, one.colors.text)
        };
        let fit = |words: &str| {
            let galley = lay_out(words, most);
            let part = (room / galley.size()).min_elem().min(1.0);
            if part < 1.0 { lay_out(words, (most * part).floor().max(1.0)) } else { galley }
        };
        if most < YuragiCanvas::TEXT_VISIBLE {
            return;
        }
        let mut galley = fit(&one.words);
        // Two lines, when that makes the words larger.
        if let Some((first, rest)) = one.words.rsplit_once(' ') {
            let two = fit(&[first, rest].join("\n"));
            let size = |galley: &Galley| {
                galley.job.sections.first().map_or(0.0, |one| one.format.font_id.size)
            };
            if size(&two) > size(&galley) {
                galley = two;
            }
        }
        let corner = Align2::CENTER_CENTER.anchor_size(one.frame.center(), galley.size()).min;
        painter.galley(corner, galley, one.colors.text);
    }

    fn links(&self, now: &Scene, next: &Scene, done: f32, seen: &[Seen]) {
        let same = |link: &Link, scene: &Scene| {
            scene.links.iter().find(|one| (one.from, one.to) == (link.from, link.to)).copied()
        };
        let is_new = |link: &&Link| same(link, now).is_none();
        // An arrow that points somewhere else turns to it.
        let turned = |link: &Link| {
            let mut new = next.links.iter().filter(is_new);
            new.find(|one| one.has_head && link.has_head && one.from == link.from).copied()
        };
        let mut used = Vec::new();
        for link in &now.links {
            if let Some(will) = same(link, next) {
                self.link(if done < 0.5 { link } else { &will }, 1.0, seen, None);
            } else if let Some(will) = turned(link).filter(|will| !used.contains(will)) {
                used.push(will);
                self.link(link, 1.0, seen, Some((will.to, done)));
            } else {
                self.link(link, 1.0 - done, seen, None);
            }
        }
        for link in next.links.iter().filter(is_new).filter(|link| !used.contains(link)) {
            self.link(link, done, seen, None);
        }
    }

    /// `turns` is where its end goes, and how far it is.
    fn link(&self, link: &Link, opacity: f32, seen: &[Seen], turns: Option<(u32, f32)>) {
        let frame = |key: u32| seen.iter().find(|one| one.key == key).map(|one| one.frame);
        let (Some(from), Some(to)) = (frame(link.from), frame(link.to)) else { return };
        let to = match turns.and_then(|(to, done)| Some((frame(to)?, done))) {
            Some((will, done)) => to.lerp_towards(&will, done),
            None => to,
        };
        let mut painter = self.painter.clone();
        painter.multiply_opacity(opacity);
        let scale = self.scale();
        let color = match link.tone {
            Mood::Rest => YuragiColors::of(painter.ctx()).muted,
            tone => self.colors(tone).outline,
        };
        let wide = if link.tone == Mood::Rest { 1.0 } else { 2.0 };
        let line = Stroke::new((scale / 2.0).clamp(1.0, 2.0) * wide, color);
        let ends = [edge(from, to.center()), edge(to, from.center())];
        painter.line_segment(ends, line);
        if link.has_head {
            let way = (ends[1] - ends[0]).normalized();
            let long = (YuragiCanvas::STORY_HEAD * scale).max(2.0);
            let side = way.rot90() * long / 2.0;
            let back = ends[1] - way * long;
            let head = vec![ends[1], back + side, back - side];
            painter.add(Drawing::convex_polygon(head, color, Stroke::NONE));
        }
        let size = (YuragiCanvas::TOKEN_TALL * scale).round();
        if link.cost > 0 && size >= YuragiCanvas::TEXT_VISIBLE {
            let font = FontId { size, ..YuragiTypography::LABEL.font() };
            let text = YuragiColors::of(painter.ctx()).text;
            let galley = painter.layout_no_wrap(link.cost.to_string(), font, text);
            let place = ends[0].lerp(ends[1], 0.5);
            let band = Align2::CENTER_CENTER.anchor_size(place, galley.size());
            painter.rect_filled(band.expand(scale / 2.0), 0.0, self.background);
            painter.galley(band.min, galley, text);
        }
    }
}

fn find(scene: &Scene, key: u32) -> Option<&Token> {
    scene.tokens.iter().find(|token| token.key == key)
}

/// Where a line to somewhere leaves a frame.
fn edge(frame: Rect, to: Pos2) -> Pos2 {
    let way = to - frame.center();
    let half = frame.size() / 2.0;
    let reach = |way: f32, half: f32| if way == 0.0 { f32::INFINITY } else { half / way.abs() };
    let part = reach(way.x, half.x).min(reach(way.y, half.y)).min(1.0);
    frame.center() + way * part
}
