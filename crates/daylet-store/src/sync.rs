//! Sync without the network (`umsetzung.md` §3.3): what came from the server is merged into the
//! records ([`Store::take`]), what has to go there is handed out ([`Store::outgoing`]). The table
//! `remote` keeps each entry as the server last had it: its address and ETag for the next write, its
//! content as the common ground of a merge and for the properties of other apps.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, params};

use crate::merge::{first_met, since};
use crate::{Kind, List, Pending, Record, Result, Store, enqueue, fresh_id, upsert};

/// An entry as the server has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    pub url: String,
    pub etag: Option<String>,
    pub ics: String,
}

/// What the server said about one list since the last time.
#[derive(Debug, Clone, Default)]
pub struct Incoming {
    /// New and changed entries.
    pub changed: Vec<Remote>,
    pub removed: Vec<String>,
    /// The addresses of all entries, if the server listed them all: what is missing was removed.
    pub listed: Option<Vec<String>>,
    /// Where the next sync goes on; opaque to the store.
    pub next: String,
}

/// One change to send.
#[derive(Debug, Clone)]
pub struct Outgoing {
    entry: Pending,
    pub list: List,
    /// Where the server has the entry; `None`: it is new.
    pub url: Option<String>,
    pub etag: Option<String>,
    /// The content to write; `None`: delete it.
    pub ics: Option<String>,
}

impl Outgoing {
    /// The file name of a new entry. Made from kind and id alone, so two devices that create the
    /// same entry meet at the same address; hashed, as event UIDs and titles may be long and hold
    /// any character.
    pub fn file_name(&self) -> String {
        // FNV-1a, 128 bits
        let mut hash: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
        for b in self.entry.id.bytes() {
            hash ^= u128::from(b);
            hash = hash.wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
        }
        format!("daylet-{}-{hash:032x}.ics", self.entry.kind.name())
    }
}

/// The path of an address without its percent encoding: servers encode differently than we do.
fn place(url: &str) -> String {
    let path = url
        .split_once("://")
        .and_then(|(_, rest)| rest.find('/').map(|i| &rest[i..]))
        .unwrap_or(url);
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let code = (bytes[i] == b'%')
            .then(|| path.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(code.unwrap_or(bytes[i]));
        i += if code.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn list_name(list: List) -> &'static str {
    match list {
        List::Preparations => "preparations",
        List::Types => "types",
    }
}

pub(crate) fn create_table(db: &Connection) -> Result<()> {
    // beside the layout version on purpose: an older Daylet may open the file and ignores it
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS remote (
             kind  TEXT NOT NULL,
             id    TEXT NOT NULL,
             list  TEXT NOT NULL,
             place TEXT NOT NULL,
             url   TEXT NOT NULL,
             etag  TEXT,
             ics   TEXT NOT NULL,
             PRIMARY KEY (kind, id)
         );",
    )?;
    Ok(())
}

fn remote(db: &Connection, kind: Kind, id: &str) -> Result<Option<Remote>> {
    Ok(db
        .query_row(
            "SELECT url, etag, ics FROM remote WHERE kind = ?1 AND id = ?2",
            params![kind.name(), id],
            |r| {
                Ok(Remote {
                    url: r.get(0)?,
                    etag: r.get(1)?,
                    ics: r.get(2)?,
                })
            },
        )
        .optional()?)
}

fn set_remote(db: &Connection, list: List, kind: Kind, id: &str, r: &Remote) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO remote (kind, id, list, place, url, etag, ics)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            kind.name(),
            id,
            list_name(list),
            place(&r.url),
            r.url,
            r.etag,
            r.ics
        ],
    )?;
    Ok(())
}

fn unqueue(db: &Connection, kind: Kind, id: &str) -> Result<()> {
    db.execute(
        "DELETE FROM pending WHERE kind = ?1 AND id = ?2",
        params![kind.name(), id],
    )?;
    Ok(())
}

