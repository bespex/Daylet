//! One preparation on its sheet (`app-beschreibung.md` §4), and keeping preparations with their
//! event when it is moved outside Daylet.
//!
//! A preparation belongs to an occurrence by UID and day. When the calendars are read and that day is
//! gone, the event was moved elsewhere (on the other device, by the organiser): what is certain moves
//! along by itself, for the rest Daylet asks ([`LostDto`]). Entries of past days go only after the
//! calendars were read, else an event moved meanwhile would lose its preparations at the start.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use chrono::{Days, NaiveDate, NaiveDateTime};
use daylet_core::schedule::due_day;
use daylet_core::types::preparation_id;
use daylet_core::{Lead, OccurrenceKey, Preparation};
use daylet_store::{Kind, Record, dismissed_id};
use serde::{Deserialize, Serialize};

use crate::source::SourceEvent;
use crate::{Data, SlotDto, State, calendar_of, lead_name};

/// The events without a UID that have preparations: which row of the phone's calendar each is.
const ROWS: &str = "device.rows";

/// The occurrences something is kept for that this device has seen in its calendars, as
/// [`dismissed_id`]. Through the sync another device may name a day this one's calendars do not know
/// yet: then nothing has left its day, and moving it back would send the two in circles.
const SEEN: &str = "device.seen";

/// How long after its day a preparation still waits for the answer where it belongs.
const ASK_FOR: Days = Days::new(7);

/// A preparation as its sheet shows it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreparationDto {
    pub id: String,
    pub title: String,
    pub done: bool,
    pub lead: &'static str,
    /// Its event: with `calendar` and `slot` what it takes to open the event's sheet.
    pub uid: String,
    pub date: String,
    pub event: String,
    pub calendar: Option<String>,
    pub slot: Option<SlotDto>,
    /// *Für heute vornehmen* makes sense: open, and not under *Heute* anyway.
    pub may_intend: bool,
    /// Resolved for a day: it can be laid back to *Voraus*.
    pub may_lay_back: bool,
}

/// What the sheet changes; what is missing stays.
#[derive(Debug, Default, Deserialize)]
pub struct PreparationChange {
    pub title: Option<String>,
    pub lead: Option<String>,
}

/// Preparations whose occurrence is gone while its event is still there on other days.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LostDto {
    pub uid: String,
    /// The day it was on.
    pub date: String,
    pub title: String,
    /// The open ones, by name.
    pub preparations: Vec<String>,
    /// The day of the event they could go to.
    pub to: String,
}

/// The lead of this name, as [`PreparationDto::lead`] gives it.
pub fn parse_lead(name: &str) -> Result<Lead, String> {
    Lead::ALL
        .into_iter()
        .find(|l| lead_name(*l) == name)
        .ok_or_else(|| format!("unknown lead {name}"))
}

impl State {
    /// The event of an occurrence went to this day, for certain; `None` if it is still there, was
    /// deleted or could be any of several days.
    fn moved_to(&self, key: &OccurrenceKey, rows: &BTreeMap<String, i64>) -> Option<OccurrenceKey> {
        let events = &self.source.events;
        if events.iter().any(|e| &e.key() == key) {
            return None;
        }
        // one occurrence of a series says itself where it was
        let exception = |e: &&SourceEvent| e.uid == key.uid && e.original == Some(key.day);
        if let Some(e) = events.iter().find(exception) {
            return Some(e.key());
        }
        let row = rows.get(&dismissed_id(key));
        let mut days = events.iter().filter(|e| {
            e.uid == key.uid || row.is_some() && e.uid.is_empty() && e.row == row.copied()
        });
        let first = days.next()?;
        // the same event in two calendars may lie on two days
        (!first.series && days.all(|e| !e.series && e.date == first.date)).then(|| first.key())
    }

