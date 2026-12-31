use super::yuragi_icons::icon;
use super::{YuragiIcon, YuragiIcons};

/// The icons of a circuit while it is used.
impl YuragiIcons {
    pub const PAUSE: YuragiIcon =
        icon("pause", &[&[(8.0, 5.0), (8.0, 19.0)], &[(16.0, 5.0), (16.0, 19.0)]], &[]);
    pub const STEP: YuragiIcon = icon(
        "step",
        &[&[(6.0, 5.0), (15.0, 12.0), (6.0, 19.0), (6.0, 5.0)], &[(19.0, 5.0), (19.0, 19.0)]],
        &[],
    );
    pub const TIMES: YuragiIcon = icon(
        "times",
        &[
            &[(3.0, 10.0), (7.0, 10.0), (7.0, 4.0), (13.0, 4.0), (13.0, 10.0), (21.0, 10.0)],
            &[(3.0, 14.0), (10.0, 14.0), (10.0, 20.0), (17.0, 20.0), (17.0, 14.0), (21.0, 14.0)],
        ],
        &[],
    );
    pub const TABLE: YuragiIcon = icon(
        "table",
        &[
            &[(4.0, 4.0), (20.0, 4.0), (20.0, 20.0), (4.0, 20.0), (4.0, 4.0)],
            &[(4.0, 10.0), (20.0, 10.0)],
            &[(4.0, 15.0), (20.0, 15.0)],
            &[(14.0, 4.0), (14.0, 20.0)],
        ],
        &[],
    );
}