fn drop_row(db: &Connection, table: &str, kind: Kind, id: &str) -> Result<usize> {
    Ok(db.execute(
        &format!("DELETE FROM {table} WHERE kind = ?1 AND id = ?2"),
        params![kind.name(), id],
    )?)
}

impl Store {
    /// The lists to sync with. Others than last time are met for the first time: everything here
    /// goes there and everything there comes here.
    pub fn use_lists(&self, preparations: &str, types: &str) -> Result<()> {
        let lists = format!("{} {}", place(preparations), place(types));
        // the host counts as well, the same path may exist on two servers
        let lists = format!(
            "{} {lists}",
            preparations.split('/').nth(2).unwrap_or_default()
        );
        if self.meta("sync.lists")?.as_deref() == Some(lists.as_str()) {
            return Ok(());
        }
        let tx = self.db.unchecked_transaction()?;
        tx.execute("DELETE FROM remote", [])?;
        tx.execute("DELETE FROM meta WHERE key LIKE 'sync.%'", [])?;
        tx.execute(
            "INSERT INTO meta (key, value) VALUES ('sync.lists', ?1)",
            [lists],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Where the last sync of `list` ended ([`Incoming::next`]); `None` before the first one.
    pub fn sync_state(&self, list: List) -> Result<Option<String>> {
        self.meta(&format!("sync.state.{}", list_name(list)))
    }

    /// Whether `etag` is the state of this entry last seen: then it need not be read again.
    pub fn has_seen(&self, url: &str, etag: Option<&str>) -> Result<bool> {
        let known: Option<Option<String>> = self
            .db
            .query_row(
                "SELECT etag FROM remote WHERE place = ?1",
                [place(url)],
                |r| r.get(0),
            )
            .optional()?;
        Ok(etag.is_some() && known.flatten().as_deref() == etag)
    }

    /// Merges what the server said about `list`; whether any record changed here. All or nothing.
    ///
    /// Only changed there: the server's version. Changed on both sides: merged field by field, and
    /// queued where the result differs from the server's. Deleted on one side: deleted. At the first
    /// meeting nothing is deleted; what only exists here is queued.
    pub fn take(&self, list: List, incoming: &Incoming) -> Result<bool> {
        let state = format!("sync.state.{}", list_name(list));
        let first = self.meta(&state)?.is_none();
        let tx = self.db.unchecked_transaction()?;
        let mut changed = false;
        if first {
            for kind in Kind::ALL.into_iter().filter(|k| k.list() == list) {
                tx.execute(
                    "DELETE FROM pending WHERE kind = ?1
                     AND id NOT IN (SELECT id FROM record WHERE kind = ?1)",
                    [kind.name()],
                )?;
            }
        }
        for entry in &incoming.changed {
            match Record::from_ics(&entry.ics) {
                Ok(Some(there)) if there.list() == list => {
                    changed |= take_one(&tx, list, entry, &there)?;
                }
                // without our block, or written by a newer Daylet: left alone, only its state counts
                _ => {
                    tx.execute(
                        "UPDATE remote SET etag = ?2, ics = ?3 WHERE place = ?1",
                        params![place(&entry.url), entry.etag, entry.ics],
                    )?;
                }
            }
        }
        // after the changes: an entry the server moved has its new place by now
        let known: HashMap<String, (String, String)> = tx
            .prepare("SELECT place, kind, id FROM remote WHERE list = ?1")?
            .query_map([list_name(list)], |r| {
                Ok((r.get(0)?, (r.get(1)?, r.get(2)?)))
            })?
            .collect::<std::result::Result<_, _>>()?;
        let mut gone: Vec<String> = incoming.removed.iter().map(|u| place(u)).collect();
        if let Some(all) = &incoming.listed {
            let all: Vec<String> = all.iter().map(|u| place(u)).collect();
            gone.extend(known.keys().filter(|p| !all.contains(p)).cloned());
        }
        for (kind, id) in gone.iter().filter_map(|p| known.get(p)) {
            let Some(kind) = Kind::from_name(kind) else {
                continue;
            };
            drop_row(&tx, "remote", kind, id)?;
            if kind == Kind::Settings {
                // there are always settings
                enqueue(&tx, kind.name(), id)?;
            } else {
                changed |= drop_row(&tx, "record", kind, id)? > 0;
                unqueue(&tx, kind, id)?;
            }
        }
        if first {
            let only_here: Vec<(String, String)> = tx
                .prepare(
                    "SELECT kind, id FROM record WHERE NOT EXISTS
                     (SELECT 1 FROM remote WHERE remote.kind = record.kind AND remote.id = record.id)
                     ORDER BY rowid",
                )?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<std::result::Result<_, _>>()?;
            for (kind, id) in only_here {
                if Kind::from_name(&kind).is_some_and(|k| k.list() == list) {
                    enqueue(&tx, &kind, &id)?;
                }
            }
        }
        tx.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)",
            params![state, incoming.next],
        )?;
        tx.commit()?;
        Ok(changed)
    }

