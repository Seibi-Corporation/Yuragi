use egui::{Context, Rect};

use super::super::super::super::data::models::{Lesson, LessonStep, ShapeKind};
use super::super::super::state::{EditorState, LibraryState};
use super::editor_names::{kind_name, swatch_name};
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::YuragiSwatch;

/// The name of a lesson, and what it is about.
#[must_use]
pub const fn lesson_words(lesson: Lesson, texts: &YuragiTexts) -> [&'static str; 2] {
    match lesson {
        Lesson::First => [texts.learn_first, texts.learn_first_about],
        Lesson::FromText => [texts.learn_text, texts.learn_text_about],
        Lesson::Moves => [texts.learn_moves, texts.learn_moves_about],
        Lesson::Video => [texts.learn_video, texts.learn_video_about],
        Lesson::Rules => [texts.learn_rules, texts.learn_rules_about],
        Lesson::Widgets => [texts.learn_widgets, texts.learn_widgets_about],
    }
}

/// The tool whose film shows what the lesson is about.
#[must_use]
pub const fn lesson_film(lesson: Lesson) -> YuragiAction {
    match lesson {
        Lesson::First => YuragiAction::Connect,
        Lesson::FromText => YuragiAction::FromText,
        Lesson::Moves => YuragiAction::Film,
        Lesson::Video => YuragiAction::Video,
        Lesson::Rules => YuragiAction::Test,
        Lesson::Widgets => YuragiAction::Library,
    }
}

/// What the person has to do now.
pub fn step_words(step: LessonStep, texts: &YuragiTexts, ctx: &Context) -> String {
    let named = |kind| kind_name(kind, texts);
    match step {
        LessonStep::AddFigure => texts.learn_step_add_figure(named(ShapeKind::Rounded)),
        LessonStep::AddSwitch => texts.learn_step_add_figure(named(ShapeKind::Switch)),
        LessonStep::AddAnother => texts.learn_step_add_another(named(ShapeKind::Ellipse)),
        LessonStep::AddLamp => texts.learn_step_add_another(named(ShapeKind::Lamp)),
        LessonStep::SelectBoth => {
            let keys = YuragiKeys::now(ctx, YuragiAction::SelectAll);
            texts.learn_step_select_both(&YuragiKeys::words(ctx, &keys))
        }
        LessonStep::WriteText => texts.learn_step_write_text(texts.reading_example),
        LessonStep::Write => texts.learn_step_write.to_owned(),
        LessonStep::Connect => texts.learn_step_connect.to_owned(),
        LessonStep::Paint => texts.learn_step_paint.to_owned(),
        LessonStep::OpenText => texts.learn_step_open_text.to_owned(),
        LessonStep::InsertText => texts.learn_step_insert_text.to_owned(),
        LessonStep::OpenFilm => texts.learn_step_open_film.to_owned(),
        LessonStep::AddTrack => texts.learn_step_add_track.to_owned(),
        LessonStep::AddMove => texts.learn_step_add_move.to_owned(),
        LessonStep::Play => texts.learn_step_play.to_owned(),
        LessonStep::OpenVideo => texts.learn_step_open_video.to_owned(),
        LessonStep::ChooseVideo => texts.learn_step_choose_video.to_owned(),
        LessonStep::Test => texts.learn_step_test.to_owned(),
        LessonStep::Press => texts.learn_step_press.to_owned(),
        LessonStep::Stop => texts.learn_step_stop.to_owned(),
        LessonStep::Group => texts.learn_step_group.to_owned(),
        LessonStep::SaveWidget => texts.learn_step_save_widget.to_owned(),
        LessonStep::UseWidget => texts.learn_step_use_widget.to_owned(),
    }
}

/// The name of the control that the step needs. Nothing when it is done on the
/// sheet.
pub fn step_control<'a>(
    step: LessonStep,
    texts: &YuragiTexts,
    library: &'a LibraryState,
) -> Option<&'a str> {
    Some(match step {
        LessonStep::AddFigure => kind_name(ShapeKind::Rounded, texts),
        LessonStep::AddAnother => kind_name(ShapeKind::Ellipse, texts),
        LessonStep::AddSwitch => kind_name(ShapeKind::Switch, texts),
        LessonStep::AddLamp => kind_name(ShapeKind::Lamp, texts),
        LessonStep::Connect => texts.editor_connect,
        LessonStep::Paint => swatch_name(YuragiSwatch::Blue, texts),
        LessonStep::OpenText => texts.reading_title,
        LessonStep::WriteText => texts.reading_example,
        LessonStep::InsertText => texts.reading_insert,
        LessonStep::OpenFilm => texts.motion_film,
        LessonStep::AddTrack => texts.motion_film_add,
        LessonStep::AddMove => texts.motion_film_add_clip,
        LessonStep::Play => texts.motion_film_play,
        LessonStep::OpenVideo => texts.video_title,
        LessonStep::ChooseVideo => texts.video_start,
        LessonStep::Test => texts.editor_test,
        LessonStep::Stop => texts.editor_stop,
        LessonStep::Group => texts.editor_group,
        LessonStep::SaveWidget => texts.editor_widget_save,
        LessonStep::UseWidget => library.widgets().first()?.name.as_str(),
        LessonStep::Write | LessonStep::SelectBoth | LessonStep::Press => return None,
    })
}

/// Where the step is done, when it is on the sheet.
pub fn step_place(step: LessonStep, state: &EditorState) -> Option<Rect> {
    let shapes = state.diagram().shapes();
    let frame = match step {
        LessonStep::Write => shapes.first()?.frame,
        LessonStep::SelectBoth => state.diagram().bounds()?,
        LessonStep::Press => shapes.iter().find(|shape| shape.kind == ShapeKind::Switch)?.frame,
        _ => return None,
    };
    Some(state.camera.rect_to_screen(frame))
}