    fn rows(&self) -> BTreeMap<String, i64> {
        let kept = self.store.as_ref().and_then(|s| s.meta(ROWS).ok()?);
        kept.and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn keep_rows(&self, rows: &BTreeMap<String, i64>) -> Result<(), String> {
        if let Some(store) = &self.store {
            let json = serde_json::to_string(rows).map_err(|e| e.to_string())?;
            store.set_meta(ROWS, &json)?;
        }
        Ok(())
    }

    /// An event without a UID gets a preparation: its row finds it again when it is moved.
    pub(crate) fn note_row(&self, key: &OccurrenceKey) -> Result<(), String> {
        let event = self
            .source
            .events
            .iter()
            .find(|e| e.uid.is_empty() && !e.series && &e.key() == key);
        let Some(row) = event.and_then(|e| e.row) else {
            return Ok(());
        };
        let mut rows = self.rows();
        if rows.insert(dismissed_id(key), row) != Some(row) {
            self.keep_rows(&rows)?;
        }
        Ok(())
    }

    /// `None`: a store from before this was noted; then all count as seen.
    fn seen(&self) -> Option<BTreeSet<String>> {
        let kept = self.store.as_ref().and_then(|s| s.meta(SEEN).ok()?);
        kept.and_then(|s| serde_json::from_str(&s).ok())
    }

    fn keep_seen(&self, seen: &BTreeSet<String>) -> Result<(), String> {
        if let Some(store) = &self.store {
            let json = serde_json::to_string(seen).map_err(|e| e.to_string())?;
            store.set_meta(SEEN, &json)?;
        }
        Ok(())
    }

    /// Something is kept for an event that is there.
    pub(crate) fn note_seen(&self, key: &OccurrenceKey) -> Result<(), String> {
        let Some(mut seen) = self.seen() else {
            return Ok(());
        };
        if self.source.events.iter().any(|e| &e.key() == key) && seen.insert(dismissed_id(key)) {
            self.keep_seen(&seen)?;
        }
        Ok(())
    }

    /// The occurrences something is kept for.
    fn kept_keys(&self) -> HashSet<&OccurrenceKey> {
        self.preparations
            .iter()
            .map(|p| &p.occurrence)
            .chain(self.fits.keys())
            .chain(self.answers.keys())
            .collect()
    }

    /// After the calendars or what is kept changed: what is there now is seen, what left its day
    /// stays so until it has gone along.
    fn look(&self) -> Result<(), String> {
        let there: HashSet<OccurrenceKey> = self.source.events.iter().map(|e| e.key()).collect();
        let before = self.seen();
        let now: BTreeSet<String> = self
            .kept_keys()
            .into_iter()
            .filter(|k| {
                there.contains(k)
                    || before
                        .as_ref()
                        .is_none_or(|seen| seen.contains(&dismissed_id(k)))
            })
            .map(dismissed_id)
            .collect();
        if before.as_ref() == Some(&now) {
            return Ok(());
        }
        self.keep_seen(&now)
    }

    /// All that lost its occurrence and needs an answer, by day.
    fn all_lost(&self, today: NaiveDate) -> Vec<LostDto> {
        let (Some(from), Some(to)) = (self.source.from, self.source.to) else {
            return Vec::new();
        };
        let since = today.checked_sub_days(ASK_FOR).unwrap_or(today).max(from);
        let keys: std::collections::BTreeSet<(NaiveDate, &OccurrenceKey)> = self
            .preparations
            .iter()
            .filter(|p| !p.done && (since..=to).contains(&p.occurrence.day))
            .map(|p| (p.occurrence.day, &p.occurrence))
            .collect();
        keys.into_iter()
            .filter_map(|(day, key)| {
                let its = || self.source.events.iter().filter(|e| e.uid == key.uid);
                if key.uid.is_empty() || its().any(|e| e.date == day) {
                    return None;
                }
                let next = its()
                    .filter(|e| e.date >= today)
                    .min_by_key(|e| ((e.date - day).num_days().abs(), e.date))?;
                Some(LostDto {
                    uid: key.uid.clone(),
                    date: day.to_string(),
                    title: next.title.clone(),
                    preparations: self
                        .preparations
                        .iter()
                        .filter(|p| &p.occurrence == key && !p.done)
                        .map(|p| p.title.clone())
                        .collect(),
                    to: next.date.to_string(),
                })
            })
            .collect()
    }

    /// The first of them, for the card.
    pub(crate) fn lost(&self, today: NaiveDate) -> Option<LostDto> {
        let seen = self.seen();
        let here = |l: &LostDto| {
            let id = format!("{}@{}", l.uid, l.date);
            seen.as_ref().is_none_or(|s| s.contains(&id))
        };
        self.all_lost(today).into_iter().find(here)
    }

    pub(crate) fn take_out(
        &mut self,
        gone: impl Fn(&Preparation) -> bool,
    ) -> Result<Vec<Preparation>, String> {
        let removed: Vec<Preparation> = self
            .preparations
            .iter()
            .filter(|p| gone(p))
            .cloned()
            .collect();
        for p in &removed {
            self.forget(Kind::Preparation, &p.id)?;
            self.preparations.retain(|q| q.id != p.id);
        }
        Ok(removed)
    }
}

impl Data {
    /// The preparation `id` with its event; `None` if either is gone.
    pub fn preparation_detail(&self, id: &str, now: NaiveDateTime) -> Option<PreparationDto> {
        let st = self.state();
        let p = st.preparations.iter().find(|p| p.id == id)?;
        let o = st.occurrences.iter().find(|o| o.key == p.occurrence)?;
        let (day, today) = (o.key.day, now.date());
        Some(PreparationDto {
            id: p.id.clone(),
            title: p.title.clone(),
            done: p.done,
            lead: lead_name(p.lead),
            uid: o.key.uid.clone(),
            date: day.to_string(),
            event: o.title.clone(),
            calendar: calendar_of(&o.origin),
            slot: SlotDto::of(o.when),
            may_intend: !p.done && day > today && due_day(p, day, today) != today,
            may_lay_back: !p.done && day > today && p.intended.is_some(),
        })
    }

