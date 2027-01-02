use serde::{Deserialize, Serialize};

/// Something to do, and how many days it takes.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Task {
    pub name: String,
    /// Without days, it is a moment: something is delivered.
    pub days: u16,
    /// The place of the one that has to be done before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<usize>,
    /// How much is done, up to 100.
    #[serde(default, skip_serializing_if = "is_none_done")]
    pub done: u8,
}

/// The tasks of a project. When each one begins comes from the one before it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Plan {
    pub tasks: Vec<Task>,
    /// The ones that cannot be late are marked.
    #[serde(default)]
    pub is_marked: bool,
    /// It is drawn by itself while the diagram is used, again and again.
    #[serde(default)]
    pub repeats: bool,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde")]
const fn is_none_done(done: &u8) -> bool {
    *done == 0
}

impl Plan {
    pub const MOST: usize = 60;
    pub const LONGEST: u16 = 999;
    pub const DONE: u8 = 100;
    /// The longest name, in letters.
    pub const LETTERS: usize = 80;

    /// One task for each line, one after another.
    #[must_use]
    pub fn of(names: &str) -> Self {
        let tasks = names.lines().take(Self::MOST).enumerate().map(|(index, name)| Task {
            name: name.to_owned(),
            days: FIRST_DAYS[index % FIRST_DAYS.len()],
            after: index.checked_sub(1),
            done: 0,
        });
        Self { tasks: tasks.collect(), is_marked: false, repeats: false }
    }

    /// The day before each one begins: the first day is the 1.
    #[must_use]
    pub fn starts(&self) -> Vec<u32> {
        let start = |index: usize| {
            let mut start = 0;
            let mut before = self.tasks.get(index).and_then(|task| task.after);
            // Never more times than tasks there are, whatever a file says.
            for _ in 0..self.tasks.len() {
                let Some(task) = before.and_then(|place| self.tasks.get(place)) else { break };
                start += u32::from(task.days);
                before = task.after;
            }
            start
        };
        (0..self.tasks.len()).map(start).collect()
    }

    /// How many days it is all. Never none, to divide by them.
    #[must_use]
    pub fn days(&self) -> u32 {
        let ends = self.starts().into_iter().zip(&self.tasks);
        ends.map(|(start, task)| start + u32::from(task.days)).max().unwrap_or_default().max(1)
    }

    /// The ones that, a day late, make everything end a day later.
    #[must_use]
    pub fn urgent(&self) -> Vec<bool> {
        let mut urgent = vec![false; self.tasks.len()];
        let (starts, end) = (self.starts(), self.days());
        for (index, task) in self.tasks.iter().enumerate() {
            if starts[index] + u32::from(task.days) != end {
                continue;
            }
            let mut place = Some(index);
            while let Some(one) = place.filter(|one| urgent.get(*one) == Some(&false)) {
                urgent[one] = true;
                place = self.tasks[one].after;
            }
        }
        urgent
    }

    /// `index` can go after `other`, which does not wait for it.
    #[must_use]
    pub fn can_follow(&self, index: usize, other: usize) -> bool {
        let mut place = Some(other);
        for _ in 0..=self.tasks.len() {
            match place {
                Some(one) if one == index => return false,
                Some(one) => place = self.tasks.get(one).and_then(|task| task.after),
                None => return other < self.tasks.len(),
            }
        }
        false
    }

    /// Adds one after the last one, and gives its place.
    pub fn add(&mut self, name: String) -> Option<usize> {
        if self.tasks.len() >= Self::MOST {
            return None;
        }
        let after = self.tasks.len().checked_sub(1);
        self.tasks.push(Task { name, days: FIRST_DAYS[0], after, done: 0 });
        Some(self.tasks.len() - 1)
    }

    /// The ones that waited for it wait for the one before.
    pub fn remove(&mut self, index: usize) {
        if index >= self.tasks.len() {
            return;
        }
        let before = self.tasks.remove(index).after;
        for task in &mut self.tasks {
            let after = if task.after == Some(index) { before } else { task.after };
            task.after = after.map(|place| if place > index { place - 1 } else { place });
        }
    }

    /// Changes the place of two, and who waits for them does not notice.
    pub fn swap(&mut self, one: usize, other: usize) {
        if one.max(other) >= self.tasks.len() {
            return;
        }
        self.tasks.swap(one, other);
        for task in &mut self.tasks {
            task.after = task.after.map(|place| match place {
                place if place == one => other,
                place if place == other => one,
                place => place,
            });
        }
    }

    #[must_use]
    pub fn is_right(&self) -> bool {
        let is_right = |(index, task): (usize, &Task)| {
            task.days <= Self::LONGEST
                && task.done <= Self::DONE
                && task.name.chars().count() <= Self::LETTERS
                && task.after.is_none_or(|after| self.can_follow(index, after))
        };
        self.tasks.len() <= Self::MOST && self.tasks.iter().enumerate().all(is_right)
    }
}

/// The days of the first tasks, until the person says others.
const FIRST_DAYS: [u16; 4] = [3, 4, 6, 2];
