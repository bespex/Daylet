use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime};

use crate::Absence;

/// How long before its event a preparation becomes due (`app-beschreibung.md` §2).
///
/// Deliberately only four steps; there is no free choice of days.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lead {
    /// On the day of the event (default, also for freely typed preparations).
    #[default]
    SameDay,
    /// The day before the event.
    DayBefore,
    /// Three days before the event.
    ThreeDays,
    /// One week before the event.
    OneWeek,
}

impl Lead {
    /// All steps in the order the UI cycles through them.
    pub const ALL: [Lead; 4] = [
        Lead::SameDay,
        Lead::DayBefore,
        Lead::ThreeDays,
        Lead::OneWeek,
    ];

    /// Number of days before the event.
    pub fn days(self) -> u64 {
        match self {
            Lead::SameDay => 0,
            Lead::DayBefore => 1,
            Lead::ThreeDays => 3,
            Lead::OneWeek => 7,
        }
    }

    /// The next step, wrapping around (a click on the lead tag under *Typen*).
    pub fn next(self) -> Lead {
        let i = Lead::ALL.iter().position(|&l| l == self).unwrap_or(0);
        Lead::ALL[(i + 1) % Lead::ALL.len()]
    }

    /// From this day on the preparation is possible (*Voraus*, „jetzt möglich“).
    ///
    /// Saturates at the earliest representable date instead of panicking.
    pub fn before(self, event_day: NaiveDate) -> NaiveDate {
        sub_days(event_day, self.days())
    }

    /// On this day the preparation must be done (*Heute*): the event day for [`Lead::SameDay`],
    /// the day before for every longer lead.
    pub fn must(self, event_day: NaiveDate) -> NaiveDate {
        sub_days(event_day, self.days().min(1))
    }
}

fn sub_days(day: NaiveDate, n: u64) -> NaiveDate {
    day.checked_sub_days(Days::new(n)).unwrap_or(NaiveDate::MIN)
}

/// Identifies one occurrence of an event: the UID from the calendar or address book and the day
/// of the occurrence (for a recurring event the day of its `RECURRENCE-ID`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OccurrenceKey {
    pub uid: String,
    pub day: NaiveDate,
}

impl OccurrenceKey {
    pub fn new(uid: impl Into<String>, day: NaiveDate) -> Self {
        Self {
            uid: uid.into(),
            day,
        }
    }
}

/// When an occurrence takes place on its day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum When {
    /// All day, e.g. a birthday or the bin collection. Sorts before timed entries.
    AllDay,
    /// From `start` to `end` on the day of the occurrence.
    Timed { start: NaiveTime, end: NaiveTime },
}

/// Where an occurrence comes from; types recognise events by it (`app-beschreibung.md` §5).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Origin {
    /// A calendar, identified by the address of its collection (the same on every device).
    Calendar(String),
    /// A birthday from the address book (`BDAY` of a contact, or the server's birthday calendar).
    Contacts,
}

impl Default for Origin {
    fn default() -> Self {
        Origin::Calendar(String::new())
    }
}

/// One concrete occurrence of an event, recurrences already resolved by the event source.
///
/// One that runs over several days has the day it begins as its day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Occurrence {
    pub key: OccurrenceKey,
    pub title: String,
    /// On its first day.
    pub when: When,
    pub origin: Origin,
    /// When it ends, if that is on a later day; on the first day it then runs until midnight.
    pub ends: Option<(NaiveDate, NaiveTime)>,
    /// What the user said about it ([`crate::absence`]).
    pub absence: Absence,
    /// Its calendar rests because the user is free.
    pub paused: bool,
}

/// The last minute of a day.
fn day_end() -> NaiveTime {
    NaiveTime::from_hms_opt(23, 59, 0).unwrap_or(NaiveTime::MIN)
}

impl Occurrence {
    /// An occurrence of one day, as a calendar gives it.
    pub fn new(key: OccurrenceKey, title: impl Into<String>, when: When, origin: Origin) -> Self {
        Self {
            key,
            title: title.into(),
            when,
            origin,
            ends: None,
            absence: Absence::default(),
            paused: false,
        }
    }

    pub fn day(&self) -> NaiveDate {
        self.key.day
    }

    /// The last day it touches; one that ends at midnight does not touch the next day.
    pub fn last_day(&self) -> NaiveDate {
        match (self.ends, self.when) {
            (Some((day, at)), When::Timed { .. }) if at == NaiveTime::MIN => {
                day.pred_opt().unwrap_or(day).max(self.day())
            }
            (Some((day, _)), _) => day.max(self.day()),
            (None, _) => self.day(),
        }
    }

