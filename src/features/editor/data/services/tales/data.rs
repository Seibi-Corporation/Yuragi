//! Databases.

use super::super::super::models::Label;
use super::super::stories::Mood::{Done, Faint, Look, Move, Pick, Rest};
use super::{Act, Tale};

pub static TRANSACTION: Tale = Tale {
    places: &[(Label::AccountOne, [14.0, 24.0]), (Label::AccountTwo, [86.0, 24.0])],
    ways: &[(0, 1)],
    is_fan: false,
    acts: &[
        Act(&[(0, 0, "100", Rest), (1, 1, "50", Rest)], &[]),
        Act(&[(0, 0, "70", Move), (1, 1, "50", Rest)], &[(0, Look)]),
        Act(&[(0, 0, "70", Move), (1, 1, "50", Faint)], &[(1, Faint)]),
        Act(&[(0, 0, "100", Pick), (1, 1, "50", Rest)], &[]),
        Act(&[(0, 0, "70", Move), (1, 1, "50", Rest)], &[(0, Look)]),
        Act(&[(0, 0, "70", Move), (1, 1, "80", Move)], &[(1, Look)]),
        Act(&[(0, 0, "70", Done), (1, 1, "80", Done)], &[(0, Done), (1, Done)]),
    ],
};

pub static REPLICAS: Tale = Tale {
    places: &[
        (Label::App, [12.0, 26.0]),
        (Label::Main, [48.0, 26.0]),
        (Label::Copy, [86.0, 12.0]),
        (Label::Copy, [86.0, 40.0]),
    ],
    ways: &[(0, 1), (1, 2), (1, 3)],
    is_fan: true,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "INSERT", Move)], &[(1, Look)]),
        Act(
            &[(0, 1, "INSERT", Done), (1, 2, "INSERT", Move), (2, 3, "INSERT", Move)],
            &[(1, Done)],
        ),
        Act(&[(3, 2, "SELECT", Move)], &[(2, Look)]),
        Act(&[], &[(1, Faint)]),
        Act(&[(4, 2, "INSERT", Move)], &[(1, Faint), (2, Pick)]),
    ],
};

pub static SHARDS: Tale = Tale {
    places: &[
        (Label::App, [12.0, 26.0]),
        (Label::Router, [46.0, 26.0]),
        (Label::FirstPart, [86.0, 8.0]),
        (Label::SecondPart, [86.0, 26.0]),
        (Label::ThirdPart, [86.0, 44.0]),
    ],
    ways: &[(0, 1), (1, 2), (1, 3), (1, 4)],
    is_fan: true,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "Beto", Move)], &[(1, Look)]),
        Act(&[(0, 2, "Beto", Move), (1, 1, "Mar", Move)], &[(2, Look)]),
        Act(&[(0, 2, "Beto", Done), (1, 3, "Mar", Move), (2, 1, "Tere", Move)], &[(3, Look)]),
        Act(&[(0, 2, "Beto", Done), (1, 3, "Mar", Done), (2, 4, "Tere", Move)], &[(4, Look)]),
        Act(&[(3, 2, "Beto", Done)], &[(2, Done)]),
    ],
};
