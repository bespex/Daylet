//! Calendars and contacts as a source hands them over, and the occurrences made from them: the
//! phone's (`umsetzung.md` §3.2), read by the Android app from the system's tables and passed as
//! JSON, or a CalDAV/CardDAV account's, read by the desktop ([`crate::dav`]).
//!
//! Either way the source gives calendars, the occurrences of their events in a range (recurrences
//! resolved: by Android's `Instances`, or by `calcard`) and the birthdays of the contacts. Choosing
//! calendars, birthdays per year and dropping doubles happen here and in `daylet-core`, the same on
//! both devices.

use chrono::{NaiveDate, NaiveTime};
use daylet_core::{
    Birthday, Details, DetailsMap, Occurrence, OccurrenceKey, Origin, When, with_birthdays,
};
use serde::{Deserialize, Serialize};

/// What the app read, for the days `from` to `to`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceData {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    #[serde(default)]
    pub calendars: Vec<SourceCalendar>,
    #[serde(default)]
    pub events: Vec<SourceEvent>,
    #[serde(default)]
    pub birthdays: Vec<SourceBirthday>,
    /// The calendar objects the events come from, to change them (the desktop's; the phone writes
    /// through its calendar provider).
    #[serde(skip)]
    pub objects: Vec<CalendarObject>,
    /// Addresses of calendars that take no changes.
    #[serde(skip)]
    pub read_only: Vec<String>,
}

/// One calendar object on the server, as it was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarObject {
    /// `address` of its calendar.
    pub calendar: String,
    pub url: String,
    pub etag: Option<String>,
    pub body: String,
    /// The `UID` of its events.
    pub uid: String,
}

/// A calendar. `address` is the address of the collection on the server: read directly on the
/// desktop, from DAVx⁵ on the phone (the same address); for local calendars a name the app makes up.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceCalendar {
    pub address: String,
    pub name: String,
    #[serde(default)]
    pub account: String,
    /// ARGB as Android gives it.
    #[serde(default)]
    pub color: Option<i64>,
}

/// One occurrence of an event, in local time.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceEvent {
    /// `UID` of the event (`Events.UID_2445`); empty for some local calendars.
    #[serde(default)]
    pub uid: String,
    /// `address` of its calendar.
    pub calendar: String,
    #[serde(default)]
    pub title: String,
    pub date: NaiveDate,
    #[serde(default)]
    pub all_day: bool,
    /// `HH:MM`, not for all-day events.
    #[serde(default)]
    pub start: Option<String>,
    #[serde(default)]
    pub end: Option<String>,
    /// The day it ends, when that is a later one.
    #[serde(default)]
    pub end_date: Option<NaiveDate>,
    /// Its own reminders, minutes before the start (all-day: before midnight, also negative).
    #[serde(default)]
    pub reminders: Vec<i64>,
    #[serde(default)]
    pub place: String,
    /// An invitation the user has declined.
    #[serde(default)]
    pub declined: bool,
    /// One of a series.
    #[serde(default)]
    pub series: bool,
    /// For an occurrence of a series changed on its own: the day it was on before.
    #[serde(default)]
    pub original: Option<NaiveDate>,
    /// Its row in the phone's calendar, which stays when it is moved.
    #[serde(default)]
    pub row: Option<i64>,
}

/// A birthday from the contacts: `date` as Android keeps it, `yyyy-MM-dd` or `--MM-dd`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceBirthday {
    /// The contact's vCard `UID` (DAVx⁵: `RawContacts.SYNC1`), else a local key.
    pub uid: String,
    pub name: String,
    pub date: String,
}

impl SourceBirthday {
    fn birthday(&self) -> Option<Birthday> {
        let md = self.date.trim().trim_start_matches('-');
        let parts: Vec<&str> = md.split('-').collect();
        // `yyyy-MM-dd` leaves three parts, `--MM-dd` two
        let (m, d) = match parts[..] {
            [_, m, d] | [m, d] => (m.parse().ok()?, d.parse().ok()?),
            _ => return None,
        };
        NaiveDate::from_ymd_opt(2024, m, d)?; // a valid day in a leap year
        Some(Birthday {
            uid: self.uid.clone(),
            name: self.name.clone(),
            month: m,
            day: d,
        })
    }
}

fn time(s: Option<&str>) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(s?.trim(), "%H:%M").ok()
}

impl SourceEvent {
    /// The occurrence it is.
    pub(crate) fn key(&self) -> OccurrenceKey {
        self.occurrence().key
    }

