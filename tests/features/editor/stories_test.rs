//! The stories of computing: they really do what they tell.

use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    DiagramRepository, EditorState, Figure, FileDiagramRepository, Line, Mood, ObjectId, Player,
    STORY_SIZE, Scene, Shape, ShapeKind, Story, StoryKind, Token, scenes, story_place, story_steps,
};

/// Numbers that look like any, and are always the same.
fn numbers(count: usize, seed: u32) -> Vec<u8> {
    let next = |now: &u32| Some(now.wrapping_mul(1_103_515_245).wrapping_add(12_345) % (1 << 31));
    std::iter::successors(next(&seed), next)
        .take(count)
        .map(|one| (one >> 12) as u8 % 100)
        .collect()
}

fn told(kind: StoryKind, values: &[u8], target: u8) -> Vec<Scene> {
    scenes(&Story { values: values.to_vec(), target, ..Story::new(kind) })
}

/// The numbers of the last scene, from left to right.
fn row(scene: &Scene) -> Vec<u8> {
    let mut tokens: Vec<&Token> = scene.tokens.iter().collect();
    tokens.sort_by(|one, other| one.place[0].total_cmp(&other.place[0]));
    tokens.iter().filter_map(|token| token.words.parse().ok()).collect()
}

fn sorted(values: &[u8]) -> Vec<u8> {
    let mut values = values.to_vec();
    values.sort_unstable();
    values
}

#[test]
fn every_way_to_sort_ends_in_order() {
    for kind in StoryKind::SORTING {
        for count in 1..=Story::MOST {
            for seed in 0..8 {
                let values = numbers(count, seed);
                let told = told(kind, &values, 0);
                let last = told.last().unwrap();
                assert_eq!(row(last), sorted(&values), "{kind:?} {values:?}");
                assert_eq!(last.line, Line::Sorted);
                assert!(last.tokens.iter().all(|token| token.tone == Mood::Done));
            }
        }
    }
}

#[test]
fn what_is_looked_for_is_found_only_when_it_is_there() {
    for kind in [StoryKind::Linear, StoryKind::Binary, StoryKind::Tree] {
        for seed in 0..20 {
            // Few enough for a tree that is not too deep.
            let values = numbers(5, seed);
            for target in values.iter().copied().chain([50]) {
                let told = told(kind, &values, target);
                let is_found = matches!(told.last().unwrap().line, Line::Found(_));
                assert_eq!(is_found, values.contains(&target), "{kind:?} {values:?} {target}");
            }
        }
    }
    let halves = told(StoryKind::Binary, &numbers(12, 3), 101).len();
    let one_by_one = told(StoryKind::Linear, &numbers(12, 3), 101).len();
    assert!(halves < one_by_one / 2, "the halves are faster: {halves} {one_by_one}");
}

fn said(told: &[Scene], pick: impl Fn(&Line) -> Option<&String>) -> Vec<String> {
    told.iter().filter_map(|scene| pick(&scene.line)).cloned().collect()
}

#[test]
fn what_goes_in_comes_out_in_its_order() {
    let words = |values: &[u8]| values.iter().map(u8::to_string).collect::<Vec<_>>();
    let values = [4, 8, 15, 16];
    let popped = said(&told(StoryKind::Stack, &values, 0), |line| match line {
        Line::Pop(one) => Some(one),
        _ => None,
    });
    assert_eq!(popped, words(&[16, 15, 8, 4]));
    let left = said(&told(StoryKind::Queue, &values, 0), |line| match line {
        Line::Leaves(one) => Some(one),
        _ => None,
    });
    assert_eq!(left, words(&values));
    for seed in 0..10 {
        let values = numbers(12, seed);
        let least = said(&told(StoryKind::Heap, &values, 0), |line| match line {
            Line::Least(one) => Some(one),
            _ => None,
        });
        assert_eq!(least, words(&sorted(&values)), "the smallest one is always above");
    }
    let list = told(StoryKind::List, &[3, 7, 12, 18], 9);
    let last = list.last().unwrap();
    assert_eq!(row(last), [7, 9, 12, 18]);
}