    /// A freely typed preparation with its lead.
    pub fn add_preparation_with(
        &self,
        key: &OccurrenceKey,
        title: &str,
        lead: Lead,
    ) -> Result<(), String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("empty title".into());
        }
        self.occurrence(key)?;
        let mut st = self.state();
        let mut id = preparation_id(key, title);
        if st.preparations.iter().any(|p| p.id == id) {
            id = st.new_id(&id);
        }
        let p = Preparation::new(id, key.clone(), title, lead);
        st.save(Record::Preparation(p.clone()))?;
        st.preparations.push(p);
        Ok(())
    }

    /// Another name or lead for this one event; its type stays as it is.
    pub fn change_preparation(&self, id: &str, change: &PreparationChange) -> Result<(), String> {
        let title = change.title.as_deref().map(str::trim);
        if title == Some("") {
            return Err("empty title".into());
        }
        let lead = change.lead.as_deref().map(parse_lead).transpose()?;
        self.preparation(id, |p| {
            if let Some(t) = title {
                p.title = t.into();
            }
            if let Some(l) = lead {
                p.lead = l;
            }
        })
    }

    /// *Entfernen*; [`Data::restore_removed`] brings it back.
    pub fn remove_preparation(&self, id: &str) -> Result<(), String> {
        let mut st = self.state();
        let removed = st.take_out(|p| p.id == id)?;
        if removed.is_empty() {
            return Err(format!("unknown preparation {id}"));
        }
        st.removed = removed;
        Ok(())
    }

    /// The answer to [`LostDto`]: they go to the event on `to`, or (`None`) away.
    pub fn settle_lost(&self, key: &OccurrenceKey, to: Option<NaiveDate>) -> Result<(), String> {
        match to {
            Some(day) => self.move_event(key, &OccurrenceKey::new(key.uid.clone(), day)),
            None => {
                let mut st = self.state();
                st.removed = st.take_out(|p| &p.occurrence == key)?;
                Ok(())
            }
        }
    }

    /// *Rückgängig* for what was removed last.
    pub fn restore_removed(&self) -> Result<(), String> {
        let mut st = self.state();
        for p in std::mem::take(&mut st.removed) {
            if st.preparations.iter().all(|q| q.id != p.id) {
                st.save(Record::Preparation(p.clone()))?;
                st.preparations.push(p);
            }
        }
        Ok(())
    }

    /// What belongs to an event that was moved outside Daylet goes along.
    pub(crate) fn follow_events(&self) {
        let moves: Vec<(OccurrenceKey, OccurrenceKey)> = {
            let st = self.state();
            if st.source.events.is_empty() {
                return;
            }
            let rows = st.rows();
            let seen = st.seen();
            st.kept_keys()
                .into_iter()
                .filter(|k| {
                    seen.as_ref()
                        .is_none_or(|seen| seen.contains(&dismissed_id(k)))
                })
                .filter_map(|k| Some((k.clone(), st.moved_to(k, &rows)?)))
                .collect()
        };
        for (from, to) in moves {
            if let Err(e) = self.move_event(&from, &to) {
                eprintln!(
                    "daylet: what belongs to {} did not move along: {e}",
                    from.uid
                );
            }
        }
        if let Err(e) = self.state().look() {
            eprintln!("daylet: what was seen is not kept: {e}");
        }
    }

    /// Drops what belongs to past days (`umsetzung.md` §3.3), once the calendars were read: what was
    /// moved has gone along by then, and what waits for an answer stays a while.
    pub fn tidy(&self, today: NaiveDate) -> Result<bool, String> {
        let mut st = self.state();
        if !st.read {
            return Ok(false);
        }
        let waiting: HashSet<OccurrenceKey> = st
            .all_lost(today)
            .into_iter()
            .filter_map(|l| Some(OccurrenceKey::new(l.uid, l.date.parse().ok()?)))
            .collect();
        let Some(store) = &st.store else {
            return Ok(false);
        };
        let gone = store.prune_except(
            today,
            |r| matches!(r, Record::Preparation(p) if waiting.contains(&p.occurrence)),
        )?;
        if gone == 0 {
            return Ok(false);
        }
        let records = store.load()?.records;
        st.fill(records);
        let mut rows = st.rows();
        let before = rows.len();
        rows.retain(|k, _| {
            st.preparations
                .iter()
                .any(|p| &dismissed_id(&p.occurrence) == k)
        });
        if rows.len() != before {
            st.keep_rows(&rows)?;
        }
        if st.source.from.is_some() {
            st.unfold();
        } else {
            st.mark();
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Events, key};
    use daylet_store::Store;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn at(day: u32) -> NaiveDateTime {
        d(day).and_hms_opt(8, 0, 0).unwrap()
    }

    fn phone(data: &Data, events: &str) {
        let json = format!(r#"{{"from":"2026-12-04","to":"2027-01-31","events":[{events}]}}"#);
        data.set_phone(&json).unwrap();
    }

    fn event(more: &str, day: u32) -> String {
        format!(
            r#"{{"calendar":"c","title":"Amt","date":"2026-12-{day}","start":"09:00","end":"10:00",{more}}}"#
        )
    }

    fn data(events: &str) -> Data {
        let store = Store::in_memory().unwrap();
        let data = Data::with_store(store, d(16), Events::Phone).unwrap();
        phone(&data, events);
        data
    }

    fn there(data: &Data, uid: &str, day: u32) -> usize {
        data.event_preparations(&OccurrenceKey::new(uid, d(day)))
            .len()
    }

    #[test]
    fn a_typed_preparation_reports_in_time() {
        let data = data(&event(r#""uid":"a""#, 21));
        let k = key("a", "2026-12-21").unwrap();
        data.add_preparation_with(&k, "Formular", Lead::ThreeDays)
            .unwrap();
        assert!(data.day(d(17), at(16)).ahead.is_empty());
        assert_eq!(data.day(d(18), at(18)).ahead[0].preparations.len(), 1);
        assert_eq!(data.day(d(20), at(20)).due.len(), 1);
    }

    #[test]
    fn the_sheet_changes_removes_and_restores() {
        let data = data(&event(r#""uid":"a""#, 21));
        let k = key("a", "2026-12-21").unwrap();
        data.add_preparation(&k, "Formular").unwrap();
        let id = data.event_preparations(&k)[0].id.clone();
        let change =
            |json: &str| data.change_preparation(&id, &serde_json::from_str(json).unwrap());
        change(r#"{"lead":"oneWeek"}"#).unwrap();
        change(r#"{"title":" Formular holen "}"#).unwrap();
        assert!(change(r#"{"title":" "}"#).is_err());
        assert!(change(r#"{"lead":"bald"}"#).is_err());
        let p = data.preparation_detail(&id, at(16)).unwrap();
        assert_eq!((p.title.as_str(), p.lead), ("Formular holen", "oneWeek"));
        assert_eq!((p.event.as_str(), p.may_intend), ("Amt", true));
        assert!(!p.may_lay_back);
        data.preparation(&id, |p| p.intended = Some(d(16))).unwrap();
        let p = data.preparation_detail(&id, at(16)).unwrap();
        assert_eq!((p.may_intend, p.may_lay_back), (false, true));

        data.remove_preparation(&id).unwrap();
        assert!(data.preparation_detail(&id, at(16)).is_none());
        assert!(data.remove_preparation(&id).is_err());
        data.restore_removed().unwrap();
        assert_eq!(data.event_preparations(&k)[0].title, "Formular holen");
    }

    #[test]
    fn an_event_moved_elsewhere_takes_its_preparations_along() {
        let data = data(&event(r#""uid":"a""#, 17));
        let k = key("a", "2026-12-17").unwrap();
        data.add_preparation(&k, "Formular").unwrap();
        data.state().fits.insert(k.clone(), false);
        phone(&data, &event(r#""uid":"a""#, 21));
        assert_eq!((there(&data, "a", 17), there(&data, "a", 21)), (0, 1));
        assert!(
            data.state()
                .fits
                .contains_key(&key("a", "2026-12-21").unwrap())
        );
        // deleted: nothing to go to, nothing to ask
        phone(&data, &event(r#""uid":"b""#, 21));
        assert_eq!(there(&data, "a", 21), 1);
        assert!(data.day(d(16), at(16)).lost.is_none());
    }

    #[test]
    fn a_start_after_the_old_day_loses_nothing() {
        let dir = std::env::temp_dir().join(format!("daylet-moved-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = Data::open(&dir, d(16), Events::Phone).unwrap();
        phone(
            &first,
            &[event(r#""uid":"a""#, 17), event(r#""uid":"b""#, 17)].join(","),
        );
        for uid in ["a", "b"] {
            first
                .add_preparation(&key(uid, "2026-12-17").unwrap(), "Formular")
                .unwrap();
        }
        drop(first);
        let later = Data::open(&dir, d(19), Events::Phone).unwrap();
        assert!(!later.tidy(d(19)).unwrap(), "nothing was read yet");
        phone(
            &later,
            &[event(r#""uid":"a""#, 21), event(r#""uid":"b""#, 17)].join(","),
        );
        assert!(later.tidy(d(19)).unwrap());
        assert_eq!((there(&later, "a", 21), there(&later, "b", 17)), (1, 0));
        drop(later);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn one_without_a_uid_is_found_by_its_row() {
        let data = data(&event(r#""row":7"#, 17));
        let uid = data.day(d(17), at(16)).agenda[0].uid.clone();
        data.add_preparation(&key(uid, "2026-12-17").unwrap(), "Formular")
            .unwrap();
        phone(
            &data,
            &[event(r#""row":8"#, 18), event(r#""row":7"#, 21)].join(","),
        );
        assert_eq!(data.day(d(21), at(16)).due.len(), 1);
        assert!(data.day(d(18), at(16)).due.is_empty());
    }

    #[test]
    fn a_series_goes_along_where_it_says_so_and_asks_else() {
        let series = |days: &[u32]| -> String {
            let all: Vec<String> = days
                .iter()
                .map(|n| event(r#""uid":"s","series":true"#, *n))
                .collect();
            all.join(",")
        };
        let data = data(&series(&[16, 23, 30]));
        let k = key("s", "2026-12-23").unwrap();
        data.add_preparation(&k, "Matte").unwrap();
        let moved = event(r#""uid":"s","series":true,"original":"2026-12-23""#, 24);
        phone(&data, &format!("{},{moved}", series(&[16, 30])));
        assert_eq!(there(&data, "s", 24), 1);

        // now the whole series lies on another weekday
        phone(&data, &series(&[17, 22, 29]));
        let lost = data.day(d(16), at(16)).lost.unwrap();
        assert_eq!(
            (lost.date.as_str(), lost.to.as_str()),
            ("2026-12-24", "2026-12-22")
        );
        assert_eq!(lost.preparations, ["Matte"]);
        // it waits a week beyond its day
        data.tidy(d(28)).unwrap();
        assert_eq!(there(&data, "s", 24), 1);
        let from = key("s", "2026-12-24").unwrap();
        data.settle_lost(&from, None).unwrap();
        assert!(data.day(d(16), at(16)).lost.is_none());
        data.restore_removed().unwrap();
        data.settle_lost(&from, Some(d(22))).unwrap();
        assert_eq!(there(&data, "s", 22), 1);
        assert!(data.day(d(16), at(16)).lost.is_none());
    }
}