    fn occurrence(&self) -> Occurrence {
        let when = match (self.all_day, time(self.start.as_deref())) {
            (false, Some(start)) => {
                let last = NaiveTime::from_hms_opt(23, 59, 0).unwrap_or(start);
                // the first day of an event that runs into a later one ends at midnight
                let end = match self.end_date {
                    Some(d) if d > self.date => last,
                    _ => time(self.end.as_deref()).unwrap_or(start),
                };
                When::Timed {
                    start,
                    end: end.max(start),
                }
            }
            _ => When::AllDay,
        };
        // Without a UID, title and start stand in (§3.4).
        let uid = if self.uid.trim().is_empty() {
            let start = self.start.as_deref().unwrap_or("");
            crate::edit::stand_in(&self.title, self.date, start)
        } else {
            self.uid.clone()
        };
        Occurrence {
            key: OccurrenceKey::new(uid, self.date),
            title: self.title.clone(),
            when,
            origin: Origin::Calendar(self.calendar.clone()),
            ends: self
                .end_date
                .filter(|d| *d > self.date)
                .map(|d| (d, time(self.end.as_deref()).unwrap_or(NaiveTime::MIN))),
            absence: Default::default(),
            paused: false,
        }
    }
}

impl SourceData {
    /// What the reminders need to know about the events.
    pub fn details(&self) -> DetailsMap {
        self.events
            .iter()
            .map(|e| {
                let o = e.occurrence();
                let details = Details {
                    series: e.series,
                    reminders: e.reminders.clone(),
                    place: e.place.clone(),
                    declined: e.declined,
                };
                ((o.key, o.when), details)
            })
            .collect()
    }

    /// The occurrences of the chosen calendars (`chosen` empty: all) and the birthdays.
    pub fn occurrences(&self, chosen: &[String], hide_birthdays: bool) -> Vec<Occurrence> {
        let events = self
            .events
            .iter()
            .filter(|e| chosen.is_empty() || chosen.contains(&e.calendar))
            .map(SourceEvent::occurrence)
            .collect();
        let birthdays: Vec<Birthday> = self
            .birthdays
            .iter()
            .filter(|_| !hide_birthdays)
            .filter_map(SourceBirthday::birthday)
            .collect();
        let dates = self.events.iter().map(|e| e.date);
        let from = self.from.or_else(|| dates.clone().min());
        let to = self.to.or_else(|| dates.max());
        match (from, to) {
            (Some(from), Some(to)) => with_birthdays(events, &birthdays, from, to),
            _ => with_birthdays(events, &[], NaiveDate::MIN, NaiveDate::MIN),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> SourceData {
        serde_json::from_str(
            r#"{
              "from": "2026-12-14", "to": "2027-01-31",
              "calendars": [
                {"address": "/dav/privat/", "name": "Privat", "account": "ich@example.org", "color": -16776961},
                {"address": "android:7", "name": "Feiertage"}
              ],
              "events": [
                {"uid": "a1", "calendar": "/dav/privat/", "title": "Zahnarzt", "date": "2026-12-18",
                 "start": "14:30", "end": "15:30"},
                {"uid": "", "calendar": "android:7", "title": "4. Advent", "date": "2026-12-20", "allDay": true},
                {"uid": "n1", "calendar": "/dav/privat/", "title": "Nachtzug", "date": "2026-12-19",
                 "start": "22:00", "end": "07:00", "endDate": "2026-12-20"}
              ],
              "birthdays": [
                {"uid": "lea", "name": "Lea", "date": "1990-12-19"},
                {"uid": "tom", "name": "Tom", "date": "--01-05"},
                {"uid": "bad", "name": "Kaputt", "date": "irgendwann"}
              ]
            }"#,
        )
        .unwrap()
    }

    #[test]
    fn events_and_birthdays_become_occurrences() {
        let occ = data().occurrences(&[], false);
        let titles: Vec<&str> = occ.iter().map(|o| o.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Zahnarzt",
                "Lea hat Geburtstag",
                "Nachtzug",
                "4. Advent",
                "Tom hat Geburtstag"
            ]
        );
        let night = &occ[2];
        assert!(matches!(night.when, When::Timed { start, end }
            if start.to_string() == "22:00:00" && end.to_string() == "23:59:00"));
        // without a UID, title and day stand in
        assert_eq!(occ[3].key.uid, "4. Advent@2026-12-20");
        assert_eq!(occ[4].key.day, NaiveDate::from_ymd_opt(2027, 1, 5).unwrap());
    }

    #[test]
    fn only_chosen_calendars_count_but_birthdays_always() {
        let occ = data().occurrences(&["android:7".into()], false);
        let titles: Vec<&str> = occ.iter().map(|o| o.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Lea hat Geburtstag", "4. Advent", "Tom hat Geburtstag"]
        );
    }
}