#[test]
fn the_other_stories_tell_the_truth() {
    let last = |kind: StoryKind| told(kind, &[], 5).last().unwrap().line.clone();
    // It costs 14, and no other way costs less.
    assert_eq!(last(StoryKind::Shortest), Line::Path("A → C → B → D → E → F → G".into()));
    assert_eq!(last(StoryKind::Calls), Line::Returns("f(5)".into(), "120".into()));
    for kind in [StoryKind::Breadth, StoryKind::Depth] {
        let seen = said(&told(kind, &[], 0), |line| match line {
            Line::Visit(one) => Some(one),
            _ => None,
        });
        let expected = if kind == StoryKind::Depth { "ABCEDFG" } else { "ABCDEFG" };
        assert_eq!(seen.concat(), expected);
    }
    let hits = told(StoryKind::Cache, &[1, 2, 3, 1, 4, 2], 0);
    let hits = said(&hits, |line| match line {
        Line::Hit(one) => Some(one),
        _ => None,
    });
    assert_eq!(hits, ["1"], "the 4 took the place of the 2, not of the 1");
    let threads = told(StoryKind::Threads, &[], 0);
    let count = threads.last().unwrap().tokens.iter().find(|token| token.words == "2");
    assert!(count.is_some(), "nobody lost the sum of the other");
}

/// Nothing goes out of the room, and what is a box covers no other one.
#[test]
fn everything_has_its_room() {
    let covers = |one: &Token, other: &Token| {
        (0..2).all(|side| {
            let apart = (one.place[side] - other.place[side]).abs();
            apart < f32::midpoint(one.size[side], other.size[side]) - 0.6
        })
    };
    for kind in StoryKind::all() {
        for (values, target) in
            [(Story::new(kind).values, Story::new(kind).target), (numbers(12, 5), 6), (vec![7], 99)]
        {
            for (index, scene) in told(kind, &values, target).iter().enumerate() {
                let title = format!("{kind:?} {values:?} {index}: {:?}", scene.line);
                let mut keys: Vec<_> = scene.tokens.iter().map(|token| token.key).collect();
                keys.sort_unstable();
                assert!(keys.windows(2).all(|pair| pair[0] != pair[1]), "{title}");
                for token in &scene.tokens {
                    for (side, most) in STORY_SIZE.into_iter().enumerate() {
                        let half = token.size[side] / 2.0;
                        let place = token.place[side];
                        let is_in = place - half >= -0.1 && place + half <= most + 0.1;
                        assert!(is_in, "{title}: {token:?}");
                    }
                }
                let solid = |token: &&Token| matches!(token.figure, Figure::Box | Figure::Round);
                let boxes: Vec<_> = scene.tokens.iter().filter(solid).collect();
                for (first, one) in boxes.iter().enumerate() {
                    for other in &boxes[first + 1..] {
                        assert!(!covers(one, other), "{title}: {one:?} {other:?}");
                    }
                }
                for link in &scene.links {
                    assert!(keys.contains(&link.from) && keys.contains(&link.to), "{title}");
                }
            }
        }
    }
}

#[test]
fn the_numbers_are_read_as_a_person_writes_them() {
    assert_eq!(Story::read("7, 3 9;1"), Ok(vec![7, 3, 9, 1]));
    assert_eq!(Story::read("7, tres"), Err("tres".into()));
    assert_eq!(Story::read("100"), Err("100".into()));
    assert!(Story::read("").is_err() && Story::read(&"1 ".repeat(13)).is_err());
    let values = numbers(12, 1);
    assert_eq!(Story::read(&Story::write(&values)), Ok(values));
}

#[test]
fn each_line_is_said_in_both_languages() {
    let [spanish, english] = AppLanguage::ALL.map(AppLanguage::texts);
    assert_ne!(spanish.stories_line_sorted, english.stories_line_sorted);
    for steps in 1..200 {
        for step in 0..=steps {
            let level = step as f32 / steps as f32 * Shape::FULL;
            assert_eq!(story_place(level, steps), (step, 0.0), "{step} of {steps}");
        }
    }
}

fn state(kind: StoryKind) -> (EditorState, ObjectId) {
    let mut state = EditorState::default();
    let id = state.add_story(kind, egui::pos2(0.0, 0.0));
    (state, id)
}

/// The step where it is, and if it is between two.
fn place(player: &Player, id: ObjectId) -> (usize, f32) {
    let level = player.diagram().shape(id).unwrap().level;
    story_place(level, player.telling(id).unwrap().steps)
}

