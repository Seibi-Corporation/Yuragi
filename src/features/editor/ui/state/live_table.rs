//! The table that says how some figures are, while it is followed.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, SystemTime};

use egui::Context;

use super::super::super::data::models::Source;
use super::super::super::data::repositories::FileTables;
use super::super::super::data::services::{Dressed, Table};
use super::{Change, EditorState};
use crate::core::errors::Failure;
use crate::core::theme::YuragiMotion;

/// What came from the file: nothing when it is the same as before.
type Look = Option<(Result<Table, Failure>, Option<SystemTime>)>;

#[derive(Debug, Default)]
pub struct LiveTable {
    pub is_open: bool,
    is_wanted: bool,
    /// The files that the person chose, or said yes to, since the app opened.
    /// What a diagram of somebody else says is never read by itself.
    allowed: HashSet<String>,
    table: Option<Table>,
    /// The file and the sheet that it is of.
    of: Option<(String, String)>,
    stamp: Option<SystemTime>,
    looking: Option<((String, String), Receiver<Look>)>,
    next: f64,
    pub dressed: Dressed,
    pub failure: Option<Failure>,
}

impl LiveTable {
    pub const fn want(&mut self) {
        self.is_wanted = true;
    }

    /// Says it once, to who opens the window of files.
    pub fn take_wish(&mut self) -> bool {
        std::mem::take(&mut self.is_wanted)
    }

    #[must_use]
    pub const fn table(&self) -> Option<&Table> {
        self.table.as_ref()
    }
}

impl EditorState {
    /// The person chose a file, and from now on it is followed.
    pub fn bring_table(&mut self, path: &Path) {
        let path = path.to_string_lossy().into_owned();
        self.live.is_open = true;
        self.live.allowed.insert(path.clone());
        self.set_source(Some(Source { path, ..Source::default() }));
    }

    /// The file of this diagram is one that the person knows.
    #[must_use]
    pub fn is_live(&self) -> bool {
        self.diagram.source.as_ref().is_some_and(|one| self.live.allowed.contains(&one.path))
    }

    /// Says yes to the one that the diagram had.
    pub fn allow_table(&mut self) {
        if let Some(source) = &self.diagram.source {
            self.live.allowed.insert(source.path.clone());
            self.live.next = 0.0;
        }
    }

    pub fn set_source(&mut self, source: Option<Source>) {
        self.change(None, |diagram| diagram.source = source.map(Arc::new));
        self.live.next = 0.0;
        self.live.failure = None;
        self.dress();
    }

    /// Looks at the file from time to time, in another thread. `now` is in
    /// seconds.
    pub fn follow_table(&mut self, ctx: &Context, now: f64) {
        self.receive_table();
        let Some(source) = self.diagram.source.clone().filter(|_| self.is_live()) else { return };
        let rest = YuragiMotion::TABLE;
        if now >= self.live.next && self.live.looking.is_none() {
            self.live.next = now + rest;
            let of = (source.path.clone(), source.sheet.clone());
            let is_same = self.live.of.as_ref() == Some(&of);
            let known = self.live.stamp.filter(|_| is_same);
            let (sender, receiver) = channel();
            self.live.looking = Some((of, receiver));
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let path = Path::new(&source.path);
                let stamp = FileTables::stamp(path);
                let is_new = known.is_none() || stamp != known;
                let look = is_new.then(|| (FileTables::read(path, &source.sheet), stamp));
                // It only fails when the diagram was closed: nobody waits for it.
                let _ = sender.send(look);
                ctx.request_repaint();
            });
        }
        ctx.request_repaint_after(Duration::from_secs_f64(rest));
    }

    fn receive_table(&mut self) {
        let Some((of, receiver)) = &self.live.looking else { return };
        let look = match receiver.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
            Ok(look) => look,
        };
        let of = of.clone();
        self.live.looking = None;
        let Some((read, stamp)) = look else { return };
        match read {
            Ok(table) => {
                let live = &mut self.live;
                (live.stamp, live.failure, live.of) = (stamp, None, Some(of));
                self.choose_columns(&table);
                self.live.table = Some(table);
                self.dress();
            }
            // While another program writes it, it can be there only in part: the
            // last values stay, and it is looked at again.
            Err(failure) => (self.live.failure, self.live.stamp) = (Some(failure), None),
        }
    }

    /// The first time, or in another sheet, the ones that their names say.
    fn choose_columns(&mut self, table: &Table) {
        let Some(source) =
            self.diagram.source.as_ref().filter(|one| !table.columns.contains(&one.name))
        else {
            return;
        };
        let guessed = table.guess(&source.path);
        self.change(Some(Change::Table), |diagram| diagram.source = Some(Arc::new(guessed)));
    }

    /// The figures take what the table says now, also while they are used.
    fn dress(&mut self) {
        let Some(source) = self.diagram.source.clone() else { return };
        let of = (source.path.clone(), source.sheet.clone());
        // The name of the sheet is known after it is read for the first time.
        let is_its = self.live.of.as_ref().is_some_and(|known| *known == of)
            || self.live.table.as_ref().is_some_and(|table| {
                let is_path = self.live.of.as_ref().is_some_and(|known| known.0 == of.0);
                is_path && table.sheet == of.1
            });
        let Some(table) = self.live.table.take().filter(|_| is_its) else { return };
        self.live.dressed =
            self.change(Some(Change::Table), |diagram| table.dress(diagram, &source));
        if let Some(player) = &mut self.player {
            player.dress(&table, &source);
        }
        self.live.table = Some(table);
    }
}
