//! Servers.

use super::super::super::models::Label;
use super::super::stories::Mood::{Done, Faint, Look, Move, Pick, Rest};
use super::{Act, Tale};

pub static BALANCER: Tale = Tale {
    places: &[
        (Label::Client, [12.0, 26.0]),
        (Label::Balancer, [46.0, 26.0]),
        (Label::Server, [86.0, 8.0]),
        (Label::Server, [86.0, 26.0]),
        (Label::Server, [86.0, 44.0]),
    ],
    ways: &[(0, 1), (1, 2), (1, 3), (1, 4)],
    is_fan: true,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "1", Move)], &[(1, Look)]),
        Act(&[(0, 2, "1", Move), (1, 1, "2", Move)], &[]),
        Act(&[(0, 2, "1", Done), (1, 3, "2", Move), (2, 1, "3", Move)], &[]),
        Act(&[(0, 2, "1", Done), (1, 3, "2", Done), (2, 4, "3", Move)], &[]),
        Act(&[(3, 1, "4", Move)], &[(3, Faint)]),
        Act(&[(3, 2, "4", Done), (4, 1, "5", Move)], &[(3, Faint)]),
        Act(&[(3, 2, "4", Done), (4, 4, "5", Done)], &[(3, Faint)]),
    ],
};

pub static JOBS: Tale = Tale {
    places: &[
        (Label::Api, [14.0, 24.0]),
        (Label::Queue, [50.0, 24.0]),
        (Label::Worker, [86.0, 24.0]),
    ],
    ways: &[(0, 1), (1, 2)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "1", Move)], &[]),
        Act(&[(0, 1, "1", Rest), (1, 1, "2", Move)], &[(0, Done)]),
        Act(&[(0, 2, "1", Move), (1, 1, "2", Rest)], &[(2, Look)]),
        Act(&[(0, 2, "1", Done), (1, 1, "2", Rest)], &[(2, Done)]),
        Act(&[(1, 2, "2", Move)], &[(2, Faint)]),
        Act(&[(1, 1, "2", Pick)], &[(2, Faint)]),
        Act(&[(1, 2, "2", Done)], &[(2, Done)]),
    ],
};

pub static TOPICS: Tale = Tale {
    places: &[
        (Label::Publisher, [12.0, 26.0]),
        (Label::Topic, [46.0, 26.0]),
        (Label::Mail, [86.0, 8.0]),
        (Label::Phone, [86.0, 26.0]),
        (Label::Records, [86.0, 44.0]),
    ],
    ways: &[(0, 1), (1, 2), (1, 3), (1, 4)],
    is_fan: true,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "!", Move)], &[(1, Look)]),
        Act(&[(0, 2, "!", Move), (1, 3, "!", Move), (2, 4, "!", Move)], &[(1, Done)]),
        Act(
            &[(0, 2, "!", Done), (1, 3, "!", Done), (2, 4, "!", Done)],
            &[(2, Done), (3, Done), (4, Done)],
        ),
    ],
};

pub static SERVICES: Tale = Tale {
    places: &[
        (Label::App, [12.0, 26.0]),
        (Label::Gateway, [46.0, 26.0]),
        (Label::Users, [86.0, 8.0]),
        (Label::Orders, [86.0, 26.0]),
        (Label::Payments, [86.0, 44.0]),
    ],
    ways: &[(0, 1), (1, 2), (1, 3), (1, 4)],
    is_fan: true,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "POST", Move)], &[(1, Look)]),
        Act(&[(0, 2, "?", Move)], &[(2, Look)]),
        Act(&[(0, 3, "+1", Move)], &[(2, Done), (3, Look)]),
        Act(&[(0, 4, "$", Move)], &[(2, Done), (3, Done), (4, Look)]),
        Act(&[(0, 1, "200", Done)], &[(2, Done), (3, Done), (4, Done)]),
        Act(&[(0, 0, "200", Done)], &[(0, Done)]),
    ],
};

pub static CONTAINERS: Tale = Tale {
    places: &[
        (Label::Code, [12.0, 26.0]),
        (Label::Image, [46.0, 26.0]),
        (Label::Container, [86.0, 8.0]),
        (Label::Container, [86.0, 26.0]),
        (Label::Container, [86.0, 44.0]),
    ],
    ways: &[(0, 1), (1, 2), (1, 3), (1, 4)],
    is_fan: true,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "v1", Move)], &[(1, Look)]),
        Act(&[(0, 2, "v1", Done)], &[(2, Done)]),
        Act(
            &[(0, 2, "v1", Done), (1, 3, "v1", Done), (2, 4, "v1", Done)],
            &[(2, Done), (3, Done), (4, Done)],
        ),
        Act(
            &[(0, 2, "v1", Done), (1, 3, "v1", Faint), (2, 4, "v1", Done)],
            &[(2, Done), (3, Faint), (4, Done)],
        ),
        Act(
            &[(0, 2, "v1", Done), (1, 3, "v1", Done), (2, 4, "v1", Done)],
            &[(2, Done), (3, Done), (4, Done)],
        ),
    ],
};

pub static COPIES: Tale = Tale {
    places: &[
        (Label::User, [14.0, 24.0]),
        (Label::Near, [50.0, 24.0]),
        (Label::Origin, [86.0, 24.0]),
    ],
    ways: &[(0, 1), (1, 2)],
    is_fan: false,
    acts: &[
        Act(&[], &[]),
        Act(&[(0, 1, "?", Move)], &[(1, Look)]),
        Act(&[(0, 2, "?", Move)], &[(2, Look)]),
        Act(&[(0, 1, "PNG", Pick)], &[(1, Done)]),
        Act(&[(0, 1, "PNG", Done), (1, 0, "PNG", Done)], &[(0, Done)]),
        Act(&[(0, 1, "PNG", Done), (2, 0, "PNG", Done)], &[(0, Done), (1, Done)]),
    ],
};
