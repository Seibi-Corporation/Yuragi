use super::super::super::data::models::{
    Animation, BlockKind, Effect, FilmPiece, ObjectId, OwnAnimation, Recipe, Step,
};
use super::super::super::data::services::{MotionProblem, MotionText, copy_of};
use super::{Change, CurveTarget, EditorState};
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiMotion;

/// An animation on the table of its panel. Its points, its fields and its code
/// are the same steps. Nothing outside changes until it is saved.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationEditing {
    pub animation: OwnAnimation,
    pub seconds: f32,
    /// The step of the fields.
    chosen: usize,
    code: String,
    /// What is wrong in the code. The last good steps go on.
    problems: Vec<MotionProblem>,
    /// Who will move with it.
    target: Option<CurveTarget>,
    /// It has had a name, so an empty one is what the person wants.
    is_named: bool,
    /// The other page of the panel.
    pub shows_gestures: bool,
}

impl AnimationEditing {
    #[must_use]
    pub fn new(animation: OwnAnimation, texts: &YuragiTexts) -> Self {
        let code = MotionText::write(&animation, texts);
        let seconds = YuragiMotion::NORMAL;
        Self {
            animation,
            seconds,
            chosen: 0,
            code,
            problems: Vec::new(),
            target: None,
            is_named: false,
            shows_gestures: false,
        }
    }

    /// Opens another one on the same table.
    pub fn load(&mut self, animation: OwnAnimation, texts: &YuragiTexts) {
        let (seconds, target) = (self.seconds, self.target);
        *self = Self { seconds, target, ..Self::new(animation, texts) };
    }

    /// Gives a new one a name that no other has.
    pub fn propose_name(&mut self, name: &str, kept: &[OwnAnimation]) {
        if std::mem::replace(&mut self.is_named, true) || !self.animation.name.is_empty() {
            return;
        }
        let mut proposed = name.to_owned();
        let mut number: u16 = 1;
        while kept.iter().any(|one| one.name == proposed) {
            number += 1;
            proposed = name.to_owned();
            proposed.push(' ');
            proposed.push_str(&number.to_string());
        }
        self.animation.name = proposed;
    }

    #[must_use]
    pub const fn chosen(&self) -> usize {
        self.chosen
    }

    pub fn choose(&mut self, index: usize) {
        self.chosen = index.min(self.animation.steps.len().saturating_sub(1));
    }

    #[must_use]
    pub fn step(&self) -> Option<Step> {
        self.animation.steps.get(self.chosen).copied()
    }

    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    #[must_use]
    pub fn problems(&self) -> &[MotionProblem] {
        &self.problems
    }

    /// What the person wrote. While it has mistakes, the steps stay.
    pub fn set_code(&mut self, code: String) {
        match MotionText::read(&code) {
            Ok(read) => {
                let name = std::mem::take(&mut self.animation.name);
                self.animation = OwnAnimation { name, ..read };
                self.problems.clear();
                self.choose(self.chosen);
            }
            Err(problems) => self.problems = problems,
        }
        self.code = code;
    }

    /// Changes the chosen step. Its moment stays between its neighbors.
    pub fn set_step(&mut self, step: Step, texts: &YuragiTexts) {
        let index = self.chosen;
        let moment = |index: Option<usize>| {
            index.and_then(|index| self.animation.steps.get(index)).map(|step| step.at)
        };
        let gap = YuragiMotion::POINT_STEP;
        let least = moment(index.checked_sub(1)).map_or(0.0, |at| at + gap);
        let most = moment(Some(index + 1)).map_or(1.0, |at| at - gap);
        if let Some(kept) = self.animation.steps.get_mut(index) {
            *kept = Step { at: step.at.min(most).max(least), ..step };
        }
        self.write(texts);
    }

    #[must_use]
    pub fn can_add(&self) -> bool {
        self.animation.steps.len() < OwnAnimation::MOST_STEPS && self.room().is_some()
    }

    /// Adds a step in the middle of what follows the chosen one, or of what
    /// comes before it. It looks as the animation already did there.
    pub fn add_step(&mut self, texts: &YuragiTexts) {
        let Some((index, at)) = self.room().filter(|_| self.can_add()) else { return };
        let step = Step { at, pose: self.animation.pose(at), curve: Step::CURVE };
        self.animation.steps.insert(index, step);
        self.chosen = index;
        self.write(texts);
    }

    fn room(&self) -> Option<(usize, f32)> {
        let steps = &self.animation.steps;
        if steps.is_empty() {
            return Some((0, 0.0));
        }
        let here = steps.get(self.chosen)?.at;
        let after = steps.get(self.chosen + 1).map_or(1.0, |step| step.at);
        let before = self.chosen.checked_sub(1).and_then(|index| steps.get(index));
        let before = before.map_or(0.0, |step| step.at);
        let is_wide = |from: f32, to: f32| to - from > 2.0 * YuragiMotion::POINT_STEP;
        if is_wide(here, after) {
            // At the very end when there is nothing there yet.
            let is_last = self.chosen + 1 == steps.len();
            let at = if is_last { 1.0 } else { f32::midpoint(here, after) };
            return Some((self.chosen + 1, at));
        }
        is_wide(before, here).then(|| (self.chosen, f32::midpoint(before, here)))
    }

