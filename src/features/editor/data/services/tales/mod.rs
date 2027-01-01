//! How servers, databases and frameworks work: some places, and what goes from
//! one to another.

mod data;
mod frameworks;
mod servers;
mod web;

use super::super::models::TaleKind;
use super::stories::{Figure, Line, Link, Mood, Scene, Token};

/// The name of a place. It is written in the language of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    Browser,
    Server,
    Client,
    Api,
    Database,
    Resolver,
    Root,
    Domains,
    Site,
    Balancer,
    Auth,
    Queue,
    Worker,
    Publisher,
    Topic,
    Mail,
    Phone,
    Records,
    App,
    Gateway,
    Users,
    Orders,
    Payments,
    Code,
    Image,
    Container,
    Near,
    Origin,
    AccountOne,
    AccountTwo,
    Main,
    Copy,
    Router,
    FirstPart,
    SecondPart,
    ThirdPart,
    User,
    Controller,
    Model,
    View,
    Header,
    List,
    Item,
    Footer,
    Stack,
    Loop,
    Timer,
    Tests,
    Build,
    Trial,
    Live,
    Log,
    Route,
    Object,
    Mapper,
    Table,
}

/// What goes from one place to another: its number, where it is, and what it
/// says. These words are the same in every language.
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
    // Five in a row need to be smaller.
    let is_row = tale.places.iter().all(|(_, [_, y])| *y == tale.places[0].1[1]);
    let wide = if is_row && tale.places.len() > 4 { 17.0 } else { 23.0 };
    let places = (0..).zip(tale.places).map(|(key, (label, place))| {
        let mood = moods.iter().find(|(one, _)| *one == key as usize).map(|(_, mood)| *mood);
        let token = Token::new(key, "", *place, [wide, 12.0]).tone(mood.unwrap_or_default());
        Token { label: Some(*label), ..token }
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
            [x + apart * 15.0, y + 11.0]
        };
        let size = [14.0, 8.0];
        Token { figure: Figure::Pill, ..Token::new(PACKETS + key, words, place, size) }.tone(*mood)
    });
    let links = tale.ways.iter().map(|(from, to)| Link { from: *from, to: *to, ..Link::default() });
    Scene { links: links.collect(), tokens: places.chain(going).collect(), line }
}
