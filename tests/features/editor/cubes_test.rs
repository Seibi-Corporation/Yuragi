//! The blocks with energy: what each one does with the ones that touch it.

use yuragi::features::editor::{CubeKind, CubeNews, Diagram, ObjectId, World};

use crate::helpers::sample_cubes::world as draw;

struct Table {
    world: World,
    ids: Vec<ObjectId>,
}

impl Table {
    fn new(rows: &[&str]) -> Self {
        let diagram: Diagram = draw(rows);
        let ids = diagram.shapes().iter().map(|shape| shape.id).collect();
        Self { world: World::of(&diagram).unwrap(), ids }
    }

    /// The level of each one, in the order they were written.
    fn levels(&self) -> Vec<u8> {
        self.ids.iter().map(|id| self.world.get(*id).map_or(99, |one| one.level)).collect()
    }

    fn wait(&mut self, ticks: u32) -> Vec<CubeNews> {
        (0..ticks).for_each(|_| self.world.tick());
        self.world.take_news()
    }

    fn press(&mut self, index: usize) {
        self.world.press(self.ids[index]);
    }

    fn cell(&self, index: usize) -> [i32; 2] {
        self.world.get(self.ids[index]).unwrap().cell
    }
}

#[test]
fn the_dust_loses_one_in_each_cell_and_ends() {
    let row = ["L"].into_iter().chain(["d"; 17]).collect::<Vec<_>>().join(" ");
    let mut table = Table::new(&[&row]);
    assert!(table.levels().iter().all(|level| *level == 0));
    table.press(0);
    let expected: Vec<u8> = [15].into_iter().chain((0..=15).rev()).chain([0]).collect();
    assert_eq!(table.levels(), expected);
    table.press(0);
    assert!(table.levels().iter().all(|level| *level == 0), "nothing feeds itself");
}

#[test]
fn a_repeater_gives_all_again_and_takes_its_time() {
    let mut table = Table::new(&["L d d R3> d d R< d"]);
    table.press(0);
    table.wait(2);
    assert_eq!(table.levels()[3..5], [0, 0], "not yet");
    table.wait(1);
    assert_eq!(table.levels()[3..], [15, 15, 14, 0, 0], "and never backwards");
}

#[test]
fn a_block_takes_the_energy_and_glass_does_not() {
    // From a source, a block also feeds the dust. From the dust, only machines.
    let mut table = Table::new(&["L S d d S l", "G . . . . ."]);
    table.press(0);
    assert_eq!(table.levels(), [15, 15, 15, 14, 14, 15, 0]);
    let mut table = Table::new(&["L d S d"]);
    table.press(0);
    assert_eq!(table.levels(), [15, 15, 15, 0], "it does not give to the dust again");
    let mut table = Table::new(&["L G l"]);
    table.press(0);
    assert_eq!(table.levels()[2], 0);
}

#[test]
fn a_torch_is_on_while_what_holds_it_is_off() {
    let mut table = Table::new(&["L S T> d"]);
    table.wait(3);
    assert_eq!(table.levels(), [0, 0, 15, 15]);
    table.press(0);
    table.wait(1);
    assert_eq!(table.levels(), [15, 15, 0, 0]);
    // One that turns itself off is a clock.
    let mut clock = Table::new(&["S T> d", "d d d"]);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..12 {
        clock.wait(1);
        seen.insert(clock.levels()[1]);
    }
    assert_eq!(seen.len(), 2);
}

#[test]
fn a_comparator_compares_or_subtracts() {
    let rows = |way: &str| format!("L d d d C{way} d");
    let side = ". . . . d . . . .";
    let below = ". . . E d . . . .";
    for (way, expected) in [(">", 0), (">-", 0)] {
        let mut table = Table::new(&[&rows(way), side, below]);
        table.press(0);
        table.wait(3);
        assert_eq!(table.levels()[4], expected, "{way}: 13 behind and 14 beside");
    }
    // Weaker beside: 13 behind, 11 beside.
    for (way, expected) in [(">", 13), (">-", 2)] {
        let mut table = Table::new(&[
            &rows(way),
            ". . . . d",
            ". . . . d",
            ". . . . d",
            ". . . . d",
            ". . . E d",
        ]);
        table.press(0);
        table.wait(3);
        assert_eq!(table.levels()[4], expected, "{way}");
    }
}

