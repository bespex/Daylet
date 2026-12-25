//! Editing an event for the frontends: the draft and its changes as JSON, and what moves along in
//! Daylet's own data. Writing the event itself is the platform's business (Android's calendar
//! provider, later CalDAV).

use chrono::{Datelike, Days, NaiveDate, NaiveDateTime, NaiveTime};
use daylet_core::types::preparation_id;
use daylet_core::{
    Change, Draft, Occurrence, OccurrenceKey, Repeat, Suggestion, accept, new_draft, recognise,
    room, sun_day,
};
use daylet_store::{Kind, Record, dismissed_id};
use serde::{Deserialize, Serialize};

use crate::{Data, TypePrepDto, hhmm, parse_date};

/// The time of an event being edited; days `YYYY-MM-DD`, times `HH:MM`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftDto {
    pub first: String,
    pub last: String,
    pub from: String,
    pub until: String,
    pub all_day: bool,
    /// The length, worked out here; not read.
    #[serde(default)]
    pub minutes: i64,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ChangeDto {
    Day { date: String },
    ShiftDay { days: i64 },
    From { time: String },
    Until { time: String },
    LastDay { date: String },
    AllDay { on: bool },
    Length { minutes: i64 },
}

fn time(s: &str) -> Result<NaiveTime, String> {
    NaiveTime::parse_from_str(s, "%H:%M").map_err(|e| format!("{s}: {e}"))
}

impl DraftDto {
    /// The draft after a change.
    pub fn change(&self, change: &ChangeDto) -> Result<DraftDto, String> {
        let d = self.draft()?.change(match change {
            ChangeDto::Day { date } => Change::Day(parse_date(date)?),
            ChangeDto::ShiftDay { days } => Change::ShiftDay(*days),
            ChangeDto::From { time: t } => Change::From(time(t)?),
            ChangeDto::Until { time: t } => Change::Until(time(t)?),
            ChangeDto::LastDay { date } => Change::LastDay(parse_date(date)?),
            ChangeDto::AllDay { on } => Change::AllDay(*on),
            ChangeDto::Length { minutes } => Change::Length(*minutes),
        });
        Ok(Self::of(d))
    }

    pub(crate) fn of(d: Draft) -> Self {
        DraftDto {
            first: d.first.to_string(),
            last: d.last.to_string(),
            from: hhmm(d.from),
            until: hhmm(d.until),
            all_day: d.all_day,
            minutes: d.minutes(),
        }
    }

    pub(crate) fn draft(&self) -> Result<Draft, String> {
        Ok(Draft {
            first: parse_date(&self.first)?,
            last: parse_date(&self.last)?,
            from: time(&self.from)?,
            until: time(&self.until)?,
            all_day: self.all_day,
        })
    }
}

/// A day to choose: how much of it is free, for the line under it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayChoiceDto {
    pub date: String,
    pub free_percent: i64,
}

/// The day an event is being placed on; times in minutes since midnight.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomDto {
    pub start: u32,
    pub end: u32,
    pub taken: Vec<[u32; 2]>,
    /// Titles of what lies at the same time.
    pub clashes: Vec<String>,
    /// The week around it, free time without the event itself.
    pub week: Vec<DayChoiceDto>,
}

/// The type that fits a title, offered while a new event is typed.
#[derive(Debug, Serialize)]
pub struct OfferDto {
    pub name: String,
    pub preparations: Vec<TypePrepDto>,
}

/// A preparation on the sheet of its event.
#[derive(Debug, Serialize)]
pub struct EventPrepDto {
    pub id: String,
    pub title: String,
    pub done: bool,
    pub lead: &'static str,
}

/// `daily`, `weekly`, `monthly`, `yearly` or `other` for an `RRULE`.
pub fn repeat_name(rule: &str) -> &'static str {
    match daylet_core::repeat(rule) {
        Repeat::Daily => "daily",
        Repeat::Weekly => "weekly",
        Repeat::Monthly => "monthly",
        Repeat::Yearly => "yearly",
        Repeat::Other => "other",
    }
}

impl Data {
    /// What is taken on the day of `draft`; `except` is the event itself, where it is now.
    pub fn room(
        &self,
        draft: &DraftDto,
        except: Option<&OccurrenceKey>,
        now: NaiveDateTime,
    ) -> Result<RoomDto, String> {
        let draft = draft.draft()?;
        let st = self.state();
        let r = room(&draft, except, st.settings.frame, &st.occurrences);
        let others: Vec<Occurrence> = st
            .occurrences
            .iter()
            .filter(|o| Some(&o.key) != except)
            .cloned()
            .collect();
        let monday = draft.first - Days::new(draft.first.weekday().num_days_from_monday().into());
        Ok(RoomDto {
            start: r.start,
            end: r.end,
            taken: r.taken.iter().map(|t| [t.start, t.end]).collect(),
            clashes: r
                .taken
                .into_iter()
                .filter(|t| t.clashes)
                .map(|t| t.title)
                .collect(),
            week: monday
                .iter_days()
                .take(7)
                .map(|d| DayChoiceDto {
                    date: d.to_string(),
                    free_percent: sun_day(d, st.settings.frame, now, &others).free_percent,
                })
                .collect(),
        })
    }

