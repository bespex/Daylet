//! What an account held at the last read, kept in a file so that the next start shows it at once and
//! asks the server only for what changed since. Reading everything anew can take minutes (Open-Xchange).
//!
//! It holds appointments and contacts in plain text, no password. It is a copy: a file that is
//! missing, unreadable or another account's is ignored, and the server is asked as at the first time.

use std::io::Write;
use std::path::Path;

use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

use crate::dav::{Account, Cards, Events};
use crate::source::{SourceCalendar, SourceData};

/// Another number makes older files be ignored.
const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize)]
pub struct Saved {
    format: u32,
    /// The account it belongs to.
    address: String,
    user: String,
    /// When the events were read, in local time.
    pub read_at: NaiveDateTime,
    calendars: Vec<SourceCalendar>,
    read_only: Vec<String>,
    pub events: Events,
    pub cards: Cards,
}

impl Saved {
    pub fn new(
        account: &Account,
        source: &SourceData,
        events: Events,
        cards: Cards,
        read_at: NaiveDateTime,
    ) -> Self {
        Self {
            format: FORMAT,
            address: account.address.clone(),
            user: account.user.clone(),
            read_at,
            calendars: source.calendars.clone(),
            read_only: source.read_only.clone(),
            events,
            cards,
        }
    }

    /// The file of this account, if there is a usable one.
    pub fn load(file: &Path, address: &str, user: &str) -> Option<Self> {
        let bytes = std::fs::read(file).ok()?;
        let saved: Self = serde_json::from_slice(&bytes)
            .map_err(|e| eprintln!("daylet: {} is not readable: {e}", file.display()))
            .ok()?;
        (saved.format == FORMAT && saved.address == address && saved.user == user).then_some(saved)
    }

    /// Writes the file whole or not at all, readable by the user only.
    pub fn write(&self, file: &Path) -> std::io::Result<()> {
        let new = file.with_extension("new");
        // one left behind could have other rights
        remove(&new)?;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut out = std::io::BufWriter::new(options.open(&new)?);
        serde_json::to_writer(&mut out, self)?;
        out.flush()?;
        std::fs::rename(&new, file)
    }

    /// What the day shows of it, for the days `from` to `to`.
    pub fn source(&self, from: NaiveDate, to: NaiveDate) -> SourceData {
        let mut data = SourceData {
            from: Some(from),
            to: Some(to),
            calendars: self.calendars.clone(),
            read_only: self.read_only.clone(),
            birthdays: crate::dav::birthdays(&self.cards),
            ..SourceData::default()
        };
        for c in &self.calendars {
            self.events
                .unfold(&c.address, from, to, &self.user, &mut data);
        }
        data
    }
}

/// Removes a file; one that is not there is fine.
pub fn remove(file: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(file) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}
