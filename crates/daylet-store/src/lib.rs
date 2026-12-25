//! Daylet's own data on the device (`umsetzung.md` §3.3 and step 5): preparations, own types,
//! settled types and the shared settings, in one SQLite file.
//!
//! Each [`Record`] is one row, its content the JSON of the Daylet block. Every change also leaves a
//! mark in the queue of changes still to sync (`pending`); several changes to the same record
//! before the next sync fall together into one, and a deleted record is queued as a deletion. Sync
//! takes the queue ([`Store::outgoing`]) and merges what came from the server ([`Store::take`]). On the
//! server each record is a `VTODO` ([`Record::to_ics`], [`Record::from_ics`]). Events and contacts
//! are never stored here: they stay in the calendar.

mod merge;
mod record;
mod sync;
mod vtodo;

use std::path::Path;

use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension, params};

pub use record::{Kind, Record, SETTINGS_ID, Settings, dismissed_id, fresh_id};
pub use sync::{Incoming, Outgoing, Remote};
pub use vtodo::{List, MARKER};

/// The file name in the app's data folder.
pub const FILE_NAME: &str = "daylet.db";

/// The version of the database layout (`PRAGMA user_version`).
const SCHEMA: i64 = 1;

/// Something went wrong with the database.
#[derive(Debug)]
pub struct Error(String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error(e.to_string())
    }
}

impl From<Error> for String {
    fn from(e: Error) -> Self {
        e.0
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// Everything stored, read in one go at start.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Snapshot {
    pub records: Vec<Record>,
    /// Rows that could not be read (written by a newer Daylet, damaged); they stay untouched.
    pub unreadable: usize,
}

/// One entry of the queue: put the record, or delete it when `record` is `None`.
#[derive(Debug, Clone, PartialEq)]
pub struct Pending {
    pub kind: Kind,
    pub id: String,
    pub record: Option<Record>,
    /// Position in the queue; [`Store::sent`] clears the entry only if it has not changed since.
    pub seq: i64,
}

pub struct Store {
    db: Connection,
}

impl Store {
    /// Open or create the database in `dir`.
    pub fn open_in(dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(dir).map_err(|e| Error(format!("{}: {e}", dir.display())))?;
        let path = dir.join(FILE_NAME);
        let store = Self::init(Connection::open(&path)?)?;
        #[cfg(unix)]
        restrict_permissions(&path);
        Ok(store)
    }

    /// A database in memory only (tests, the browser preview).
    pub fn in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(db: Connection) -> Result<Self> {
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version > SCHEMA {
            return Err(Error(format!(
                "the data were written by a newer Daylet (layout {version})"
            )));
        }
        if version < 1 {
            db.execute_batch(
                "BEGIN;
                 CREATE TABLE record (
                     kind TEXT NOT NULL,
                     id   TEXT NOT NULL,
                     body TEXT NOT NULL,
                     PRIMARY KEY (kind, id)
                 );
                 CREATE TABLE pending (
                     kind TEXT NOT NULL,
                     id   TEXT NOT NULL,
                     seq  INTEGER NOT NULL,
                     PRIMARY KEY (kind, id)
                 );
                 CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
                 PRAGMA user_version = 1;
                 COMMIT;",
            )?;
        }
        sync::create_table(&db)?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        Ok(Self { db })
    }

    /// Whether nothing has been stored yet (the first start).
    pub fn is_empty(&self) -> Result<bool> {
        let n: i64 = self
            .db
            .query_row("SELECT count(*) FROM record", [], |r| r.get(0))?;
        Ok(n == 0)
    }

