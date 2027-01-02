use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use egui::Context;
use ureq::tls::{RootCerts, TlsConfig};

use crate::core::errors::Failure;

/// Brings a file of the internet. The app only connects by itself to see if there
/// is a new version, and it sends nothing.
pub trait Downloader {
    fn start(&mut self, ctx: &Context, address: &'static str);
    fn is_busy(&self) -> bool;
    /// What came, once.
    fn answer(&mut self) -> Option<Result<Vec<u8>, Failure>>;
}

/// The one that goes to the internet, apart from the window.
#[derive(Default)]
pub struct NetDownloader {
    waiting: Option<Receiver<Result<Vec<u8>, Failure>>>,
}

/// More than this is not what was asked for.
const LARGEST: u64 = 200 * 1024 * 1024;
const PATIENCE: Duration = Duration::from_mins(3);

impl Downloader for NetDownloader {
    fn start(&mut self, ctx: &Context, address: &'static str) {
        if self.waiting.is_some() {
            return;
        }
        let (sender, receiver) = channel();
        self.waiting = Some(receiver);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            // It only fails when the app has closed: there is nobody to tell.
            let _ = sender.send(bring(address).map_err(|_| Failure::NoInternet));
            ctx.request_repaint();
        });
    }

    fn is_busy(&self) -> bool {
        self.waiting.is_some()
    }

    fn answer(&mut self) -> Option<Result<Vec<u8>, Failure>> {
        let answer = match self.waiting.as_ref()?.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(Failure::NoInternet),
        };
        self.waiting = None;
        Some(answer)
    }
}

fn bring(address: &str) -> Result<Vec<u8>, ureq::Error> {
    // It trusts the same as the computer does.
    let trust = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build();
    let config = ureq::Agent::config_builder();
    let config = config.timeout_global(Some(PATIENCE)).https_only(true).tls_config(trust);
    let agent: ureq::Agent = config.build().into();
    agent.get(address).call()?.body_mut().with_config().limit(LARGEST).read_to_vec()
}
