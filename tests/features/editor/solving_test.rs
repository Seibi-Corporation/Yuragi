//! The stories that solve something, and the ones about systems.

use yuragi::features::editor::{
    Figure, Line, Mood, Scene, Story, StoryKind, TaleKind, Token, scenes,
};

fn told(kind: StoryKind, values: &[u8], target: u8) -> Vec<Scene> {
    scenes(&Story { values: values.to_vec(), target, ..Story::new(kind) })
}

fn last(told: &[Scene]) -> &Scene {
    told.last().unwrap()
}

#[test]
fn numbers_say_what_they_have_inside() {
    let sieve = told(StoryKind::Sieve, &[], 0);
    let is_prime = |token: &&Token| token.tone == Mood::Done;
    let primes: Vec<_> = last(&sieve).tokens.iter().filter(is_prime).map(|one| one.key).collect();
    assert_eq!(primes, [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41]);
    for (one, other, divisor) in [(48, 18, 6), (17, 5, 1), (9, 9, 9), (7, 21, 7), (0, 12, 12)] {
        let line = &last(&told(StoryKind::Euclid, &[one, other], 0)).line.clone();
        assert_eq!(*line, Line::Divisor(divisor.to_string()), "{one} {other}");
    }
    let known = told(StoryKind::Fibonacci, &[], 10);
    assert!(last(&known).tokens.iter().any(|token| token.words == "55"));
}

#[test]
fn the_tower_and_the_queens_keep_their_rules() {
    for disks in 1..=4_u8 {
        let told = told(StoryKind::Hanoi, &[], disks);
        let moves = told.iter().filter(|scene| matches!(scene.line, Line::Disk(_))).count();
        assert_eq!(moves, (1 << disks) - 1, "the fewest that there can be");
        for scene in &told {
            let disks: Vec<_> = scene.tokens.iter().filter(|token| token.key < 100).collect();
            for one in &disks {
                for other in &disks {
                    let is_over = one.place[0] == other.place[0] && one.place[1] < other.place[1];
                    assert!(!is_over || one.key < other.key, "a large one over a small one");
                }
            }
        }
        let place = last(&told).tokens.iter().filter(|token| token.key < 100);
        assert!(place.map(|token| token.place[0]).all(|x| x > 80.0));
    }
    for size in [4, 5] {
        let told = told(StoryKind::Queens, &[], size);
        let queens = last(&told).tokens.iter().filter(|token| token.key < 100);
        let queens: Vec<_> = queens.map(|token| token.place).collect();
        assert_eq!(queens.len(), usize::from(size));
        for (index, one) in queens.iter().enumerate() {
            for other in &queens[index + 1..] {
                let [x, y] = [(one[0] - other[0]).abs(), (one[1] - other[1]).abs()];
                assert!(x > 1.0 && y > 1.0 && (x - y).abs() > 1.0, "{one:?} sees {other:?}");
            }
        }
    }
}

#[test]
fn an_index_reads_less_and_a_join_keeps_only_the_pairs() {
    let values = [9, 2, 14, 5, 11, 3, 6, 8, 20, 31, 17, 4];
    for target in values {
        let told = told(StoryKind::Index, &values, target);
        let count =
            |is_it: fn(&Line) -> bool| told.iter().filter(|scene| is_it(&scene.line)).count();
        let jumps = count(|line| matches!(line, Line::Jump(_) | Line::Found(_)));
        assert!(jumps <= 4, "{target}: {jumps}");
        assert_eq!(last(&told).line, Line::Found(target.to_string()));
    }
    let none = told(StoryKind::Index, &values, 50);
    assert!(none.iter().any(|scene| scene.line == Line::Scanned("12".into())));
    let join = told(StoryKind::Join, &[], 0);
    let pairs = last(&join).tokens.iter().filter(|token| token.key >= 20);
    assert_eq!(
        pairs.map(|one| one.words.as_str()).collect::<Vec<_>>(),
        ["Ana tea", "Caro bread", "Ana honey"]
    );
}

#[test]
fn the_tree_that_joins_all_costs_the_least() {
    let told = told(StoryKind::Spanning, &[], 0);
    let total = last(&told).tokens.iter().find(|token| token.key == 100).unwrap();
    // 1 + 1 + 2 + 2 + 3 + 5
    assert_eq!(total.words, "14");
    let used = last(&told).links.iter().filter(|link| link.tone == Mood::Done).count();
    assert_eq!(used, 6);
}

#[test]
fn what_goes_in_a_system_only_goes_where_there_is_a_way() {
    for kind in TaleKind::all() {
        let told = told(StoryKind::Tale(kind), &[], 0);
        assert!(told.len() >= 4, "{kind:?}");
        for (step, scene) in told.iter().enumerate() {
            assert_eq!(scene.line, Line::Tale(kind, step as u8));
            let places = scene.tokens.iter().filter(|token| token.key < 100);
            assert!(places.clone().all(|token| token.label.is_some()));
            let going = scene.tokens.iter().filter(|token| token.key >= 100);
            assert!(
                going.clone().all(|token| !token.words.is_empty() || token.figure == Figure::Round)
            );
        }
    }
}
