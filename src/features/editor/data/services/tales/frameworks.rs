//! Frameworks.

use super::super::super::models::Label;
use super::super::stories::Mood::{Done, Faint, Look, Move, Pick, Rest};
use super::{Act, Tale};

pub static MVC: Tale = Tale {
    places: &[
        (Label::User, [16.0, 10.0]),
        (Label::Controller, [82.0, 10.0]),
        (Label::Model, [82.0, 38.0]),
        (Label::View, [16.0, 38.0]),
    ],
    ways: &[(0, 1), (1, 2), (2, 3), (3, 0)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "+1", Move)], &[(1, Look)]),
        Act(&[(0, 2, "+1", Move)], &[(2, Look)]),
        Act(&[(0, 3, "2", Move)], &[(2, Done), (3, Look)]),
        Act(&[(0, 0, "2", Done)], &[(3, Done)]),
    ],
};

pub static COMPONENTS: Tale = Tale {
    places: &[
        (Label::App, [50.0, 8.0]),
        (Label::Header, [18.0, 26.0]),
        (Label::List, [50.0, 26.0]),
        (Label::Footer, [82.0, 26.0]),
        (Label::Item, [34.0, 44.0]),
        (Label::Item, [66.0, 44.0]),
    ],
    ways: &[(0, 1), (0, 2), (0, 3), (2, 4), (2, 5)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 5, "+1", Move)], &[(5, Look)]),
        Act(&[], &[(0, Look), (1, Look), (2, Look), (3, Look), (4, Look), (5, Move)]),
        Act(&[], &[(0, Faint), (1, Faint), (2, Faint), (3, Faint), (4, Faint), (5, Move)]),
        Act(&[], &[(5, Done)]),
    ],
};

pub static EVENTS: Tale = Tale {
    places: &[
        (Label::Stack, [16.0, 10.0]),
        (Label::Loop, [50.0, 10.0]),
        (Label::Queue, [84.0, 10.0]),
        (Label::Timer, [84.0, 38.0]),
    ],
    ways: &[(0, 1), (1, 2), (2, 3), (0, 3)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 0, "A", Move)], &[(0, Look)]),
        Act(&[(0, 0, "A", Rest), (1, 3, "B", Move)], &[(3, Look)]),
        Act(&[(1, 3, "B", Rest), (2, 0, "C", Move)], &[(0, Look)]),
        Act(&[(1, 2, "B", Pick), (2, 0, "C", Rest)], &[(2, Look)]),
        Act(&[(1, 2, "B", Pick)], &[(1, Look)]),
        Act(&[(1, 0, "B", Done)], &[(0, Done)]),
    ],
};

pub static RELEASE: Tale = Tale {
    places: &[
        (Label::Code, [10.0, 24.0]),
        (Label::Tests, [30.0, 24.0]),
        (Label::Build, [50.0, 24.0]),
        (Label::Trial, [70.0, 24.0]),
        (Label::Live, [90.0, 24.0]),
    ],
    ways: &[(0, 1), (1, 2), (2, 3), (3, 4)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "v2", Move)], &[(1, Look)]),
        Act(&[(0, 0, "v2", Faint)], &[(1, Move)]),
        Act(&[(0, 1, "v2", Done)], &[(1, Done)]),
        Act(&[(0, 2, "v2", Move)], &[(1, Done), (2, Look)]),
        Act(&[(0, 3, "v2", Move)], &[(1, Done), (2, Done), (3, Look)]),
        Act(&[(0, 4, "v2", Done)], &[(1, Done), (2, Done), (3, Done), (4, Done)]),
    ],
};

pub static MIDDLEWARE: Tale = Tale {
    places: &[
        (Label::Client, [12.0, 24.0]),
        (Label::Log, [37.0, 24.0]),
        (Label::Auth, [62.0, 24.0]),
        (Label::Route, [87.0, 24.0]),
    ],
    ways: &[(0, 1), (1, 2), (2, 3)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "GET", Move)], &[(1, Look)]),
        Act(&[(0, 2, "GET", Move)], &[(1, Done), (2, Look)]),
        Act(&[(0, 3, "GET", Move)], &[(1, Done), (2, Done), (3, Look)]),
        Act(&[(0, 0, "200", Done)], &[(0, Done)]),
        Act(&[(1, 2, "GET", Move)], &[(2, Look)]),
        Act(&[(1, 0, "403", Move)], &[(3, Faint)]),
    ],
};

pub static MAPPER: Tale = Tale {
    places: &[
        (Label::Object, [14.0, 24.0]),
        (Label::Mapper, [50.0, 24.0]),
        (Label::Table, [86.0, 24.0]),
    ],
    ways: &[(0, 1), (1, 2)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "save()", Move)], &[(1, Look)]),
        Act(&[(0, 2, "INSERT", Move)], &[(1, Done), (2, Look)]),
        Act(&[(1, 1, "SELECT", Move)], &[(1, Look)]),
        Act(&[(1, 1, "3", Pick)], &[(2, Done)]),
        Act(&[(1, 0, "{ }", Done)], &[(0, Done)]),
    ],
};
