use chrono::NaiveDate;
use daylet_core::{Lead, OccurrenceKey, Preparation};

use super::*;

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
}

fn prep(id: &str, uid: &str, d: u32) -> Preparation {
    Preparation::new(id, OccurrenceKey::new(uid, day(d)), id, Lead::SameDay)
}

fn ids(queue: &[Pending]) -> Vec<(&str, bool)> {
    queue
        .iter()
        .map(|p| (p.id.as_str(), p.record.is_some()))
        .collect()
}

#[test]
fn records_survive_reopening() {
    let dir = std::env::temp_dir().join(format!("daylet-store-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    {
        let store = Store::open_in(&dir).unwrap();
        assert!(store.is_empty().unwrap());
        let mut p = prep("a", "trip", 18);
        p.done = true;
        store.put(&Record::Preparation(p)).unwrap();
        store.set_meta("seeded", "1").unwrap();
    }
    let store = Store::open_in(&dir).unwrap();
    let records = store.load().unwrap().records;
    assert!(matches!(&records[..], [Record::Preparation(p)] if p.done));
    assert_eq!(store.meta("seeded").unwrap().as_deref(), Some("1"));
    assert_eq!(store.pending().unwrap().len(), 1);
    drop(store);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn changes_to_one_record_fall_together_in_the_queue() {
    let store = Store::in_memory().unwrap();
    let mut a = prep("a", "trip", 18);
    store.put(&Record::Preparation(a.clone())).unwrap();
    store
        .put(&Record::Preparation(prep("b", "trip", 18)))
        .unwrap();
    a.done = true;
    store.put(&Record::Preparation(a.clone())).unwrap();
    // a moved behind b and carries its latest state
    let queue = store.pending().unwrap();
    assert_eq!(ids(&queue), [("b", true), ("a", true)]);
    assert!(matches!(&queue[1].record, Some(Record::Preparation(p)) if p.done));
    // the same state again is no change
    store.put(&Record::Preparation(a)).unwrap();
    assert_eq!(store.pending().unwrap(), queue);
}

#[test]
fn a_deletion_is_queued_and_unknown_ones_are_not() {
    let store = Store::in_memory().unwrap();
    store
        .put_quietly(&Record::Preparation(prep("a", "trip", 18)))
        .unwrap();
    assert!(store.pending().unwrap().is_empty());
    store.delete(Kind::Preparation, "a").unwrap();
    store.delete(Kind::Preparation, "nothing").unwrap();
    assert_eq!(ids(&store.pending().unwrap()), [("a", false)]);
    assert!(store.load().unwrap().records.is_empty());
}

#[test]
fn sent_clears_only_what_did_not_change_since() {
    let store = Store::in_memory().unwrap();
    let mut a = prep("a", "trip", 18);
    store.put(&Record::Preparation(a.clone())).unwrap();
    store
        .put(&Record::Preparation(prep("b", "trip", 18)))
        .unwrap();
    let read = store.pending().unwrap();
    // a changes while the queue is being sent
    a.title = "Koffer packen".into();
    store.put(&Record::Preparation(a)).unwrap();
    for entry in &read {
        store.sent(entry).unwrap();
    }
    assert_eq!(ids(&store.pending().unwrap()), [("a", true)]);
    // even after the queue ran empty, an old entry never matches a new change
    let again = store.pending().unwrap();
    store.sent(&again[0]).unwrap();
    store
        .put(&Record::Preparation(prep("a", "trip", 18)))
        .unwrap();
    store.sent(&again[0]).unwrap();
    assert_eq!(store.pending().unwrap().len(), 1);
}

#[test]
fn prune_deletes_what_belongs_to_past_days() {
    let store = Store::in_memory().unwrap();
    store
        .put_quietly(&Record::Preparation(prep("old", "x", 16)))
        .unwrap();
    store
        .put_quietly(&Record::Preparation(prep("today", "y", 17)))
        .unwrap();
    store
        .put_quietly(&Record::Dismissed {
            occurrence: OccurrenceKey::new("z", day(15)),
            fits: false,
        })
        .unwrap();
    store
        .put_quietly(&Record::Settings(Settings::default()))
        .unwrap();
    assert_eq!(store.prune(day(17)).unwrap(), 2);
    let left: Vec<String> = store
        .load()
        .unwrap()
        .records
        .iter()
        .map(Record::id)
        .collect();
    assert_eq!(left, ["today", SETTINGS_ID]);
    assert_eq!(store.pending().unwrap().len(), 2);
}

#[test]
fn unreadable_rows_are_counted_and_kept() {
    let store = Store::in_memory().unwrap();
    store
        .db
        .execute(
            "INSERT INTO record (kind, id, body) VALUES ('prep', 'n', '{\"v\":9,\"kind\":\"prep\"}')",
            [],
        )
        .unwrap();
    let snap = store.load().unwrap();
    assert_eq!((snap.records.len(), snap.unreadable), (0, 1));
    assert!(!store.is_empty().unwrap());
}

#[test]
fn open_in_sets_busy_timeout_and_user_only_permissions() {
    let dir = std::env::temp_dir().join(format!("daylet-store-perms-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = Store::open_in(&dir).unwrap();
    let timeout: i64 = store
        .db
        .query_row("PRAGMA busy_timeout", [], |r| r.get(0))
        .unwrap();
    assert!(
        timeout >= 5000,
        "expected busy_timeout >= 5000, got {timeout}"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(dir.join(FILE_NAME))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}
