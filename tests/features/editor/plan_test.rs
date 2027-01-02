//! Plans: when each task begins, what cannot wait, and how it is drawn.

use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{DiagramFile, EditorState, Plan, Player, Shape, ShapeKind, Task};

use crate::helpers::hostile::{Chance, tries};
use crate::helpers::plan_scenes::{draw_plan, tasks};

#[test]
fn each_task_begins_when_the_one_before_ends() {
    let plan = tasks();
    assert_eq!(plan.starts(), [0, 4, 4, 9, 18, 22]);
    assert_eq!(plan.days(), 22);
    // To choose the colors can be late.
    assert_eq!(plan.urgent(), [true, true, false, true, true, true]);
    assert_eq!(Plan::default().days(), 1);
}

#[test]
fn nobody_waits_for_who_waits_for_them() {
    let plan = tasks();
    assert!(!plan.can_follow(0, 4) && !plan.can_follow(1, 1));
    assert!(plan.can_follow(2, 4) && !plan.can_follow(2, 90));
    let mut wrong = tasks();
    wrong.tasks[0].after = Some(4);
    assert!(!wrong.is_right());
    // And it does not hang either.
    let _ = wrong.starts();
    let _ = wrong.urgent();
    let _ = wrong.days();
}

#[test]
fn the_order_and_who_goes_change_nothing_else() {
    let mut plan = tasks();
    plan.swap(1, 2);
    assert_eq!(plan.days(), 22);
    assert_eq!(plan.tasks[3].after, Some(2));
    plan.remove(3);
    // To test waits now for the drawing of the screens.
    assert_eq!((plan.tasks[3].name.as_str(), plan.tasks[3].after), ("Test it", Some(2)));
    assert_eq!(plan.days(), 13);
    while plan.add("x".to_owned()).is_some() {}
    assert_eq!(plan.tasks.len(), Plan::MOST);
    assert!(plan.is_right());
}

#[test]
fn any_changes_keep_it_right() {
    let mut chance = Chance::new(5);
    let mut plan = tasks();
    for _ in tries(400) {
        let count = plan.tasks.len().max(1);
        let places: Vec<_> = (0..count).collect();
        let [one, other] = [0; 2].map(|_| *chance.one(&places));
        match chance.one(&[0, 1, 2, 3]) {
            0 => plan.swap(one, other),
            1 if count > 1 => plan.remove(one),
            2 if plan.can_follow(one, other) => plan.tasks[one].after = Some(other),
            _ => drop(plan.add("x".to_owned())),
        }
        assert!(plan.is_right(), "{plan:?}");
    }
}

#[test]
fn it_goes_in_the_file_and_a_wrong_one_does_not_come_in() {
    let mut state = EditorState::default();
    let id = draw_plan(&mut state);
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = |text: &str| serde_json::from_str::<DiagramFile>(text).unwrap().into_draft();
    assert_eq!(&read(&text).unwrap().diagram, state.diagram());
    assert!(read(&text.replace("\"after\":4", "\"after\":5")).is_err());
    assert!(read(&text.replace("\"done\":60", "\"done\":101")).is_err());
    // It grows with its tasks.
    let high = |state: &EditorState| state.diagram().shape(id).unwrap().frame.height();
    state.close_step();
    let was = high(&state);
    let mut plan = tasks();
    plan.add("Celebrar".to_owned());
    state.set_plan(id, plan);
    assert!(high(&state) > was);
    state.undo();
    assert!((high(&state) - was).abs() < f32::EPSILON);
}

#[test]
fn a_new_one_has_its_tasks_in_every_language() {
    for language in AppLanguage::ALL {
        let words = language.texts().plans_words;
        let plan = Plan::of(words);
        assert_eq!(plan.tasks.len(), 4, "{words}");
        assert!(plan.is_right());
    }
    assert_eq!(Plan::of("").tasks, Vec::<Task>::new());
}

#[test]
fn it_is_drawn_when_it_is_pressed() {
    let mut state = EditorState::default();
    let id = draw_plan(&mut state);
    let mut player = Player::start(state.diagram());
    let level = |player: &Player| player.diagram().shape(id).unwrap().level;
    assert_eq!(player.diagram().shape(id).unwrap().kind, ShapeKind::Plan);
    assert!((level(&player) - Shape::FULL).abs() < f32::EPSILON, "it is all seen");
    player.go_on(0.0);
    player.press(id);
    let mut last = -1.0;
    for step in 1..=50 {
        player.go_on(f64::from(step) / 10.0);
        assert!(level(&player) >= last);
        last = level(&player);
        if step == 25 {
            assert!((last - 50.0).abs() < 5.0, "{last}");
        }
    }
    assert!((last - Shape::FULL).abs() < 0.5, "{last}");
}
