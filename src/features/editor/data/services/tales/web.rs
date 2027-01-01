//! Web and APIs.

use super::super::super::models::Label;
use super::super::stories::Mood::{Done, Faint, Look, Move, Pick};
use super::{Act, Tale};

pub static HTTP: Tale = Tale {
    places: &[(Label::Browser, [14.0, 24.0]), (Label::Server, [86.0, 24.0])],
    ways: &[(0, 1)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 0, "GET /", Pick)], &[(0, Look)]),
        Act(&[(0, 1, "GET /", Move)], &[]),
        Act(&[(0, 1, "GET /", Done)], &[(1, Look)]),
        Act(&[(1, 1, "200", Done)], &[(1, Done)]),
        Act(&[(1, 0, "200", Done)], &[(0, Done)]),
    ],
};

pub static REST: Tale = Tale {
    places: &[
        (Label::Client, [14.0, 24.0]),
        (Label::Api, [50.0, 24.0]),
        (Label::Database, [86.0, 24.0]),
    ],
    ways: &[(0, 1), (1, 2)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "POST", Move)], &[(1, Look)]),
        Act(&[(0, 2, "INSERT", Move)], &[(2, Look)]),
        Act(&[(0, 0, "201", Done)], &[(0, Done)]),
        Act(&[(1, 1, "GET", Move)], &[(1, Look)]),
        Act(&[(1, 0, "200", Done)], &[(0, Done)]),
        Act(&[(2, 1, "PUT", Move)], &[(1, Look)]),
        Act(&[(3, 1, "DELETE", Move)], &[(1, Look)]),
        Act(&[(4, 1, "GET", Move)], &[(1, Look)]),
        Act(&[(4, 0, "404", Move)], &[]),
    ],
};

pub static DNS: Tale = Tale {
    places: &[
        (Label::Browser, [12.0, 26.0]),
        (Label::Resolver, [46.0, 26.0]),
        (Label::Root, [86.0, 8.0]),
        (Label::Domains, [86.0, 26.0]),
        (Label::Site, [86.0, 44.0]),
    ],
    ways: &[(0, 1), (1, 2), (1, 3), (1, 4)],
    is_fan: true,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "www", Move)], &[(1, Look)]),
        Act(&[(0, 2, "www", Move)], &[(2, Look)]),
        Act(&[(0, 3, "www", Move)], &[(3, Look)]),
        Act(&[(0, 4, "www", Move)], &[(4, Look)]),
        Act(&[(0, 1, "IP", Done)], &[(1, Done)]),
        Act(&[(0, 0, "IP", Done)], &[(0, Done)]),
    ],
};

pub static TCP: Tale = Tale {
    places: &[(Label::Client, [14.0, 24.0]), (Label::Server, [86.0, 24.0])],
    ways: &[(0, 1)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "SYN", Move)], &[]),
        Act(&[(0, 0, "SYN ACK", Move)], &[]),
        Act(&[(0, 1, "ACK", Done)], &[(0, Done), (1, Done)]),
        Act(&[(1, 1, "DATA", Move)], &[]),
        Act(&[(1, 0, "ACK", Done)], &[]),
        Act(&[(2, 0, "DATA", Faint)], &[]),
        Act(&[(2, 1, "DATA", Move)], &[]),
        Act(&[(2, 0, "ACK", Done)], &[(0, Done), (1, Done)]),
    ],
};

pub static TLS: Tale = Tale {
    places: &[(Label::Browser, [14.0, 24.0]), (Label::Server, [86.0, 24.0])],
    ways: &[(0, 1)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "TLS", Move)], &[]),
        Act(&[(1, 0, "CERT", Pick)], &[(1, Look)]),
        Act(&[(1, 0, "CERT", Done)], &[(0, Look)]),
        Act(&[(2, 1, "KEY", Pick)], &[]),
        Act(&[(3, 1, "***", Done)], &[(0, Done), (1, Done)]),
    ],
};

pub static SOCKET: Tale = Tale {
    places: &[(Label::Browser, [14.0, 24.0]), (Label::Server, [86.0, 24.0])],
    ways: &[(0, 1)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "GET", Move)], &[]),
        Act(&[(0, 0, "101", Done)], &[(0, Done), (1, Done)]),
        Act(&[(1, 1, "...", Move)], &[(0, Done), (1, Done)]),
        Act(&[(1, 1, "...", Done), (2, 0, "!", Move)], &[(0, Done), (1, Done)]),
        Act(&[(3, 0, "!!", Move)], &[(0, Done), (1, Done)]),
    ],
};

pub static LOGIN: Tale = Tale {
    places: &[(Label::App, [14.0, 24.0]), (Label::Auth, [50.0, 24.0]), (Label::Api, [86.0, 24.0])],
    ways: &[(0, 1), (0, 2)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "***", Move)], &[(1, Look)]),
        Act(&[(1, 1, "TOKEN", Pick)], &[(1, Done)]),
        Act(&[(1, 0, "TOKEN", Pick)], &[]),
        Act(&[(1, 2, "TOKEN", Move)], &[(2, Look)]),
        Act(&[(1, 2, "TOKEN", Done)], &[(2, Done)]),
        Act(&[(2, 0, "200", Done)], &[(0, Done)]),
        Act(&[(3, 0, "401", Move)], &[]),
    ],
};
