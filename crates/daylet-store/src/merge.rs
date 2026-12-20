//! Bringing two versions of one record together (`umsetzung.md` §3.3, *Gleichzeitige Änderungen*).

use daylet_core::{EventType, Preparation};

use crate::{Record, Settings};

/// What one side changed since `base` counts; what both changed differently, as it is here.
fn pick<T: PartialEq + Clone>(base: &T, local: &T, remote: &T) -> T {
    if local == base { remote } else { local }.clone()
}

/// Like [`pick`] entry by entry: what either side added or removed since `base`.
fn pick_each(base: &[String], local: &[String], remote: &[String]) -> Vec<String> {
    let mut merged: Vec<String> = remote
        .iter()
        .filter(|a| local.contains(a) || !base.contains(a))
        .cloned()
        .collect();
    for a in local {
        if !base.contains(a) && !merged.contains(a) {
            merged.push(a.clone());
        }
    }
    merged
}

/// Both sides changed since `base`, the version both had.
pub(crate) fn since(base: &Record, local: &Record, remote: &Record) -> Record {
    match (base, local, remote) {
        (Record::Preparation(b), Record::Preparation(l), Record::Preparation(r)) => {
            Record::Preparation(Preparation {
                id: l.id.clone(),
                occurrence: l.occurrence.clone(),
                title: pick(&b.title, &l.title, &r.title),
                done: pick(&b.done, &l.done, &r.done),
                intended: pick(&b.intended, &l.intended, &r.intended),
                lead: pick(&b.lead, &l.lead, &r.lead),
            })
        }
        (Record::Type(b), Record::Type(l), Record::Type(r)) => Record::Type(EventType {
            id: l.id.clone(),
            name: pick(&b.name, &l.name, &r.name),
            cues: pick(&b.cues, &l.cues, &r.cues),
            preparations: pick(&b.preparations, &l.preparations, &r.preparations),
        }),
        (
            Record::Absence {
                until: bu,
                absence: ba,
                ..
            },
            Record::Absence {
                occurrence,
                until: lu,
                absence: la,
            },
            Record::Absence {
                until: ru,
                absence: ra,
                ..
            },
        ) => Record::Absence {
            occurrence: occurrence.clone(),
            until: pick(bu, lu, ru),
            absence: pick(ba, la, ra),
        },
        (Record::Settings(b), Record::Settings(l), Record::Settings(r)) => {
            Record::Settings(Settings {
                frame: pick(&b.frame, &l.frame, &r.frame),
                // empty means all, so the list only counts as a whole
                calendars: pick(&b.calendars, &l.calendars, &r.calendars),
                hide_birthdays: pick(&b.hide_birthdays, &l.hide_birthdays, &r.hide_birthdays),
                paused: pick_each(&b.paused, &l.paused, &r.paused),
                notify: pick(&b.notify, &l.notify, &r.notify),
            })
        }
        _ => local.clone(),
    }
}

/// Both sides have the record without ever having shared it: nothing is lost, a tick wins, and in
/// the rest the server's version counts.
pub(crate) fn first_met(local: &Record, remote: &Record) -> Record {
    match (local, remote) {
        (Record::Preparation(l), Record::Preparation(r)) => Record::Preparation(Preparation {
            done: l.done || r.done,
            intended: r.intended.or(l.intended),
            ..r.clone()
        }),
        (Record::Type(l), Record::Type(r)) => {
            let mut both = r.clone();
            for c in &l.cues {
                if !both.cues.contains(c) {
                    both.cues.push(c.clone());
                }
            }
            for p in &l.preparations {
                if both.preparations.iter().all(|q| q.title != p.title) {
                    both.preparations.push(p.clone());
                }
            }
            Record::Type(both)
        }
        _ => remote.clone(),
    }
}
