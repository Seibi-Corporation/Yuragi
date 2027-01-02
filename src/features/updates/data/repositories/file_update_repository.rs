use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use egui::Context;
use sha2::{Digest as _, Sha256};

use super::super::models::{News, Reminder, Rule};
use super::UpdateRepository;
use crate::core::constants::{FileNames, WebPlaces};
use crate::core::errors::Failure;
use crate::core::platform::Downloader;
use crate::core::storage::{JsonFile, SafeFile};

/// The page of the app in the internet, and a folder of the computer.
pub struct FileUpdateRepository {
    downloader: Box<dyn Downloader>,
    folder: Option<PathBuf>,
    /// Came first: then it asks if it is mandatory.
    news: Option<News>,
}

impl FileUpdateRepository {
    #[must_use]
    pub fn new(downloader: Box<dyn Downloader>, folder: Option<PathBuf>) -> Self {
        Self { downloader, folder, news: None }
    }

    fn place(&self, name: &str) -> Result<PathBuf, Failure> {
        self.folder.as_ref().map(|folder| folder.join(name)).ok_or(Failure::Storage)
    }

    fn keep(&self, news: &News, bytes: &[u8]) -> Result<(), Failure> {
        // Changed on its way, or of another version: it is never opened.
        if fingerprint(bytes) != news.sha256.to_lowercase() {
            return Err(Failure::NoInternet);
        }
        SafeFile::write(&self.place(FileNames::INSTALLER)?, bytes)
    }
}

impl UpdateRepository for FileUpdateRepository {
    fn look(&mut self, ctx: &Context) {
        self.news = None;
        self.downloader.start(ctx, WebPlaces::NEWS);
    }

    fn found(&mut self, ctx: &Context) -> Option<Result<(News, bool), Failure>> {
        let answer = self.downloader.answer()?;
        if let Some(news) = self.news.take() {
            // Without an answer, nobody is forced.
            let rule = answer.ok().and_then(|bytes| serde_json::from_slice::<Rule>(&bytes).ok());
            return Some(Ok((news, rule.unwrap_or_default().mandatory)));
        }
        match answer.map(|bytes| serde_json::from_slice(&bytes)) {
            Ok(Ok(news)) => {
                self.news = Some(news);
                self.downloader.start(ctx, WebPlaces::RULE);
            }
            Ok(Err(_)) => return Some(Err(Failure::Unreadable)),
            Err(failure) => return Some(Err(failure)),
        }
        None
    }

    fn bring(&mut self, ctx: &Context) {
        self.downloader.start(ctx, WebPlaces::INSTALLER);
    }

    fn brought(&mut self, news: &News) -> Option<Result<(), Failure>> {
        let answer = self.downloader.answer()?;
        Some(answer.and_then(|bytes| self.keep(news, &bytes)))
    }

    fn can_install(&self) -> bool {
        let app = std::env::current_exe().ok();
        let beside = app.and_then(|app| app.parent().map(|one| one.join(FileNames::UNINSTALLER)));
        cfg!(windows) && beside.is_some_and(|file| file.exists())
    }

    fn install(&self) -> Result<(), Failure> {
        let installer = self.place(FileNames::INSTALLER)?;
        let words =
            FileNames::INSTALLER_WORDS.map(|word| ['/'.to_string().as_str(), word].concat());
        let started = Command::new(installer).args(words).spawn();
        started.map(|_| ()).map_err(|_| Failure::Storage)
    }

    fn reminder(&self) -> Reminder {
        let read = |path: PathBuf| JsonFile::read(&path);
        self.place(FileNames::REMINDER).and_then(read).ok().flatten().unwrap_or_default()
    }

    fn remember(&self, reminder: Reminder) -> Result<(), Failure> {
        JsonFile::write(&self.place(FileNames::REMINDER)?, &reminder)
    }

    fn now(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
    }
}

/// The SHA-256 of a file, as it is always written.
fn fingerprint(bytes: &[u8]) -> String {
    let digits = Sha256::digest(bytes).into_iter().flat_map(|byte| [byte >> 4, byte & 15]);
    digits.filter_map(|digit| char::from_digit(u32::from(digit), 16)).collect()
}
