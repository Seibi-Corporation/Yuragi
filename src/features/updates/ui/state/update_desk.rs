use egui::Context;

use super::super::super::data::models::{News, Reminder, Version};
use super::super::super::data::repositories::UpdateRepository;
use crate::core::errors::Failure;
use crate::core::theme::YuragiBrand;

/// How far an update is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UpdateStage {
    /// There is nothing to say.
    #[default]
    Quiet,
    /// There is a new one, and the person chooses.
    Offered,
    Bringing,
    /// It is here, and the app has to close.
    Ready,
}

/// The new version while the app is open.
#[derive(Default)]
pub struct UpdateDesk {
    /// Without it, the app never looks.
    repository: Option<Box<dyn UpdateRepository>>,
    /// When it looked the last time.
    looked: Option<u64>,
    /// It was when the app opened.
    is_opening: bool,
    news: News,
    stage: UpdateStage,
    is_mandatory: bool,
    failure: Option<Failure>,
    /// The person said that the app can close.
    wants_restart: bool,
}

impl UpdateDesk {
    #[must_use]
    pub fn new(repository: Box<dyn UpdateRepository>) -> Self {
        Self { repository: Some(repository), ..Self::default() }
    }

    #[must_use]
    pub const fn stage(&self) -> UpdateStage {
        self.stage
    }

    #[must_use]
    pub const fn news(&self) -> &News {
        &self.news
    }

    /// The app cannot be used until it is updated.
    #[must_use]
    pub const fn is_mandatory(&self) -> bool {
        self.is_mandatory
    }

    #[must_use]
    pub const fn failure(&self) -> Option<Failure> {
        self.failure
    }

    /// It is not installed: the person brings the new one from the page.
    #[must_use]
    pub fn is_by_hand(&self) -> bool {
        self.repository.as_ref().is_some_and(|one| !one.can_install())
    }

    /// Looks when the app opens, and each day while it stays open.
    pub fn go_on(&mut self, ctx: &Context) {
        let Some(repository) = &mut self.repository else { return };
        match self.stage {
            UpdateStage::Quiet => {
                let now = repository.now();
                if self.looked.is_none_or(|looked| Reminder::tomorrow(looked).is_time(now)) {
                    self.is_opening = self.looked.is_none();
                    self.looked = Some(now);
                    repository.look(ctx);
                }
                // Without internet nothing is said, and the app goes on.
                let Some(Ok((news, is_mandatory))) = repository.found(ctx) else { return };
                let version = Version::read(&news.version);
                if version <= Version::read(YuragiBrand::VERSION) {
                    return;
                }
                // It never stops somebody in the middle of their work: only
                // when the app opens.
                self.is_mandatory = is_mandatory && self.is_opening;
                if self.is_mandatory || repository.reminder().is_time(now) {
                    self.news = news;
                    self.stage = UpdateStage::Offered;
                }
            }
            UpdateStage::Bringing => match repository.brought(&self.news) {
                Some(Ok(())) => self.stage = UpdateStage::Ready,
                Some(Err(failure)) => {
                    self.failure = Some(failure);
                    self.stage = UpdateStage::Offered;
                }
                None => {}
            },
            UpdateStage::Offered | UpdateStage::Ready => {}
        }
    }

    pub fn bring(&mut self, ctx: &Context) {
        if let Some(repository) = &mut self.repository {
            self.failure = None;
            self.stage = UpdateStage::Bringing;
            repository.bring(ctx);
        }
    }

    /// Nothing more today. Tomorrow it says it again.
    pub fn later(&mut self) {
        if self.is_mandatory {
            return;
        }
        if let Some(repository) = &self.repository {
            // If it cannot be kept, it only says it again sooner.
            let _ = repository.remember(Reminder::tomorrow(repository.now()));
        }
        self.stage = UpdateStage::Quiet;
    }

    /// The app closes, and the new one opens.
    pub const fn restart(&mut self) {
        self.wants_restart = true;
    }

    /// The person went on with their work instead of closing.
    pub const fn stay(&mut self) {
        self.wants_restart = false;
    }

    #[must_use]
    pub const fn is_restarting(&self) -> bool {
        self.wants_restart
    }

    /// The app is closing: now its file can be changed.
    pub fn finish(&self) {
        if self.wants_restart
            && self.stage == UpdateStage::Ready
            && let Some(repository) = &self.repository
        {
            // The window is not there any more to say that it failed. The next
            // time that the app opens, it offers it again.
            let _ = repository.install();
        }
    }
}