#[test]
fn what_is_pressed_turns_off_by_itself() {
    let mut table = Table::new(&["B l", "P d"]);
    table.press(0);
    assert_eq!(table.levels()[..2], [15, 15]);
    table.wait(9);
    assert_eq!(table.levels()[0], 15);
    table.wait(4);
    assert_eq!(table.levels()[..2], [0, 0]);
    table.world.hold(table.ids[2], true);
    table.wait(30);
    assert_eq!(table.levels()[2..], [15, 15], "while something is over it");
    table.world.hold(table.ids[2], false);
    table.wait(6);
    assert_eq!(table.levels()[2..], [0, 0]);
}

#[test]
fn a_piston_pushes_and_only_the_sticky_one_pulls() {
    for (kind, back) in [("p", 3), ("s", 2)] {
        let mut table = Table::new(&[&format!("L {kind}> S G . O")]);
        table.press(0);
        let news = table.wait(1);
        assert_eq!([table.cell(2), table.cell(3)], [[3, 0], [4, 0]]);
        assert!(news.contains(&CubeNews::Pushed) && news.contains(&CubeNews::Moved(table.ids[2])));
        table.press(0);
        table.wait(1);
        assert_eq!([table.cell(2), table.cell(3)], [[back, 0], [4, 0]], "{kind}");
    }
    // Nothing moves obsidian, nor more than twelve.
    let mut table = Table::new(&["L p> S O"]);
    table.press(0);
    table.wait(3);
    assert_eq!((table.levels()[1], table.cell(2)), (0, [2, 0]));
    for (count, moves) in [(12, true), (13, false)] {
        let row = ["L", "p>"].into_iter().chain(vec!["S"; count]).collect::<Vec<_>>().join(" ");
        let mut table = Table::new(&[&row]);
        table.press(0);
        table.wait(3);
        assert_eq!(table.levels()[1] > 0, moves, "{count}");
    }
}

#[test]
fn a_note_a_door_and_an_observer_answer_to_a_change() {
    let mut table = Table::new(&["L n", "d D", ". .", "L V< d"]);
    table.press(0);
    let news = table.wait(3);
    assert_eq!(news.iter().filter(|one| matches!(one, CubeNews::Note(12))).count(), 1);
    assert_eq!(table.levels()[3], 15, "the door is open");
    table.press(0);
    assert_eq!(table.levels()[3], 0);
    // It looks at the lever, and tells it behind.
    assert_eq!(table.levels()[5..], [0, 0]);
    table.press(4);
    table.wait(1);
    assert_eq!(table.levels()[5..], [15, 15]);
    table.wait(3);
    assert_eq!(table.levels()[5..], [0, 0], "only for a moment");
}

#[test]
fn dynamite_burns_and_takes_what_is_near() {
    let mut table = Table::new(&["L d X S O S S S", ". . . X . . . ."]);
    table.press(0);
    let news = table.wait(1);
    assert!(news.contains(&CubeNews::Lit));
    table.wait(38);
    assert!(table.levels().iter().all(|level| *level != 99), "not yet");
    let news = table.wait(2);
    assert!(news.contains(&CubeNews::Exploded(table.ids[2])));
    table.wait(6);
    let gone: Vec<_> = table.levels().iter().map(|level| *level == 99).collect();
    // The obsidian and the ones that are far stay. The other dynamite too went.
    assert_eq!(gone, [true, true, true, true, false, true, false, false, true]);
}

#[test]
fn a_loop_of_repeaters_goes_around_and_never_stops_the_app() {
    let mut table = Table::new(&["L R> d d", ". d . d", ". d d R<2"]);
    table.press(0);
    table.wait(200);
    assert!(table.levels().iter().all(|level| *level <= 15));
}

#[test]
fn every_kind_is_in_the_panel_one_time() {
    let all: Vec<_> = CubeKind::all().collect();
    let different: std::collections::BTreeSet<_> = all.iter().copied().collect();
    assert_eq!((all.len(), different.len()), (20, 20));
}