    /// The queue as entries to write; `now` stamps them. A deletion of something the server never
    /// had is done at once.
    pub fn outgoing(&self, now: DateTime<Utc>) -> Result<Vec<Outgoing>> {
        let mut out = Vec::new();
        for entry in self.pending()? {
            let there = remote(&self.db, entry.kind, &entry.id)?;
            if entry.record.is_none() && there.is_none() {
                self.sent(&entry)?;
                continue;
            }
            let previous = there.as_ref().map(|r| r.ics.as_str());
            out.push(Outgoing {
                list: entry.kind.list(),
                ics: entry.record.as_ref().map(|r| r.to_ics(previous, now)),
                etag: there.as_ref().and_then(|r| r.etag.clone()),
                url: there.map(|r| r.url),
                entry,
            });
        }
        Ok(out)
    }

    /// The server has taken the change, at `url` with this ETag.
    pub fn delivered(&self, out: &Outgoing, url: &str, etag: Option<String>) -> Result<()> {
        let tx = self.db.unchecked_transaction()?;
        let (kind, id) = (out.entry.kind, &out.entry.id);
        match &out.ics {
            Some(ics) => {
                let now_there = Remote {
                    url: url.to_string(),
                    etag,
                    ics: ics.clone(),
                };
                set_remote(&tx, out.list, kind, id, &now_there)?;
            }
            None => {
                drop_row(&tx, "remote", kind, id)?;
            }
        }
        self.sent(&out.entry)?;
        tx.commit()?;
        Ok(())
    }
}

