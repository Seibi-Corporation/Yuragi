//! The icons, drawn for Yuragi on a 24 by 24 grid with one round line.

/// An icon: lines and circles, with no color of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YuragiIcon {
    pub name: &'static str,
    pub lines: &'static [&'static [(f32, f32)]],
    /// Center and radius.
    pub circles: &'static [(f32, f32, f32)],
}

/// Every icon, by what it means.
pub struct YuragiIcons;

impl YuragiIcons {
    pub const GRID: f32 = 24.0;

    pub const ARROW: YuragiIcon = icon(
        "arrow",
        &[&[(4.0, 12.0), (20.0, 12.0)], &[(14.0, 6.0), (20.0, 12.0), (14.0, 18.0)]],
        &[],
    );
    pub const BACK: YuragiIcon = icon(
        "back",
        &[&[(20.0, 12.0), (4.0, 12.0)], &[(10.0, 6.0), (4.0, 12.0), (10.0, 18.0)]],
        &[],
    );
    pub const CHECK: YuragiIcon = icon("check", &[&[(5.0, 12.5), (10.0, 17.5), (19.0, 7.0)]], &[]);
    pub const CLOSE: YuragiIcon =
        icon("close", &[&[(6.0, 6.0), (18.0, 18.0)], &[(18.0, 6.0), (6.0, 18.0)]], &[]);
    pub const PLUS: YuragiIcon =
        icon("plus", &[&[(12.0, 5.0), (12.0, 19.0)], &[(5.0, 12.0), (19.0, 12.0)]], &[]);
    pub const SAVE: YuragiIcon = icon(
        "save",
        &[
            &[(12.0, 4.0), (12.0, 15.0)],
            &[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)],
            &[(4.0, 16.0), (4.0, 20.0), (20.0, 20.0), (20.0, 16.0)],
        ],
        &[],
    );
    pub const PLAY: YuragiIcon =
        icon("play", &[&[(8.0, 5.0), (18.0, 12.0), (8.0, 19.0), (8.0, 5.0)]], &[]);
    pub const DELETE: YuragiIcon = icon(
        "delete",
        &[
            &[(4.0, 7.0), (20.0, 7.0)],
            &[(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)],
            &[(6.0, 7.0), (7.0, 20.0), (17.0, 20.0), (18.0, 7.0)],
        ],
        &[],
    );
    pub const GALLERY: YuragiIcon = icon(
        "gallery",
        &[
            &[(4.0, 4.0), (10.0, 4.0), (10.0, 10.0), (4.0, 10.0), (4.0, 4.0)],
            &[(14.0, 14.0), (20.0, 14.0), (20.0, 20.0), (14.0, 20.0), (14.0, 14.0)],
        ],
        &[(17.0, 7.0, 3.0), (7.0, 17.0, 3.0)],
    );
    pub const INFO: YuragiIcon = icon(
        "info",
        &[&[(12.0, 11.0), (12.0, 16.5)], &[(12.0, 7.5), (12.0, 7.6)]],
        &[(12.0, 12.0, 9.0)],
    );
    pub const SUCCESS: YuragiIcon =
        icon("success", &[&[(8.0, 12.5), (11.0, 15.5), (16.0, 9.0)]], &[(12.0, 12.0, 9.0)]);
    pub const WARNING: YuragiIcon = icon(
        "warning",
        &[
            &[(12.0, 3.5), (21.5, 20.0), (2.5, 20.0), (12.0, 3.5)],
            &[(12.0, 9.5), (12.0, 14.0)],
            &[(12.0, 16.9), (12.0, 17.0)],
        ],
        &[],
    );
    pub const ERROR: YuragiIcon = icon(
        "error",
        &[&[(9.0, 9.0), (15.0, 15.0)], &[(15.0, 9.0), (9.0, 15.0)]],
        &[(12.0, 12.0, 9.0)],
    );

    pub const UNDO: YuragiIcon = icon(
        "undo",
        &[
            &[(8.0, 4.0), (4.0, 8.0), (8.0, 12.0)],
            &[
                (4.0, 8.0),
                (14.0, 8.0),
                (18.0, 10.0),
                (20.0, 14.0),
                (18.0, 18.0),
                (14.0, 20.0),
                (8.0, 20.0),
            ],
        ],
        &[],
    );
    pub const REDO: YuragiIcon = icon(
        "redo",
        &[
            &[(16.0, 4.0), (20.0, 8.0), (16.0, 12.0)],
            &[
                (20.0, 8.0),
                (10.0, 8.0),
                (6.0, 10.0),
                (4.0, 14.0),
                (6.0, 18.0),
                (10.0, 20.0),
                (16.0, 20.0),
            ],
        ],
        &[],
    );
    pub const MINUS: YuragiIcon = icon("minus", &[&[(5.0, 12.0), (19.0, 12.0)]], &[]);
    pub const FIT: YuragiIcon = icon(
        "fit",
        &[
            &[(4.0, 9.0), (4.0, 4.0), (9.0, 4.0)],
            &[(15.0, 4.0), (20.0, 4.0), (20.0, 9.0)],
            &[(20.0, 15.0), (20.0, 20.0), (15.0, 20.0)],
            &[(9.0, 20.0), (4.0, 20.0), (4.0, 15.0)],
        ],
        &[],
    );
    pub const CONNECT: YuragiIcon = icon(
        "connect",
        &[&[(9.0, 6.0), (14.0, 6.0), (14.0, 18.0), (15.0, 18.0)]],
        &[(6.0, 6.0, 3.0), (18.0, 18.0, 3.0)],
    );
    pub const DUPLICATE: YuragiIcon = icon(
        "duplicate",
        &[
            &[(9.0, 9.0), (20.0, 9.0), (20.0, 20.0), (9.0, 20.0), (9.0, 9.0)],
            &[(6.0, 15.0), (4.0, 15.0), (4.0, 4.0), (15.0, 4.0), (15.0, 6.0)],
        ],
        &[],
    );
    pub const FRONT: YuragiIcon = icon(
        "front",
        &[
            &[(12.0, 14.0), (12.0, 3.0)],
            &[(7.0, 8.0), (12.0, 3.0), (17.0, 8.0)],
            &[(4.0, 13.0), (4.0, 20.0), (20.0, 20.0), (20.0, 13.0)],
        ],
        &[],
    );
    pub const TO_BACK: YuragiIcon = icon(
        "to_back",
        &[
            &[(12.0, 10.0), (12.0, 21.0)],
            &[(7.0, 16.0), (12.0, 21.0), (17.0, 16.0)],
            &[(4.0, 11.0), (4.0, 4.0), (20.0, 4.0), (20.0, 11.0)],
        ],
        &[],
    );

    pub const NEW: YuragiIcon = icon(
        "new",
        &[
            &[(13.0, 3.5), (6.0, 3.5), (6.0, 20.5), (18.0, 20.5), (18.0, 8.5), (13.0, 3.5)],
            &[(12.0, 11.0), (12.0, 17.0)],
            &[(9.0, 14.0), (15.0, 14.0)],
        ],
        &[],
    );
    pub const OPEN: YuragiIcon = icon(
        "open",
        &[
            &[(20.0, 10.0), (20.0, 7.0), (12.0, 7.0), (10.0, 4.5), (4.0, 4.5), (4.0, 19.0)],
            &[(4.0, 19.0), (7.0, 10.0), (22.0, 10.0), (19.0, 19.0), (4.0, 19.0)],
        ],
        &[],
    );
    pub const BACKGROUND: YuragiIcon = icon(
        "background",
        &[
            &[(4.0, 4.0), (20.0, 4.0), (20.0, 20.0), (4.0, 20.0), (4.0, 4.0)],
            &[(4.0, 13.0), (13.0, 4.0)],
            &[(4.0, 20.0), (20.0, 4.0)],
            &[(11.0, 20.0), (20.0, 11.0)],
        ],
        &[],
    );
    pub const FULL_SCREEN: YuragiIcon = icon(
        "full_screen",
        &[
            &[(14.0, 4.0), (20.0, 4.0), (20.0, 10.0)],
            &[(20.0, 4.0), (13.5, 10.5)],
            &[(10.0, 20.0), (4.0, 20.0), (4.0, 14.0)],
            &[(4.0, 20.0), (10.5, 13.5)],
        ],
        &[],
    );

    pub const SETTINGS: YuragiIcon = icon(
        "settings",
        &[
            &[(4.0, 8.0), (12.0, 8.0)],
            &[(18.0, 8.0), (20.0, 8.0)],
            &[(4.0, 16.0), (6.0, 16.0)],
            &[(12.0, 16.0), (20.0, 16.0)],
        ],
        &[(15.0, 8.0, 3.0), (9.0, 16.0, 3.0)],
    );

    pub const EXPAND: YuragiIcon = icon("expand", &[&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)]], &[]);
    pub const STOP: YuragiIcon =
        icon("stop", &[&[(6.0, 6.0), (18.0, 6.0), (18.0, 18.0), (6.0, 18.0), (6.0, 6.0)]], &[]);

    pub const THEME: YuragiIcon = icon(
        "theme",
        &[
            &[(12.0, 2.5), (12.0, 4.5)],
            &[(12.0, 19.5), (12.0, 21.5)],
            &[(2.5, 12.0), (4.5, 12.0)],
            &[(19.5, 12.0), (21.5, 12.0)],
            &[(5.3, 5.3), (6.7, 6.7)],
            &[(17.3, 17.3), (18.7, 18.7)],
            &[(5.3, 18.7), (6.7, 17.3)],
            &[(17.3, 6.7), (18.7, 5.3)],
        ],
        &[(12.0, 12.0, 4.0)],
    );
    pub const LANGUAGE: YuragiIcon = icon(
        "language",
        &[
            &[(3.0, 12.0), (21.0, 12.0)],
            &[(12.0, 3.0), (9.0, 7.0), (8.0, 12.0), (9.0, 17.0), (12.0, 21.0)],
            &[(12.0, 3.0), (15.0, 7.0), (16.0, 12.0), (15.0, 17.0), (12.0, 21.0)],
        ],
        &[(12.0, 12.0, 9.0)],
    );
    pub const PICTURE: YuragiIcon = icon(
        "picture",
        &[
            &[(4.0, 5.0), (20.0, 5.0), (20.0, 19.0), (4.0, 19.0), (4.0, 5.0)],
            &[(4.0, 16.0), (9.0, 11.0), (13.0, 15.0), (16.0, 12.0), (20.0, 16.0)],
        ],
        &[(15.5, 8.5, 1.0)],
    );
    /// Three books, one of them leaning.
    pub const LIBRARY: YuragiIcon = icon(
        "library",
        &[
            &[(4.0, 5.0), (8.0, 5.0), (8.0, 19.0), (4.0, 19.0), (4.0, 5.0)],
            &[(8.0, 5.0), (12.0, 5.0), (12.0, 19.0), (8.0, 19.0)],
            &[(14.0, 6.0), (17.5, 5.0), (21.0, 18.0), (17.5, 19.0), (14.0, 6.0)],
        ],
        &[],
    );
    pub const ALL: &'static [YuragiIcon] = &[
        Self::ARROW,
        Self::BACK,
        Self::CHECK,
        Self::CLOSE,
        Self::PLUS,
        Self::SAVE,
        Self::PLAY,
        Self::DELETE,
        Self::GALLERY,
        Self::INFO,
        Self::SUCCESS,
        Self::WARNING,
        Self::ERROR,
        Self::UNDO,
        Self::REDO,
        Self::MINUS,
        Self::FIT,
        Self::CONNECT,
        Self::DUPLICATE,
        Self::FRONT,
        Self::TO_BACK,
        Self::NEW,
        Self::OPEN,
        Self::BACKGROUND,
        Self::FULL_SCREEN,
        Self::SETTINGS,
        Self::EXPAND,
        Self::STOP,
        Self::THEME,
        Self::LANGUAGE,
        Self::MOTION,
        Self::ANIMATION,
        Self::KEYBOARD,
        Self::CURVE,
        Self::BLOCKS,
        Self::PICTURE,
        Self::LIBRARY,
    ];
}

pub(super) const fn icon(
    name: &'static str,
    lines: &'static [&'static [(f32, f32)]],
    circles: &'static [(f32, f32, f32)],
) -> YuragiIcon {
    YuragiIcon { name, lines, circles }
}