    #[must_use]
    pub const fn can_remove(&self) -> bool {
        // With formulas it can go without steps.
        let least = if self.animation.formulas.is_empty() { 1 } else { 0 };
        self.animation.steps.len() > least
    }

    pub fn remove_step(&mut self, texts: &YuragiTexts) {
        if self.can_remove() {
            self.animation.steps.remove(self.chosen);
            self.choose(self.chosen);
            self.write(texts);
        }
    }

    #[must_use]
    pub fn can_save(&self) -> bool {
        !self.animation.name.trim().is_empty() && self.problems.is_empty()
    }

    pub fn set_repeats(&mut self, repeats: u8, texts: &YuragiTexts) {
        self.animation.repeats = repeats.clamp(1, OwnAnimation::MOST_REPEATS);
        self.write(texts);
    }

    fn write(&mut self, texts: &YuragiTexts) {
        self.code = MotionText::write(&self.animation, texts);
        self.problems.clear();
    }
}

impl EditorState {
    #[must_use]
    pub const fn animation_editing(&self) -> Option<&AnimationEditing> {
        self.animation_editing.as_ref()
    }

    pub const fn animation_editing_mut(&mut self) -> Option<&mut AnimationEditing> {
        self.animation_editing.as_mut()
    }

    pub fn cancel_animation(&mut self) {
        self.animation_editing = None;
    }

    /// Opens the panel, with the animation of someone or with a new one.
    pub fn edit_animation(&mut self, target: Option<CurveTarget>, texts: &YuragiTexts) {
        let used = target.and_then(|target| self.animation_of(target));
        let own = used.and_then(|used| self.diagram.animations().get(&used.own()?).cloned());
        let recipe = used.map_or(Recipe::Pop, |used| used.recipe);
        let own = own.unwrap_or_else(|| copy_of(recipe));
        let seconds = used.map_or(YuragiMotion::NORMAL, |used| used.seconds);
        let editing = AnimationEditing::new(own, texts);
        self.animation_editing = Some(AnimationEditing { seconds, target, ..editing });
    }

    fn animation_of(&self, target: CurveTarget) -> Option<Animation> {
        match target {
            CurveTarget::Entrance(id) => self.diagram.shape(id)?.entrance,
            CurveTarget::Film(FilmPiece::Clip(object, id)) => {
                self.diagram.film().track(object)?.clip(id).map(|clip| clip.animation)
            }
            CurveTarget::Film(_) => None,
            CurveTarget::Block(id) => {
                self.diagram.block(id).and_then(|block| block.kind.animation()).copied()
            }
        }
    }

    /// Closes the panel and gives back what it had, to keep it. Who moves with
    /// that animation changes in one step.
    pub fn save_animation(&mut self) -> Option<OwnAnimation> {
        let editing = self.animation_editing.take()?;
        let mut animation = editing.animation;
        animation.name = animation.name.trim().to_owned();
        self.history.close_step();
        if let Some(target) = editing.target {
            self.use_animation(target, &animation, Some(editing.seconds));
        } else if self.diagram.animations().values().any(|kept| kept.name == animation.name) {
            self.change(None, |diagram| diagram.keep_animation(&animation));
        }
        Some(animation)
    }

    /// Someone moves with an animation of the person from now on.
    pub fn use_animation(
        &mut self,
        target: CurveTarget,
        animation: &OwnAnimation,
        seconds: Option<f32>,
    ) {
        let was = self.animation_of(target);
        let seconds = seconds.or(was.map(|was| was.seconds)).unwrap_or(YuragiMotion::NORMAL);
        // The curves are in its steps.
        let curve = YuragiCurve::LINEAR;
        if let CurveTarget::Film(piece) = target {
            let recipe = Recipe::Own(self.keep_own(animation));
            self.select_piece(Some(piece));
            self.change_clip(|clip| {
                clip.animation = Animation { curve, ..Animation::new(recipe, seconds) };
            });
            return;
        }
        let (change, id): (Change, ObjectId) = match target {
            CurveTarget::Film(_) => return,
            CurveTarget::Entrance(id) => (Change::Entrance(id), id),
            CurveTarget::Block(id) => (Change::Block(id), id),
        };
        self.change(Some(change), |diagram| {
            let recipe = Recipe::Own(diagram.keep_animation(animation));
            let used = Animation { curve, ..Animation::new(recipe, seconds) };
            match target {
                CurveTarget::Film(_) => {}
                CurveTarget::Entrance(_) => {
                    if let Some(shape) = diagram.shape_mut(id) {
                        shape.entrance = Some(used);
                    }
                }
                CurveTarget::Block(_) => {
                    let mut kind = diagram.block(id).map(|block| block.kind.clone());
                    if let Some(BlockKind::Do { effect, .. }) = &mut kind {
                        *effect = Effect::Animate(used);
                    }
                    if let Some(kind) = kind {
                        diagram.set_block(id, kind);
                    }
                }
            }
        });
        if let CurveTarget::Entrance(id) = target
            && let Some(used) = self.animation_of(target)
        {
            self.preview(id, used);
        }
    }
}
