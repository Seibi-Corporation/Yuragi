//! How servers, databases and frameworks work: some places, and what goes from
//! one to another.

mod data;
mod frameworks;
mod servers;
mod web;

use super::super::models::{Label, TaleKind};
use super::stories::{Figure, Line, Link, Mood, Scene, Token};

/// What goes from one place to another: its number, where it is, and what it
/// says. These words are the same in every language. What says nothing is a ball.
type Packet = (u32, usize, &'static str, Mood);

/// A moment: what is on its way, and which places stand out.
struct Act(&'static [Packet], &'static [(usize, Mood)]);

struct Tale {
    places: &'static [(Label, [f32; 2])],
    ways: &'static [(u32, u32)],
    /// One joined to several that are in a column.
    is_fan: bool,
    acts: &'static [Act],
}

const PACKETS: u32 = 100;

/// Every scene of a tale.
#[must_use]
pub fn tale(kind: TaleKind) -> Vec<Scene> {
    let tale = match kind {
        TaleKind::Http => &web::HTTP,
        TaleKind::Rest => &web::REST,
        TaleKind::Dns => &web::DNS,
        TaleKind::Tcp => &web::TCP,
        TaleKind::Tls => &web::TLS,
        TaleKind::Balancer => &servers::BALANCER,
        TaleKind::Socket => &web::SOCKET,
        TaleKind::Login => &web::LOGIN,
        TaleKind::Jobs => &servers::JOBS,
        TaleKind::Topics => &servers::TOPICS,
        TaleKind::Services => &servers::SERVICES,
        TaleKind::Containers => &servers::CONTAINERS,
        TaleKind::Copies => &servers::COPIES,
        TaleKind::Transaction => &data::TRANSACTION,
        TaleKind::Replicas => &data::REPLICAS,
        TaleKind::Shards => &data::SHARDS,
        TaleKind::Mvc => &frameworks::MVC,
        TaleKind::Components => &frameworks::COMPONENTS,
        TaleKind::Events => &frameworks::EVENTS,
        TaleKind::Release => &frameworks::RELEASE,
        TaleKind::Middleware => &frameworks::MIDDLEWARE,
        TaleKind::Mapper => &frameworks::MAPPER,
    };
    let scenes = (0..).zip(tale.acts).map(|(step, act)| scene(tale, act, Line::Tale(kind, step)));
    scenes.collect()
}

fn scene(tale: &Tale, Act(packets, moods): &Act, line: Line) -> Scene {
    // The fewer there are, the larger they are seen.
    let is_row = tale.places.iter().all(|(_, [_, y])| *y == tale.places[0].1[1]);
    let size = match tale.places.len() {
        2 | 3 if is_row => [28.0, 24.0],
        4 if is_row => [23.0, 19.0],
        5 if is_row => [18.0, 16.0],
        _ => [23.0, 16.0],
    };
    let under = size[1] / 2.0 + 4.0;
    let places = (0..).zip(tale.places).map(|(key, (label, place))| {
        let mood = moods.iter().find(|(one, _)| *one == key as usize).map(|(_, mood)| *mood);
        let token = Token::new(key, "", *place, size).tone(mood.unwrap_or_default());
        Token { label: Some(*label), figure: Figure::Picture, ..token }
    });
    let going = packets.iter().map(|(key, at, words, mood)| {
        let mates: Vec<_> = packets.iter().filter(|(_, other, ..)| other == at).collect();
        let turn = mates.iter().position(|(other, ..)| other == key).unwrap_or_default();
        let apart = turn as f32 - (mates.len() - 1) as f32 / 2.0;
        let [x, y] = tale.places[*at].1;
        // Under its place. In a column there is only room at its left.
        let is_column = tale.places.iter().filter(|(_, other)| other[0] == x).count() > 1;
        let place = if is_column && tale.is_fan {
            [x - 19.0, y + apart * 9.0]
        } else {
            [x + apart * 15.0, y + under]
        };
        let (figure, size) =
            if words.is_empty() { (Figure::Round, [6.0; 2]) } else { (Figure::Pill, [14.0, 7.0]) };
        Token { figure, ..Token::new(PACKETS + key, words, place, size) }.tone(*mood)
    });
    let links = tale.ways.iter().map(|(from, to)| Link { from: *from, to: *to, ..Link::default() });
    Scene { links: links.collect(), tokens: places.chain(going).collect(), line }
}