    /// One record.
    pub fn get(&self, kind: Kind, id: &str) -> Result<Option<Record>> {
        let body: Option<String> = self
            .db
            .query_row(
                "SELECT body FROM record WHERE kind = ?1 AND id = ?2",
                params![kind.name(), id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(body.and_then(|b| Record::from_json(&b).ok()))
    }

    /// All records.
    pub fn load(&self) -> Result<Snapshot> {
        let mut stmt = self.db.prepare("SELECT body FROM record ORDER BY rowid")?;
        let mut snapshot = Snapshot::default();
        for body in stmt.query_map([], |r| r.get::<_, String>(0))? {
            match Record::from_json(&body?) {
                Ok(r) => snapshot.records.push(r),
                Err(_) => snapshot.unreadable += 1,
            }
        }
        Ok(snapshot)
    }

    /// Store a record and queue it for sync; a record that has not changed is not queued again.
    pub fn put(&self, record: &Record) -> Result<()> {
        self.write(record, true)
    }

    /// Store a record without queueing it: the example data at first start.
    pub fn put_quietly(&self, record: &Record) -> Result<()> {
        self.write(record, false)
    }

    fn write(&self, record: &Record, queue: bool) -> Result<()> {
        let (kind, id, body) = (record.kind().name(), record.id(), record.to_json());
        let old: Option<String> = self
            .db
            .query_row(
                "SELECT body FROM record WHERE kind = ?1 AND id = ?2",
                params![kind, id],
                |r| r.get(0),
            )
            .optional()?;
        if old.as_deref() == Some(body.as_str()) {
            return Ok(());
        }
        let tx = self.db.unchecked_transaction()?;
        upsert(&tx, kind, &id, &body)?;
        if queue {
            enqueue(&tx, kind, &id)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Delete a record and queue the deletion. Unknown records are ignored.
    pub fn delete(&self, kind: Kind, id: &str) -> Result<()> {
        let tx = self.db.unchecked_transaction()?;
        let n = tx.execute(
            "DELETE FROM record WHERE kind = ?1 AND id = ?2",
            params![kind.name(), id],
        )?;
        if n > 0 {
            enqueue(&tx, kind.name(), id)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Delete everything that belongs to occurrences before `today` (§3.3: Daylet keeps no archive,
    /// the day after an event its entries go). Returns how many records went.
    pub fn prune(&self, today: NaiveDate) -> Result<usize> {
        self.prune_except(today, |_| false)
    }

    /// Like [`Store::prune`], but what `keep` names stays.
    pub fn prune_except(&self, today: NaiveDate, keep: impl Fn(&Record) -> bool) -> Result<usize> {
        let past: Vec<(Kind, String)> = self
            .load()?
            .records
            .iter()
            .filter(|r| r.occurrence_day().is_some_and(|d| d < today) && !keep(r))
            .map(|r| (r.kind(), r.id()))
            .collect();
        for (kind, id) in &past {
            self.delete(*kind, id)?;
        }
        Ok(past.len())
    }

    /// The queue in the order of the changes.
    pub fn pending(&self) -> Result<Vec<Pending>> {
        let mut stmt = self.db.prepare(
            "SELECT p.kind, p.id, p.seq, r.body FROM pending p
             LEFT JOIN record r ON r.kind = p.kind AND r.id = p.id
             ORDER BY p.seq",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        })?;
        let mut queue = Vec::new();
        for row in rows {
            let (kind, id, seq, body) = row?;
            let Some(kind) = Kind::from_name(&kind) else {
                continue;
            };
            let record = match body {
                Some(b) => match Record::from_json(&b) {
                    Ok(r) => Some(r),
                    Err(_) => continue,
                },
                None => None,
            };
            queue.push(Pending {
                kind,
                id,
                record,
                seq,
            });
        }
        Ok(queue)
    }

    /// The entry was sent: clear it, unless it changed again meanwhile (then it stays queued).
    pub fn sent(&self, entry: &Pending) -> Result<()> {
        self.db.execute(
            "DELETE FROM pending WHERE kind = ?1 AND id = ?2 AND seq = ?3",
            params![entry.kind.name(), entry.id, entry.seq],
        )?;
        Ok(())
    }

    /// A value of this device (not synced), e.g. whether the example data were placed.
    pub fn meta(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .query_row("SELECT value FROM meta WHERE key = ?1", [key], |r| r.get(0))
            .optional()?)
    }

    pub fn set_meta(&self, key: &str, value: &str) -> Result<()> {
        self.db.execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn delete_meta(&self, key: &str) -> Result<()> {
        self.db.execute("DELETE FROM meta WHERE key = ?1", [key])?;
        Ok(())
    }
}

fn upsert(db: &Connection, kind: &str, id: &str, body: &str) -> Result<()> {
    db.execute(
        "INSERT INTO record (kind, id, body) VALUES (?1, ?2, ?3)
         ON CONFLICT (kind, id) DO UPDATE SET body = excluded.body",
        params![kind, id, body],
    )?;
    Ok(())
}

/// Put the record at the end of the queue; an earlier mark of the same record moves with it. The
/// number only ever grows (kept in `meta`), so an entry read before a change never matches after it.
fn enqueue(tx: &Connection, kind: &str, id: &str) -> Result<()> {
    let seq: i64 = tx.query_row(
        "INSERT INTO meta (key, value) VALUES ('seq', '1')
         ON CONFLICT (key) DO UPDATE SET value = CAST(value AS INTEGER) + 1
         RETURNING CAST(value AS INTEGER)",
        [],
        |r| r.get(0),
    )?;
    tx.execute(
        "INSERT INTO pending (kind, id, seq) VALUES (?1, ?2, ?3)
         ON CONFLICT (kind, id) DO UPDATE SET seq = excluded.seq",
        params![kind, id, seq],
    )?;
    Ok(())
}

/// Restricts the database and its WAL/SHM sidecar files to the current user (`0600`).
#[cfg(unix)]
fn restrict_permissions(db: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::Permissions::from_mode(0o600);
    let _ = std::fs::set_permissions(db, mode.clone());
    for suffix in ["-wal", "-shm"] {
        let mut sidecar = db.as_os_str().to_os_string();
        sidecar.push(suffix);
        let _ = std::fs::set_permissions(Path::new(&sidecar), mode.clone());
    }
}

#[cfg(test)]
mod tests;
