use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use super::{BlockKind, Diagram, Effect, KeptNoise, Noise, NoiseId, Script, Sound, SoundClip};

/// The sounds of a person that the rules of a diagram use. They go with it, as
/// its animations do.
impl Diagram {
    #[must_use]
    pub fn noises(&self) -> &BTreeMap<NoiseId, KeptNoise> {
        &self.noises
    }

    /// The number of one that is the same, or a new one.
    pub fn keep_noise(&mut self, name: &str, sound: &Sound) -> NoiseId {
        if let Some((id, _)) = self.noises.iter().find(|(_, kept)| kept.sound == *sound) {
            return *id;
        }
        let id = NoiseId(self.noises.keys().last().map_or(0, |id| id.0.saturating_add(1)));
        let name = name.chars().take(SoundClip::MOST_NAME / 4).collect();
        Arc::make_mut(&mut self.noises).insert(id, KeptNoise { name, sound: sound.clone() });
        id
    }

    /// The ones of a file. Says if they are all that the rules need.
    pub fn set_noises(&mut self, noises: BTreeMap<NoiseId, KeptNoise>) -> bool {
        let is_right = used(&self.scripts).iter().all(|id| noises.contains_key(id))
            && noises.values().all(|kept| kept.name.len() <= SoundClip::MOST_NAME);
        if is_right {
            self.noises = Arc::new(noises);
        }
        is_right
    }

    /// Brings the ones of another diagram, and says which number each one has
    /// here.
    pub(super) fn bring_noises(&mut self, other: &Self) -> BTreeMap<NoiseId, NoiseId> {
        let all = other.noises.iter();
        all.map(|(id, kept)| (*id, self.keep_noise(&kept.name, &kept.sound))).collect()
    }

    pub(super) fn forget_noises(&mut self) {
        let used = used(&self.scripts);
        if used.len() < self.noises.len() {
            Arc::make_mut(&mut self.noises).retain(|id, _| used.contains(id));
        }
    }
}

fn used(scripts: &[Script]) -> HashSet<NoiseId> {
    let mut used = HashSet::new();
    for script in scripts {
        script.visit(&mut |block| {
            if let BlockKind::Do { effect: Effect::Sound { noise: Noise::Own(id), .. }, .. } =
                block.kind
            {
                used.insert(id);
            }
        });
    }
    used
}

impl Script {
    /// The same with other numbers for its sounds.
    pub(super) fn rename_noises(&mut self, new: &BTreeMap<NoiseId, NoiseId>) {
        self.visit_mut(&mut |block| {
            if let BlockKind::Do { effect: Effect::Sound { noise: Noise::Own(id), .. }, .. } =
                &mut block.kind
            {
                *id = new.get(id).copied().unwrap_or(*id);
            }
        });
    }
}
