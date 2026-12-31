use std::f64::consts::TAU;

use egui::{Rect, pos2, vec2};
use yuragi::core::theme::{YuragiDrops, YuragiMotion, YuragiTheme};

#[test]
fn the_drops_go_round_without_a_jump() {
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 600.0));
    let whole = 10.0 * TAU / f64::from(YuragiMotion::DRIFT);
    let turns = [whole - 0.001, whole + 0.001].map(YuragiDrops::turn);
    for drop in YuragiDrops::of(YuragiTheme::Light) {
        let [before, after] = turns.map(|turn| drop.circles(area, turn));
        for (before, after) in before.iter().zip(after) {
            assert!(before.0.distance(after.0) < 1.0, "{drop:?}: {before:?}, {after:?}");
        }
    }
}