    pub fn covers(&self, day: NaiveDate) -> bool {
        (self.day()..=self.last_day()).contains(&day)
    }

    /// The part of it that lies on `day`, if any.
    pub fn when_on(&self, day: NaiveDate) -> Option<When> {
        if !self.covers(day) {
            return None;
        }
        Some(match (self.when, self.ends) {
            (When::Timed { .. }, Some((last, at))) if day > self.day() => When::Timed {
                start: NaiveTime::MIN,
                end: if day == last { at } else { day_end() },
            },
            (when, _) => when,
        })
    }

    pub fn starts_at(&self) -> NaiveDateTime {
        self.day().and_time(match self.when {
            When::AllDay => NaiveTime::MIN,
            When::Timed { start, .. } => start,
        })
    }

    /// The end, for all-day occurrences the midnight after the last day.
    pub fn ends_at(&self) -> NaiveDateTime {
        match (self.when, self.ends) {
            (When::AllDay, _) => {
                let last = self.last_day();
                last.succ_opt().unwrap_or(last).and_time(NaiveTime::MIN)
            }
            (When::Timed { .. }, Some((day, at))) => day.and_time(at),
            (When::Timed { end, .. }, None) => self.day().and_time(end),
        }
    }

    /// Several whole days, or with times a day and night or more: a stay, not a late evening.
    pub fn is_long(&self) -> bool {
        match self.when {
            When::AllDay => self.last_day() > self.day(),
            When::Timed { .. } => (self.ends_at() - self.starts_at()).num_hours() >= 24,
        }
    }

    /// Whether it takes sunshine at its times.
    pub fn takes_time(&self) -> bool {
        !self.paused && !self.absence.free
    }

    /// Whether the occurrence is over at `now`. All-day entries are over once their day is.
    pub fn is_past(&self, now: NaiveDateTime) -> bool {
        match self.when {
            When::AllDay => self.last_day() < now.date(),
            When::Timed { .. } => self.ends_at() <= now,
        }
    }

    /// Sort key: day, then all-day before timed, then start time, then title.
    pub fn sort_key(&self) -> (NaiveDate, When, &str) {
        (self.day(), self.when, &self.title)
    }
}

/// One thing to do before an occurrence: a name and a check box, nothing more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preparation {
    /// Stable id; later derived from occurrence and preparation (`umsetzung.md` §3.3).
    pub id: String,
    pub occurrence: OccurrenceKey,
    pub title: String,
    pub done: bool,
    /// The day the user has resolved to do it (*↑ Heute*). A resolution, not a deadline.
    pub intended: Option<NaiveDate>,
    pub lead: Lead,
}

impl Preparation {
    /// A new open preparation without resolution.
    pub fn new(
        id: impl Into<String>,
        occurrence: OccurrenceKey,
        title: impl Into<String>,
        lead: Lead,
    ) -> Self {
        Self {
            id: id.into(),
            occurrence,
            title: title.into(),
            done: false,
            intended: None,
            lead,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_cycles_through_all_steps() {
        let mut lead = Lead::default();
        let mut seen = vec![lead];
        for _ in 0..Lead::ALL.len() {
            lead = lead.next();
            seen.push(lead);
        }
        assert_eq!(
            seen,
            [
                Lead::SameDay,
                Lead::DayBefore,
                Lead::ThreeDays,
                Lead::OneWeek,
                Lead::SameDay
            ]
        );
    }

    #[test]
    fn before_counts_back_across_month_and_year() {
        let new_year = NaiveDate::from_ymd_opt(2027, 1, 2).unwrap();
        assert_eq!(
            Lead::OneWeek.before(new_year),
            NaiveDate::from_ymd_opt(2026, 12, 26).unwrap()
        );
        assert_eq!(Lead::SameDay.before(new_year), new_year);
    }

    #[test]
    fn must_is_the_event_day_or_the_day_before() {
        let event = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
        let eve = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        assert_eq!(Lead::SameDay.must(event), event);
        for lead in [Lead::DayBefore, Lead::ThreeDays, Lead::OneWeek] {
            assert_eq!(lead.must(event), eve);
        }
    }

    #[test]
    fn before_saturates() {
        assert_eq!(Lead::OneWeek.before(NaiveDate::MIN), NaiveDate::MIN);
    }
}
