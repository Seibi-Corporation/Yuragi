use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape as Drawing, Stroke, Vec2};

use super::super::super::super::data::services::{Figure, Link, Mood, STORY_SIZE, Scene, Token};
use super::super::names::tale_names::label_words;
use super::token_painter::Seen;
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiMotion, YuragiSwatchColors, YuragiTheme, YuragiTypography,
};

/// Paints one scene, or what is between it and the next one: each token goes
/// from one place to the other.
pub struct ScenePainter<'a> {
    pub painter: &'a Painter,
    pub room: Rect,
    /// What is behind, for what is written over a line.
    pub background: Color32,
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

    pub fn scale(&self) -> f32 {
        self.room.width() / STORY_SIZE[0]
    }

    fn frame(&self, token: &Token) -> Rect {
        let center = self.room.min + Vec2::from(token.place) * self.scale();
        Rect::from_center_size(center, Vec2::from(token.size) * self.scale())
    }

    fn colors(&self, tone: Mood) -> YuragiSwatchColors {
        let colors = tone.swatch().colors(YuragiTheme::current(self.painter.ctx()));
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
            drawn: next.label.map(|label| (label, [now.tone, next.tone], done)),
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
            drawn: token.label.map(|label| (label, [token.tone; 2], 1.0)),
        }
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
        let find = |key: u32| seen.iter().find(|one| one.key == key);
        let way = find(link.from).zip(find(link.to));
        let way = way.map(|(from, to)| to.frame.center() - from.frame.center());
        let is_steep = way.is_some_and(|way| way.y.abs() > way.x.abs());
        let frame =
            |key: u32| find(key).map(|one| if is_steep { one.column() } else { one.body() });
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