    /// The days of the month `date` lies in.
    pub fn month(&self, date: NaiveDate, now: NaiveDateTime) -> Vec<DayChoiceDto> {
        let st = self.state();
        let first = date.with_day(1).unwrap_or(date);
        first
            .iter_days()
            .take_while(|d| d.month() == first.month())
            .map(|d| DayChoiceDto {
                date: d.to_string(),
                free_percent: sun_day(d, st.settings.frame, now, &st.occurrences).free_percent,
            })
            .collect()
    }

    /// Where a new event on `day` is laid first.
    pub fn new_event(&self, day: NaiveDate, now: NaiveDateTime) -> DraftDto {
        let st = self.state();
        DraftDto::of(new_draft(day, now, st.settings.frame, &st.occurrences))
    }

    /// The preparations of one event, open and done.
    pub fn event_preparations(&self, key: &OccurrenceKey) -> Vec<EventPrepDto> {
        self.state()
            .preparations
            .iter()
            .filter(|p| &p.occurrence == key)
            .map(|p| EventPrepDto {
                id: p.id.clone(),
                title: p.title.clone(),
                done: p.done,
                lead: crate::lead_name(p.lead),
            })
            .collect()
    }

    fn type_for(&self, key: OccurrenceKey, title: &str) -> Option<Suggestion> {
        let occ = Occurrence {
            key,
            title: title.into(),
            when: daylet_core::When::AllDay,
            origin: Default::default(),
            ends: None,
            absence: Default::default(),
            paused: false,
        };
        let st = self.state();
        let (t, reason) = recognise(&occ, &st.types)?;
        (!t.preparations.is_empty()).then(|| Suggestion {
            occurrence: occ.key.clone(),
            title: occ.title.clone(),
            type_id: t.id.clone(),
            type_name: t.name.clone(),
            reason,
            preparations: t.preparations.clone(),
        })
    }

    /// The preparations an event with this title usually needs.
    pub fn offer(&self, title: &str) -> Option<OfferDto> {
        let s = self.type_for(OccurrenceKey::new("", NaiveDate::MIN), title)?;
        Some(OfferDto {
            name: s.type_name,
            preparations: s.preparations.iter().map(TypePrepDto::of).collect(),
        })
    }

    /// Take the offer for a new event: its type's preparations with their leads.
    pub fn take_offer(&self, key: &OccurrenceKey, title: &str) -> Result<(), String> {
        let s = self
            .type_for(key.clone(), title)
            .ok_or("no type fits this title")?;
        let all: Vec<usize> = (0..s.preparations.len()).collect();
        let mut st = self.state();
        for p in accept(&s, &all) {
            if st.preparations.iter().all(|q| q.id != p.id) {
                st.save(Record::Preparation(p.clone()))?;
                st.preparations.push(p);
            }
        }
        Ok(())
    }

    /// An occurrence was moved by Daylet: its preparations, an ignored suggestion and what was said
    /// about it go along.
    /// A resolution for a day (*↑*) stays; it never counts beyond the event.
    pub fn move_event(&self, from: &OccurrenceKey, to: &OccurrenceKey) -> Result<(), String> {
        if from == to {
            return Ok(());
        }
        let mut st = self.state();
        let mut moved = Vec::new();
        for p in st.preparations.iter().filter(|p| &p.occurrence == from) {
            let old = p.id.clone();
            let mut p = p.clone();
            p.occurrence = to.clone();
            // ids made from the event name the new day, so the other device finds them as well
            if old.starts_with(&dismissed_id(from)) {
                p.id = preparation_id(to, &p.title);
            }
            moved.push((old, p));
        }
        for (old, mut p) in moved {
            if p.id != old && st.preparations.iter().any(|q| q.id == p.id) {
                p.id = st.new_id(&p.id);
            }
            st.save(Record::Preparation(p.clone()))?;
            if p.id != old {
                st.forget(Kind::Preparation, &old)?;
            }
            if let Some(q) = st.preparations.iter_mut().find(|q| q.id == old) {
                *q = p;
            }
        }
        if st.dismissed.contains(from) {
            st.save(Record::Dismissed(to.clone()))?;
            st.forget(Kind::Dismissed, &dismissed_id(from))?;
            st.dismissed.remove(from);
            st.dismissed.insert(to.clone());
        }
        if let Some(absence) = st.answers.remove(from) {
            st.forget(Kind::Absence, &dismissed_id(from))?;
            drop(st);
            self.answer(to, Some(absence), None)?;
        }
        Ok(())
    }
}

