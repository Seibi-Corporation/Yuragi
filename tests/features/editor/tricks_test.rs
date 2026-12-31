//! The movements that break a figure, draw it, or make something come out.

use std::collections::HashSet;

use egui::{Color32, Mesh, Rect, Vec2, pos2, vec2};
use yuragi::core::l10n::AppLanguage;
use yuragi::core::motion::YuragiCurve;
use yuragi::features::editor::{
    Animation, Cells, Pose, Recipe, Trick, TrickKind, TrickWay, cut, particles, piece,
};

const HALF: Vec2 = vec2(70.0, 40.0);

fn pieces() -> impl Iterator<Item = TrickKind> {
    TrickKind::ALL.into_iter().filter(|kind| kind.way() == TrickWay::Pieces)
}

fn is_whole(kind: TrickKind, done: f32) -> bool {
    Cells::of(kind, HALF).into_iter().all(|cell| {
        let piece = piece(Trick { kind, done, whole: None }, cell, HALF);
        let is_there = cell.corners.iter().all(|one| (piece.at(*one) - *one).length() < 0.2);
        is_there && piece.opacity > 0.99
    })
}

#[test]
fn every_movement_has_its_own_name() {
    for language in AppLanguage::ALL {
        let names: HashSet<_> =
            Recipe::ALL.map(|recipe| recipe.name(language.texts())).into_iter().collect();
        assert_eq!(names.len(), Recipe::ALL.len(), "{language:?}");
    }
}

#[test]
fn a_broken_figure_is_whole_again() {
    for kind in pieces() {
        assert!(is_whole(kind, 1.0), "{kind:?}");
        assert!(!is_whole(kind, 0.5), "{kind:?}");
    }
}

#[test]
fn nothing_jumps_while_it_moves() {
    const STEPS: u16 = 400;
    // An interference jumps on purpose, a little.
    for kind in pieces().filter(|kind| *kind != TrickKind::Glitch) {
        for cell in Cells::of(kind, HALF).into_iter().step_by(5) {
            let at = |step: u16| {
                let done = f32::from(step) / f32::from(STEPS);
                let piece = piece(Trick { kind, done, whole: None }, cell, HALF);
                (piece.at(cell.corners[0]), piece.opacity)
            };
            for step in 1..=STEPS {
                let ((was, seen), (is, sees)) = (at(step - 1), at(step));
                if seen.max(sees) <= 0.0 {
                    continue;
                }
                assert!((is - was).length() < HALF.length() * 0.08, "{kind:?} at {step}");
                let is_open = kind == TrickKind::Blinds;
                assert!(is_open || (seen - sees).abs() < 0.08, "{kind:?} at {step}");
            }
        }
    }
}

#[test]
fn the_cells_cover_the_figure_and_the_cut_loses_nothing() {
    let frame = Rect::from_center_size(pos2(200.0, 100.0), HALF * 2.0);
    let mut mesh = Mesh::default();
    mesh.add_colored_rect(frame, Color32::from_rgb(200, 40, 20));
    let area = |mesh: &Mesh| -> f32 {
        let corner = |index: u32| mesh.vertices[index as usize].pos;
        let of = |one: &[u32]| {
            let [a, b, c] = [corner(one[0]), corner(one[1]), corner(one[2])];
            ((b - a).x * (c - a).y - (b - a).y * (c - a).x).abs() / 2.0
        };
        mesh.indices.chunks(3).map(of).sum()
    };
    for kind in pieces() {
        let parts = Cells::of(kind, HALF);
        let parts: Vec<_> = parts.iter().map(|cell| cut(&mesh, frame.center(), cell)).collect();
        let all: f32 = parts.iter().map(area).sum();
        assert!((all - frame.area()).abs() < frame.area() * 0.001, "{kind:?}: {all}");
        let colors = parts.iter().flat_map(|part| &part.vertices).map(|one| one.color);
        assert!(colors.into_iter().all(|color| color == Color32::from_rgb(200, 40, 20)));
    }
}

#[test]
fn what_comes_out_begins_and_ends_with_nothing() {
    for kind in TrickKind::ALL.into_iter().filter(|kind| kind.way() == TrickWay::Particles) {
        let light =
            |done: f32| -> f32 { particles(kind, HALF, done).iter().map(|one| one.opacity).sum() };
        assert!(light(0.0) < 0.05 && light(1.0) < 0.05, "{kind:?}");
        assert!(light(0.4) > 3.0, "{kind:?}");
        let all = (0..=50_u8).flat_map(|step| particles(kind, HALF, f32::from(step) / 50.0));
        for one in all {
            assert!(one.at.is_finite() && one.size >= 0.0 && one.size < 200.0, "{kind:?}");
            assert!((0.0..=1.0).contains(&one.opacity), "{kind:?}");
        }
        assert_eq!(particles(kind, HALF, 0.3), particles(kind, HALF, 0.3), "always the same");
    }
}

#[test]
fn whatever_goes_away_is_not_seen_at_the_end() {
    for recipe in Recipe::ALL {
        let animation = Animation { curve: YuragiCurve::LINEAR, ..Animation::new(recipe, 1.0) };
        let Recipe::Trick(kind) = recipe else { continue };
        let pose = Pose::leaving(&animation, 1.0);
        let is_gone = match kind.way() {
            TrickWay::Particles | TrickWay::Mark => pose.opacity <= 0.0,
            TrickWay::Pieces if matches!(kind, TrickKind::Ripple | TrickKind::Glitch) => true,
            TrickWay::Pieces => {
                let trick = pose.trick.unwrap();
                Cells::of(kind, HALF).iter().all(|cell| piece(trick, *cell, HALF).opacity < 0.05)
            }
            TrickWay::Draw | TrickWay::Write => pose.trick.unwrap().done <= 0.0,
        };
        assert!(is_gone, "{kind:?}");
    }
}

/// WCAG 2.3.1.
#[test]
fn no_trick_flashes() {
    for kind in pieces() {
        for cell in Cells::of(kind, HALF).into_iter().step_by(7) {
            let light = |step: u16| {
                piece(Trick { kind, done: f32::from(step) / 200.0, whole: None }, cell, HALF)
                    .opacity
            };
            let falls = (1..200).filter(|step| light(*step) < light(step - 1) - 0.01).count();
            assert_eq!(falls, 0, "{kind:?} only comes in");
        }
    }
}
