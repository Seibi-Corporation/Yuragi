//! What comes from the page of the app, and what is not trusted.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use egui::Context;
use yuragi::core::errors::Failure;
use yuragi::core::platform::Downloader;
use yuragi::features::updates::{FileUpdateRepository, News, Reminder, UpdateRepository};

/// The files of the page, by how their address ends.
#[derive(Clone, Default)]
struct Page {
    files: Rc<RefCell<BTreeMap<&'static str, Vec<u8>>>>,
    asked: Option<&'static str>,
}

impl Downloader for Page {
    fn start(&mut self, _: &Context, address: &'static str) {
        assert!(address.starts_with("https://"));
        self.asked = Some(address);
    }

    fn is_busy(&self) -> bool {
        self.asked.is_some()
    }

    fn answer(&mut self) -> Option<Result<Vec<u8>, Failure>> {
        let address = self.asked.take()?;
        let files = self.files.borrow();
        let file = files.iter().find(|(name, _)| address.ends_with(**name));
        Some(file.map(|(_, bytes)| bytes.clone()).ok_or(Failure::NoInternet))
    }
}

/// The fingerprint of "abc", from the standard itself.
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn look(files: &[(&'static str, &str)]) -> Option<Result<(News, bool), Failure>> {
    let page = Page::default();
    for (name, text) in files {
        page.files.borrow_mut().insert(name, text.as_bytes().to_vec());
    }
    let ctx = Context::default();
    let mut repository = FileUpdateRepository::new(Box::new(page), None);
    repository.look(&ctx);
    repository.found(&ctx).or_else(|| repository.found(&ctx))
}

#[test]
fn it_says_the_version_and_if_it_is_mandatory() {
    let news = ("news.json", r#"{"version": "1.2.0", "sha256": "ab"}"#);
    for (rule, is_mandatory) in [
        (Some(r#"{"mandatory": true}"#), true),
        (Some(r#"{"mandatory": false}"#), false),
        (Some("{}"), false),
        (Some("broken"), false),
        (None, false),
    ] {
        let rule = rule.map(|rule| ("updates.json", rule));
        let files: Vec<_> = [news].into_iter().chain(rule).collect();
        let (found, is) = look(&files).unwrap().unwrap();
        assert_eq!((found.version.as_str(), is), ("1.2.0", is_mandatory), "{rule:?}");
    }
    assert_eq!(look(&[]), Some(Err(Failure::NoInternet)));
    assert_eq!(look(&[("news.json", "<html>")]), Some(Err(Failure::Unreadable)));
}

#[test]
fn the_rule_of_the_repository_is_right() {
    let rule = std::fs::read_to_string("updates.json").unwrap();
    let rule: serde_json::Value = serde_json::from_str(&rule).unwrap();
    assert!(rule["mandatory"].is_boolean(), "{rule}");
}

#[test]
fn an_installer_that_is_not_the_one_of_the_news_is_never_kept() {
    let folder = tempfile::tempdir().unwrap();
    let ctx = Context::default();
    let page = Page::default();
    page.files.borrow_mut().insert("yuragi_instalador.exe", b"abc".to_vec());
    let place = folder.path().join("updates");
    let mut repository = FileUpdateRepository::new(Box::new(page), Some(place.clone()));
    let kept = place.join("yuragi_instalador.exe");
    for (sha256, is_right) in [("00".repeat(32), false), (String::new(), false), (ABC.into(), true)]
    {
        repository.bring(&ctx);
        let news = News { version: "1.2.0".to_owned(), sha256 };
        let brought = repository.brought(&news).unwrap();
        assert_eq!((brought.is_ok(), kept.exists()), (is_right, is_right), "{news:?}");
    }
    assert!(!repository.can_install(), "the tests were not installed");
}

#[test]
fn the_reminder_is_there_the_next_time() {
    let folder = tempfile::tempdir().unwrap();
    let open = || {
        let place = folder.path().join("updates");
        FileUpdateRepository::new(Box::new(Page::default()), Some(place))
    };
    assert_eq!(open().reminder(), Reminder::default());
    open().remember(Reminder::tomorrow(5)).unwrap();
    assert_eq!(open().reminder(), Reminder::tomorrow(5));
}