/// The key of an event without a UID, as [`crate::source`] makes it from title and start.
pub fn stand_in(title: &str, date: NaiveDate, start: &str) -> String {
    format!("{}@{}{}", title.trim(), date, start)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Events, key};
    use daylet_store::Store;

    #[test]
    fn a_change_from_the_frontend() {
        let d: DraftDto = serde_json::from_str(
            r#"{"first":"2026-12-18","last":"2026-12-18","from":"14:30","until":"15:30","allDay":false}"#,
        )
        .unwrap();
        let c: ChangeDto = serde_json::from_str(r#"{"kind":"from","time":"23:45"}"#).unwrap();
        let d = d.change(&c).unwrap();
        assert_eq!(
            (d.last.as_str(), d.until.as_str(), d.minutes),
            ("2026-12-19", "00:45", 60)
        );
        let c: ChangeDto = serde_json::from_str(r#"{"kind":"lastDay","date":"bald"}"#).unwrap();
        assert!(d.change(&c).is_err());
    }

    #[test]
    fn a_new_event_finds_its_room_and_takes_the_offer() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let now = today.and_hms_opt(8, 0, 0).unwrap();
        let data = Data::with_store(Store::in_memory().unwrap(), today, Events::Phone).unwrap();
        data.set_phone(
            r#"{"from":"2026-12-14","to":"2027-01-31","events":[{"uid":"m","calendar":"c",
            "title":"Markt","date":"2026-12-19","start":"09:00","end":"11:00"}]}"#,
        )
        .unwrap();
        let d = data.new_event(today.succ_opt().unwrap(), now);
        assert_eq!((d.from.as_str(), d.until.as_str()), ("11:00", "12:00"));
        let early = d
            .change(&ChangeDto::From {
                time: "10:00".into(),
            })
            .unwrap();
        let r = data.room(&early, None, now).unwrap();
        assert_eq!(
            (r.clashes, r.taken),
            (vec!["Markt".into()], vec![[540, 660]])
        );
        assert_eq!(r.week[0].date, "2026-12-14");
        assert!(r.week[5].free_percent < r.week[4].free_percent);
        // the event itself takes no room
        let market = key("m", "2026-12-19").unwrap();
        let r = data.room(&early, Some(&market), now).unwrap();
        assert!(r.clashes.is_empty() && r.week[5].free_percent == 100);
        assert_eq!(data.month(today, now).len(), 31);

        assert!(data.offer("Kaffee").is_none());
        assert_eq!(data.offer("Zahnarzt").unwrap().name, "Arzttermin");
        let new = key("n", "2026-12-21").unwrap();
        data.take_offer(&new, "Zahnarzt").unwrap();
        data.take_offer(&new, "Zahnarzt").unwrap();
        assert_eq!(data.event_preparations(&new).len(), 1);
    }

    #[test]
    fn preparations_move_with_the_event() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let data = Data::with_store(Store::in_memory().unwrap(), today, Events::Phone).unwrap();
        let phone = |date: &str| {
            let json = format!(
                r#"{{"from":"2026-12-14","to":"2027-01-31","events":[{{"uid":"a","calendar":"c",
                "title":"Zahnarzt","date":"{date}","start":"14:30","end":"15:30"}}]}}"#
            );
            data.set_phone(&json).unwrap();
        };
        phone("2026-12-18");
        let (old, new) = (
            key("a", "2026-12-18").unwrap(),
            key("a", "2026-12-21").unwrap(),
        );
        data.add_preparation(&old, "Karte einstecken").unwrap();
        data.dismiss(old.clone(), true).unwrap();
        data.move_event(&old, &new).unwrap();
        phone("2026-12-21");
        let at = |d: &str| {
            let day = parse_date(d).unwrap();
            data.day(day, today.and_hms_opt(8, 0, 0).unwrap())
        };
        assert!(at("2026-12-18").due.is_empty());
        let there = at("2026-12-21");
        assert_eq!(there.due[0].title, "Karte einstecken");
        assert_eq!(there.due[0].id, "a@2026-12-21#karte-einstecken");
        assert!(there.suggestion.is_none());
        // and back (undo)
        data.move_event(&new, &old).unwrap();
        phone("2026-12-18");
        assert_eq!(at("2026-12-18").due.len(), 1);
    }
}