fn wait(player: &mut Player, clock: &mut f64, seconds: f64) {
    for _ in 0..(seconds * 60.0).round() as u32 {
        *clock += 1.0 / 60.0;
        player.go_on(*clock);
    }
}

#[test]
fn a_story_goes_rests_and_goes_step_by_step() {
    let (state, id) = state(StoryKind::Bubble);
    let (mut player, mut clock) = (Player::start(state.diagram()), 0.0);
    player.go_on(clock);
    wait(&mut player, &mut clock, 1.0);
    assert_eq!(place(&player, id), (0, 0.0), "it waits for the person");
    player.step_story(id, false);
    wait(&mut player, &mut clock, 0.5);
    assert!(place(&player, id).1 > 0.3, "it is on its way");
    wait(&mut player, &mut clock, 0.6);
    assert_eq!(place(&player, id), (1, 0.0));
    // Twice, before the first one arrives.
    player.step_story(id, false);
    wait(&mut player, &mut clock, 0.1);
    player.step_story(id, false);
    wait(&mut player, &mut clock, 2.1);
    assert_eq!(place(&player, id), (3, 0.0));
    player.step_story(id, true);
    wait(&mut player, &mut clock, 1.1);
    assert_eq!(place(&player, id), (2, 0.0));
    player.start_or_rest(id);
    wait(&mut player, &mut clock, 2.5);
    player.start_or_rest(id);
    let stopped = place(&player, id);
    wait(&mut player, &mut clock, 1.0);
    assert_eq!((place(&player, id), stopped.0), (stopped, 4));
    player.start_or_rest(id);
    wait(&mut player, &mut clock, 60.0);
    let steps = player.telling(id).unwrap().steps;
    assert_eq!(place(&player, id), (steps, 0.0));
    assert!(!player.telling(id).unwrap().is_going() && player.rests().is_none());
    // From its end, it begins again.
    player.start_or_rest(id);
    wait(&mut player, &mut clock, 1.0);
    assert!(place(&player, id).0 <= 1);
}

#[test]
fn one_that_repeats_needs_nobody() {
    let (mut state, id) = state(StoryKind::Pointers);
    let story = Story { repeats: true, pace: 4.0, ..Story::new(StoryKind::Pointers) };
    let steps = story_steps(&story);
    state.set_story(id, story);
    let (mut player, mut clock) = (Player::start(state.diagram()), 0.0);
    player.go_on(clock);
    let (mut ends, mut was) = (0, 0);
    for _ in 0..200 {
        wait(&mut player, &mut clock, 0.1);
        let now = place(&player, id).0;
        ends += u32::from(now == steps && was != steps);
        was = now;
    }
    assert!(ends >= 4, "{ends}");
}

#[test]
fn a_slider_takes_it_to_a_step_and_a_switch_starts_it() {
    let (mut state, id) = state(StoryKind::Linear);
    let slider = state.add_shape(ShapeKind::Slider, egui::pos2(-500.0, 0.0));
    let switch = state.add_shape(ShapeKind::Switch, egui::pos2(-500.0, 200.0));
    state.select([slider, id]);
    state.connect_selection();
    state.select([switch, id]);
    state.connect_selection();
    let (mut player, mut clock) = (Player::start(state.diagram()), 0.0);
    player.go_on(clock);
    player.slide(slider, 100.0);
    let steps = player.telling(id).unwrap().steps;
    assert_eq!(place(&player, id), (steps, 0.0));
    player.slide(slider, 0.0);
    player.press(switch);
    wait(&mut player, &mut clock, 2.2);
    assert_eq!(place(&player, id).0, 2);
    player.press(switch);
    let rests = place(&player, id);
    wait(&mut player, &mut clock, 1.0);
    assert_eq!(place(&player, id), rests);
}

#[test]
fn a_story_goes_to_a_file_and_back() {
    let (mut state, id) = state(StoryKind::Quick);
    state.set_story(id, Story { values: vec![9, 1, 5], ..Story::new(StoryKind::Quick) });
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.yuragi");
    let repository = FileDiagramRepository::new(None);
    repository.save(&path, state.diagram()).unwrap();
    assert_eq!(&repository.open(&path).unwrap(), state.diagram());
    let text = std::fs::read_to_string(&path).unwrap();
    let wrong = text.replacen("9", "250", 1);
    std::fs::write(&path, wrong).unwrap();
    assert!(repository.open(&path).is_err());
}
