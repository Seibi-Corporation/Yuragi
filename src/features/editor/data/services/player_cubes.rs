//! The blocks with energy of a diagram, while it is used.

use egui::Rect;

use super::super::models::{
    Animation, Cube, CubeKind, Event, Noise, ObjectId, ReadyNoise, Recipe, Shape, TrickKind,
};
use super::cubes::{CubeNews, World, corner_of};
use super::player::{Cue, Happened, Player};
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiMotion;

/// The most that the world goes on between two frames. The rest is left: a
/// window that slept does not wake up in a hurry.
const MOST_TICKS: u32 = 20;

impl Player {
    #[must_use]
    pub const fn world(&self) -> Option<&World> {
        self.world.as_ref()
    }

    /// What a cube is now: a repeater can have been set while it is used.
    #[must_use]
    pub fn is_held_cube(shape: &Shape) -> bool {
        shape.cube.is_some_and(|cube| cube.kind == CubeKind::Plate)
    }

    pub(super) fn run_cubes(&mut self) {
        let Some(world) = &self.world else { return };
        let goal = (self.now * YuragiMotion::CUBE_TICKS) as u64;
        let behind = goal.saturating_sub(self.cube_clock);
        if behind > u64::from(MOST_TICKS) {
            self.cube_clock = goal - u64::from(MOST_TICKS);
        }
        let mut is_changed = world.now() == 0;
        while self.cube_clock < goal {
            self.cube_clock += 1;
            if let Some(world) = &mut self.world {
                world.tick();
                is_changed = true;
            }
        }
        if is_changed {
            self.show_cubes();
        }
    }

    pub(super) fn press_cube(&mut self, id: ObjectId) {
        if let Some(world) = &mut self.world {
            world.press(id);
            self.show_cubes();
        }
    }

    pub(super) fn hold_cube(&mut self, id: ObjectId, is_down: bool) {
        if let Some(world) = &mut self.world {
            world.hold(id, is_down);
            self.show_cubes();
        }
    }

    /// Takes what the world has to the diagram, and what the rest of the
    /// diagram gives to the world.
    pub(super) fn show_cubes(&mut self) {
        let outside = self.gives_to_cubes();
        let Some(world) = &mut self.world else { return };
        world.set_outside(outside);
        let news = world.take_news();
        let living: Vec<_> = world.living.iter().map(|(id, one)| (*id, *one)).collect();
        for one in news {
            self.tell_news(one);
        }
        let mut happened = Vec::new();
        for (id, one) in living {
            let Some(shape) = self.diagram.shape_mut(id) else { continue };
            shape.cube = Some(one.cube);
            let level = f32::from(one.level) / f32::from(Cube::FULL) * Shape::FULL;
            happened.extend(changed(shape, level));
        }
        self.answer(happened);
    }

    fn gives_to_cubes(&self) -> std::collections::BTreeSet<ObjectId> {
        let joined = self.diagram.connectors().iter().filter(|one| {
            let is_cube = |id| self.diagram.shape(id).is_some_and(|shape| shape.cube.is_some());
            let is_on = self.diagram.shape(one.from).is_some_and(Shape::is_on);
            is_on && !is_cube(one.from) && is_cube(one.to)
        });
        joined.map(|one| one.to).collect()
    }

    fn tell_news(&mut self, one: CubeNews) {
        let sound = |kind, volume| Cue::Sound { noise: Noise::Ready(kind), volume };
        let (quiet, loud) = (YuragiMotion::CUBE_VOLUME, Noise::VOLUME);
        match one {
            CubeNews::Moved(id) => {
                let Some(cell) = self.world.as_ref().and_then(|world| world.get(id)) else {
                    return;
                };
                let corner = corner_of(cell.cell);
                if let Some(shape) = self.diagram.shape_mut(id) {
                    let from = shape.frame;
                    shape.frame = Rect::from_min_size(corner, from.size());
                    let (seconds, curve) = (YuragiMotion::PISTON, YuragiCurve::EASE_IN_OUT);
                    self.cues.push(Cue::Move { id, from, seconds, curve });
                }
            }
            CubeNews::Note(step) => self.cues.push(Cue::Note(step)),
            CubeNews::Pushed => self.cues.push(sound(ReadyNoise::Clack, quiet)),
            CubeNews::Clicked => self.cues.push(sound(ReadyNoise::Click, quiet)),
            CubeNews::Lit => self.cues.push(sound(ReadyNoise::Steam, quiet)),
            CubeNews::Exploded(id) => {
                self.cues.push(sound(ReadyNoise::Boom, loud));
                self.blow(id);
            }
            CubeNews::Broken(id) => self.blow(id),
        }
    }

    /// It is not there any more, and it is seen in pieces.
    fn blow(&mut self, id: ObjectId) {
        if let Some(shape) = self.diagram.shape(id) {
            let blast = Recipe::Trick(TrickKind::Explode);
            let blast = Animation::new(blast, YuragiMotion::BLAST);
            self.cues.push(Cue::Leave { was: Box::new(shape.clone()), animation: blast });
        }
        self.hidden.insert(id);
    }
}

fn changed(shape: &mut Shape, level: f32) -> Vec<Happened> {
    let (id, was_on, before) = (shape.id, shape.is_on(), shape.level);
    if (level - before).abs() < f32::EPSILON {
        return Vec::new();
    }
    shape.level = level;
    let mut happened = vec![(id, Event::Changed)];
    match (was_on, shape.is_on()) {
        (false, true) => happened.push((id, Event::TurnedOn)),
        (true, false) => happened.push((id, Event::TurnedOff)),
        _ => {}
    }
    happened
}
