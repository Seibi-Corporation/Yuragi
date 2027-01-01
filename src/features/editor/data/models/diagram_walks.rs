//! The widgets that go through their states by themselves.

use std::sync::Arc;

use super::{BlockKind, Diagram, Effect, Event, ObjectId, Script};

impl Script {
    /// It starts alone, and it takes its widget through all its states.
    #[must_use]
    pub fn is_walk(&self) -> bool {
        let mut walks = false;
        self.visit(&mut |block| {
            walks |= matches!(block.kind, BlockKind::Do { effect: Effect::EachState { .. }, .. });
        });
        walks && self.when == Event::Started
    }
}

impl Diagram {
    /// This shape is part of an open template: its parts are taken one by one.
    #[must_use]
    pub fn is_open(&self, id: ObjectId) -> bool {
        let mut walks = self.scripts().iter().filter(|script| script.is_walk()).peekable();
        if walks.peek().is_none() {
            return false;
        }
        let group = self.group_of(id);
        group.len() > 1 && walks.any(|script| group.contains(&script.source))
    }

    /// Before some parts go away, another one of their widget takes what makes
    /// it move.
    pub fn hand_over(&mut self, leaving: &[ObjectId]) {
        let walks = self.scripts().iter().enumerate();
        let walks = walks.filter(|(_, one)| one.is_walk() && leaving.contains(&one.source));
        let heirs: Vec<_> = walks
            .filter_map(|(index, script)| {
                let group = self.group_of(script.source);
                let heir = group.into_iter().find(|id| !leaving.contains(id))?;
                Some((index, script.source, heir))
            })
            .collect();
        for (index, was, heir) in heirs {
            let scripts = Arc::make_mut(&mut self.scripts);
            let Some(script) = scripts.get_mut(index) else { continue };
            script.source = heir;
            script.visit_mut(&mut |block| {
                block.kind.rename(&|id| Some(if id == was { heir } else { id }));
            });
        }
    }

    /// The copies of some parts do not move the widget too.
    pub(super) fn forget_walks(&mut self, copies: &[ObjectId]) {
        let is_one = |script: &Script| script.is_walk() && copies.contains(&script.source);
        if self.scripts().iter().any(is_one) {
            Arc::make_mut(&mut self.scripts).retain(|script| !is_one(script));
        }
    }
}
