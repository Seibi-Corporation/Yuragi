/// Something to learn by doing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lesson {
    /// Two figures and what joins them.
    First,
    FromText,
    Moves,
    Video,
    /// A switch and a lamp.
    Rules,
    Widgets,
}

/// What a person does in a lesson, one thing at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LessonStep {
    AddFigure,
    Write,
    AddAnother,
    SelectBoth,
    Connect,
    Paint,
    OpenText,
    WriteText,
    InsertText,
    OpenFilm,
    AddTrack,
    AddMove,
    Play,
    OpenVideo,
    ChooseVideo,
    AddSwitch,
    AddLamp,
    Test,
    Press,
    Stop,
    Group,
    SaveWidget,
    UseWidget,
}

impl Lesson {
    pub const ALL: [Self; 6] =
        [Self::First, Self::FromText, Self::Moves, Self::Video, Self::Rules, Self::Widgets];

    #[must_use]
    pub const fn steps(self) -> &'static [LessonStep] {
        use LessonStep as Step;
        match self {
            Self::First => &[
                Step::AddFigure,
                Step::Write,
                Step::AddAnother,
                Step::SelectBoth,
                Step::Connect,
                Step::Paint,
            ],
            Self::FromText => &[Step::OpenText, Step::WriteText, Step::InsertText],
            Self::Moves => {
                &[Step::AddFigure, Step::OpenFilm, Step::AddTrack, Step::AddMove, Step::Play]
            }
            Self::Video => &[
                Step::AddFigure,
                Step::OpenFilm,
                Step::AddTrack,
                Step::AddMove,
                Step::OpenVideo,
                Step::ChooseVideo,
            ],
            Self::Rules => &[
                Step::AddSwitch,
                Step::AddLamp,
                Step::SelectBoth,
                Step::Connect,
                Step::Test,
                Step::Press,
                Step::Stop,
            ],
            Self::Widgets => &[
                Step::AddFigure,
                Step::AddAnother,
                Step::SelectBoth,
                Step::Group,
                Step::SaveWidget,
                Step::UseWidget,
            ],
        }
    }
}
