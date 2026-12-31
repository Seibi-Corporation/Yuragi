use super::yuragi_icons::icon;
use super::{YuragiIcon, YuragiIcons};

/// The icons of what moves.
impl YuragiIcons {
    pub const MOTION: YuragiIcon = icon(
        "motion",
        &[
            &[
                (3.0, 9.0),
                (6.0, 7.0),
                (9.0, 9.0),
                (12.0, 11.0),
                (15.0, 9.0),
                (18.0, 7.0),
                (21.0, 9.0),
            ],
            &[
                (3.0, 16.0),
                (6.0, 14.0),
                (9.0, 16.0),
                (12.0, 18.0),
                (15.0, 16.0),
                (18.0, 14.0),
                (21.0, 16.0),
            ],
        ],
        &[],
    );

    /// A line of time with its points.
    pub const ANIMATION: YuragiIcon = icon(
        "animation",
        &[
            &[(3.0, 17.0), (21.0, 17.0)],
            &[(7.0, 14.0), (10.0, 17.0), (7.0, 20.0), (4.0, 17.0), (7.0, 14.0)],
            &[(17.0, 14.0), (20.0, 17.0), (17.0, 20.0), (14.0, 17.0), (17.0, 14.0)],
            &[(4.0, 9.0), (8.0, 4.0), (12.0, 8.0), (16.0, 5.0), (20.0, 9.0)],
        ],
        &[],
    );
}
