use super::super::models::{Block, BlockKind, Condition, ObjectId, Script};

/// A script that has begun and has not ended.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub script: ObjectId,
    pub source: ObjectId,
    /// When its next piece can go.
    pub wakes: f64,
    /// The lists it is inside of, from the outside in.
    lists: Vec<List>,
    /// It goes through the states of a widget.
    is_walking: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct List {
    blocks: Vec<Block>,
    next: usize,
    left: Left,
}

/// How many more times a list goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Left {
    Times(u16),
    Forever,
}

/// What a script asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// A piece that does something.
    Do(BlockKind),
    Wait(f32),
    /// A turn that goes on forever ended: the rest goes in the next frame, or
    /// it would never let anything be seen.
    Rest,
    End,
}

impl Run {
    #[must_use]
    pub fn of(script: &Script, now: f64) -> Self {
        let list = List { blocks: script.blocks.clone(), next: 0, left: Left::Times(0) };
        Self {
            script: script.id,
            source: script.source,
            wakes: now,
            lists: vec![list],
            is_walking: false,
        }
    }

    #[must_use]
    pub const fn is_walking(&self) -> bool {
        self.is_walking
    }

    /// Does some pieces so many times before what comes next.
    pub fn walk(&mut self, pieces: [BlockKind; 2], times: u16) {
        let Some(more) = times.checked_sub(1) else { return };
        let blocks = pieces.map(|kind| Block { id: ObjectId::default(), kind }).to_vec();
        self.lists.push(List { blocks, next: 0, left: Left::Times(more) });
        self.is_walking = true;
    }

    /// Goes to the next piece that asks for something.
    pub fn step(&mut self, is_true: impl Fn(Condition) -> bool) -> Step {
        loop {
            let Some(list) = self.lists.last_mut() else { return Step::End };
            let Some(block) = list.blocks.get(list.next) else {
                list.next = 0;
                match &mut list.left {
                    Left::Forever => return Step::Rest,
                    Left::Times(0) => {
                        self.lists.pop();
                    }
                    Left::Times(left) => *left -= 1,
                }
                continue;
            };
            list.next += 1;
            let (blocks, left) = match &block.kind {
                BlockKind::Wait { seconds } => return Step::Wait(*seconds),
                BlockKind::Repeat { times, blocks } => (blocks, Left::Times(times - 1)),
                BlockKind::Forever { blocks } => (blocks, Left::Forever),
                BlockKind::If { condition, blocks, otherwise } => {
                    let chosen =
                        if is_true(*condition) { Some(blocks) } else { otherwise.as_ref() };
                    let Some(chosen) = chosen else { continue };
                    (chosen, Left::Times(0))
                }
                kind => return Step::Do(kind.clone()),
            };
            let list = List { blocks: blocks.clone(), next: 0, left };
            self.lists.push(list);
        }
    }
}