/// Merges one entry of the server; whether the record here changed.
fn take_one(db: &Connection, list: List, entry: &Remote, there: &Record) -> Result<bool> {
    let (kind, id) = (there.kind(), there.id());
    let before = remote(db, kind, &id)?.and_then(|r| Record::from_ics(&r.ics).ok().flatten());
    set_remote(db, list, kind, &id, entry)?;
    let body: Option<String> = db
        .query_row(
            "SELECT body FROM record WHERE kind = ?1 AND id = ?2",
            params![kind.name(), id],
            |r| r.get(0),
        )
        .optional()?;
    let pending: bool = db.query_row(
        "SELECT EXISTS (SELECT 1 FROM pending WHERE kind = ?1 AND id = ?2)",
        params![kind.name(), id],
        |r| r.get(0),
    )?;
    let Some(body) = body else {
        // deleted here and not sent yet: it stays deleted
        if pending {
            return Ok(false);
        }
        upsert(db, kind.name(), &id, &there.to_json())?;
        return Ok(true);
    };
    let Ok(here) = Record::from_json(&body) else {
        return Ok(false);
    };
    let merged = match (&before, &here, there) {
        (Some(_), ..) if !pending => there.clone(),
        (Some(before), ..) => since(before, &here, there),
        // two types that only share their number: both stay
        (None, Record::Type(l), Record::Type(r)) if l.name != r.name => {
            let mut own = l.clone();
            own.id = fresh_id("t");
            upsert(
                db,
                kind.name(),
                &own.id,
                &Record::Type(own.clone()).to_json(),
            )?;
            enqueue(db, kind.name(), &own.id)?;
            there.clone()
        }
        (None, ..) => first_met(&here, there),
    };
    if &merged == there {
        unqueue(db, kind, &id)?;
    } else {
        enqueue(db, kind.name(), &id)?;
    }
    if merged == here {
        return Ok(false);
    }
    upsert(db, kind.name(), &id, &merged.to_json())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Settings;
    use chrono::NaiveDate;
    use daylet_core::{EventType, Lead, OccurrenceKey, Preparation};

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_797_000_000, 0).unwrap()
    }

    fn prep(title: &str) -> Preparation {
        let day = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        Preparation::new("p", OccurrenceKey::new("trip", day), title, Lead::SameDay)
    }

    fn there(record: &Record, etag: &str) -> Remote {
        Remote {
            url: format!("https://dav/l/{}.ics", record.id()),
            etag: Some(etag.into()),
            ics: record.to_ics(None, now()),
        }
    }

    fn incoming(records: &[&Record], etag: &str) -> Incoming {
        Incoming {
            changed: records.iter().map(|r| there(r, etag)).collect(),
            next: etag.into(),
            ..Default::default()
        }
    }

    /// A store that shares `record` with the server.
    fn shared(record: &Record) -> Store {
        let store = Store::in_memory().unwrap();
        store
            .take(record.list(), &incoming(&[record], "1"))
            .unwrap();
        assert!(store.pending().unwrap().is_empty());
        store
    }

    fn only(store: &Store) -> Record {
        let mut all = store.load().unwrap().records;
        assert_eq!(all.len(), 1);
        all.remove(0)
    }

    #[test]
    fn both_sides_changed_different_things() {
        let store = shared(&Record::Preparation(prep("Koffer")));
        let mut here = prep("Koffer");
        here.done = true;
        store.put(&Record::Preparation(here)).unwrap();
        let renamed = Record::Preparation(prep("Koffer packen"));
        assert!(
            store
                .take(List::Preparations, &incoming(&[&renamed], "2"))
                .unwrap()
        );
        let Record::Preparation(p) = only(&store) else {
            panic!()
        };
        assert!(p.done && p.title == "Koffer packen");
        // the merged one goes out, over the state just read
        let out = store.outgoing(now()).unwrap();
        assert_eq!(out[0].etag.as_deref(), Some("2"));
    }

    #[test]
    fn taking_a_tick_back_counts_against_an_unchanged_tick() {
        let mut ticked = prep("Koffer");
        ticked.done = true;
        let store = shared(&Record::Preparation(ticked.clone()));
        store.put(&Record::Preparation(prep("Koffer"))).unwrap();
        ticked.title = "Koffer packen".into();
        let there = Record::Preparation(ticked);
        store
            .take(List::Preparations, &incoming(&[&there], "2"))
            .unwrap();
        assert!(matches!(only(&store), Record::Preparation(p) if !p.done));
    }

    #[test]
    fn deleted_on_one_side_is_deleted() {
        // there, although changed here
        let record = Record::Preparation(prep("Koffer"));
        let store = shared(&record);
        store.put(&Record::Preparation(prep("anders"))).unwrap();
        let gone = Incoming {
            removed: vec![there(&record, "1").url],
            next: "2".into(),
            ..Default::default()
        };
        assert!(store.take(List::Preparations, &gone).unwrap());
        assert!(store.load().unwrap().records.is_empty());
        assert!(store.outgoing(now()).unwrap().is_empty());
        // here, although changed there
        let store = shared(&record);
        store.delete(Kind::Preparation, "p").unwrap();
        let renamed = Record::Preparation(prep("anders"));
        store
            .take(List::Preparations, &incoming(&[&renamed], "2"))
            .unwrap();
        assert!(store.load().unwrap().records.is_empty());
        let out = store.outgoing(now()).unwrap();
        assert!(out[0].ics.is_none() && out[0].etag.as_deref() == Some("2"));
    }

    #[test]
    fn missing_in_a_full_listing_is_deleted_whatever_the_encoding() {
        let store = shared(&Record::Preparation(prep("Koffer")));
        let mut all = Incoming {
            listed: Some(vec!["https://dav/l/%70.ics".into()]),
            next: "2".into(),
            ..Default::default()
        };
        assert!(!store.take(List::Preparations, &all).unwrap());
        all.listed = Some(vec![]);
        // the other list says nothing about this one
        assert!(!store.take(List::Types, &all).unwrap());
        assert!(store.take(List::Preparations, &all).unwrap());
    }

    #[test]
    fn at_the_first_meeting_nothing_is_lost() {
        let ty = |id: &str, name: &str| {
            Record::Type(EventType {
                id: id.into(),
                name: name.into(),
                cues: vec![],
                preparations: vec![],
            })
        };
        let store = Store::in_memory().unwrap();
        store.put(&ty("t-1", "Kita")).unwrap();
        store.put_quietly(&ty("t-2", "Arzt")).unwrap();
        store.put(&ty("t-3", "Reise")).unwrap();
        store.delete(Kind::Type, "t-3").unwrap();
        let (a, b, c) = (ty("t-1", "Chor"), ty("t-2", "Arzt"), ty("t-3", "Reise"));
        store
            .take(List::Types, &incoming(&[&a, &b, &c], "1"))
            .unwrap();
        let mut names: Vec<_> = store
            .load()
            .unwrap()
            .records
            .into_iter()
            .map(|r| match r {
                Record::Type(t) => t.name,
                _ => panic!(),
            })
            .collect();
        names.sort();
        assert_eq!(names, ["Arzt", "Chor", "Kita", "Reise"]);
        // only Kita, under a number of its own, is new to the server
        let out = store.outgoing(now()).unwrap();
        assert_eq!(out.len(), 1);
        assert!(out[0].url.is_none() && out[0].ics.as_ref().unwrap().contains("Kita"));
    }

    #[test]
    fn settings_merge_one_by_one_and_come_back_if_deleted() {
        let with = |paused: &[&str], hide_birthdays| {
            Record::Settings(Settings {
                paused: paused.iter().map(|s| s.to_string()).collect(),
                hide_birthdays,
                ..Default::default()
            })
        };
        let store = shared(&with(&["a", "b"], false));
        store.put(&with(&["b", "c"], false)).unwrap();
        let there_now = with(&["a", "b", "d"], true);
        store
            .take(List::Types, &incoming(&[&there_now], "2"))
            .unwrap();
        assert_eq!(only(&store), with(&["b", "d", "c"], true));
        let gone = Incoming {
            removed: vec![there(&there_now, "2").url],
            next: "3".into(),
            ..Default::default()
        };
        store.take(List::Types, &gone).unwrap();
        assert_eq!(store.load().unwrap().records.len(), 1);
        assert!(store.outgoing(now()).unwrap()[0].url.is_none());
    }

    #[test]
    fn other_lists_are_met_anew() {
        let store = shared(&Record::Preparation(prep("Koffer")));
        store.use_lists("https://dav/a/", "https://dav/b/").unwrap();
        assert!(store.sync_state(List::Preparations).unwrap().is_none());
        store.take(List::Preparations, &incoming(&[], "1")).unwrap();
        assert_eq!(store.outgoing(now()).unwrap().len(), 1);
        // the same ones again change nothing
        store.use_lists("https://dav/a/", "https://dav/b/").unwrap();
        assert!(store.sync_state(List::Preparations).unwrap().is_some());
    }
}
