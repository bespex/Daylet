//! Editing an event's time (`termine-bearbeiten.md`): what follows from one change, so that a draft
//! always makes sense. An event keeps its length when it moves; only a new end changes it. Also the
//! room around it (`benutzerfuehrung.md`): what is taken that day, and the next free hour for a new one.

use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Timelike};

use crate::{DayFrame, Occurrence, OccurrenceKey, When};

/// The time of an event while it is edited. The times stay known for an all-day event, so switching
/// back brings them again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Draft {
    pub first: NaiveDate,
    /// The last day (included); for an event over midnight the day it ends.
    pub last: NaiveDate,
    pub from: NaiveTime,
    pub until: NaiveTime,
    pub all_day: bool,
}

/// One change by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Day(NaiveDate),
    /// The day before or after (*‹ ›*).
    ShiftDay(i64),
    From(NaiveTime),
    Until(NaiveTime),
    LastDay(NaiveDate),
    AllDay(bool),
    /// So many minutes from the start.
    Length(i64),
}

impl Draft {
    fn start(&self) -> NaiveDateTime {
        self.first.and_time(self.from)
    }

    fn end(&self) -> NaiveDateTime {
        self.last.and_time(self.until)
    }

    /// Length in minutes; meaningless for all-day events.
    pub fn minutes(&self) -> i64 {
        (self.end() - self.start()).num_minutes()
    }

    /// The draft after `change`. What cannot be represented leaves it as it is.
    pub fn change(self, change: Change) -> Draft {
        self.changed(change).unwrap_or(self)
    }

    fn changed(self, change: Change) -> Option<Draft> {
        let mut d = self;
        match change {
            Change::Day(day) => {
                d.last = day.checked_add_signed(self.last - self.first)?;
                d.first = day;
            }
            Change::ShiftDay(n) => {
                let day = self.first.checked_add_signed(TimeDelta::try_days(n)?)?;
                return self.changed(Change::Day(day));
            }
            Change::From(t) => {
                let end = self.end().checked_add_signed(t - self.from)?;
                d.from = t;
                d.last = end.date();
                d.until = end.time();
            }
            Change::Until(t) => {
                d.until = t;
                // one evening: an end before the start is the next day, and back again
                if (self.last - self.first).num_days() <= 1 {
                    d.last = if t < self.from {
                        self.first.checked_add_days(Days::new(1))?
                    } else {
                        self.first
                    };
                }
            }
            Change::LastDay(day) => {
                d.last = day.max(self.first);
                if d.last == d.first && d.until < d.from {
                    d.until = if d.from.hour() < 23 {
                        d.from + TimeDelta::hours(1)
                    } else {
                        NaiveTime::from_hms_opt(23, 59, 0)?
                    };
                }
            }
            Change::Length(minutes) => {
                let end = self
                    .start()
                    .checked_add_signed(TimeDelta::try_minutes(minutes.max(0))?)?;
                d.all_day = false;
                d.last = end.date();
                d.until = end.time();
            }
            Change::AllDay(on) => {
                d.all_day = on;
                if !on {
                    return d.changed(Change::LastDay(d.last));
                }
            }
        }
        Some(d)
    }
}

/// Minutes of a whole day.
const DAY: u32 = 24 * 60;

fn minute(t: NaiveTime) -> u32 {
    t.hour() * 60 + t.minute()
}

/// Something that takes time on the day, in minutes since midnight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken {
    pub start: u32,
    pub end: u32,
    pub title: String,
    /// It lies at the same time as the event being placed.
    pub clashes: bool,
}

/// The day an event is being placed on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    /// The stretch to show: the day's frame, wider by whole hours where the event reaches beyond it.
    pub start: u32,
    pub end: u32,
    pub taken: Vec<Taken>,
}

pub(crate) fn taken(
    day: NaiveDate,
    except: Option<&OccurrenceKey>,
    occurrences: &[Occurrence],
) -> Vec<(u32, u32, String)> {
    let mut list: Vec<_> = occurrences
        .iter()
        .filter(|o| o.takes_time() && Some(&o.key) != except)
        .filter_map(|o| match o.when_on(day)? {
            When::AllDay => None,
            When::Timed { start, end } => {
                let (s, e) = (minute(start), minute(end));
                // an end before the start runs past midnight
                Some((s, if e < s { DAY } else { e }, o.title.clone()))
            }
        })
        .collect();
    list.sort();
    list
}

/// The room on the first day of `draft`; `except` is the event itself, where it is now.
pub fn room(
    draft: &Draft,
    except: Option<&OccurrenceKey>,
    frame: DayFrame,
    occurrences: &[Occurrence],
) -> Room {
    let from = minute(draft.from);
    let until = if draft.last > draft.first {
        DAY
    } else {
        minute(draft.until)
    };
    let (mut start, mut end) = (minute(frame.start), minute(frame.end));
    if !draft.all_day {
        start = start.min(from / 60 * 60);
        end = end.max(until.div_ceil(60) * 60);
    }
    Room {
        start,
        end,
        taken: taken(draft.first, except, occurrences)
            .into_iter()
            .map(|(s, e, title)| Taken {
                clashes: !draft.all_day && s < until && e > from,
                start: s,
                end: e,
                title,
            })
            .collect(),
    }
}

/// A new event on `day`: the next free hour, today from the next full hour on, else from nine. On a
/// day without one it lies where the search began.
pub fn new_draft(
    day: NaiveDate,
    now: NaiveDateTime,
    frame: DayFrame,
    occurrences: &[Occurrence],
) -> Draft {
    let begin = if day == now.date() {
        (now.hour() + 1).min(23) * 60
    } else {
        minute(frame.start).max(9 * 60)
    };
    let busy = taken(day, None, occurrences);
    let free = |s: u32| !busy.iter().any(|(a, b, _)| *a < s + 60 && *b > s);
    let start = (begin..)
        .step_by(30)
        .take_while(|s| s + 60 <= minute(frame.end))
        .find(|s| free(*s))
        .unwrap_or(begin);
    let from = NaiveTime::from_hms_opt(start / 60, start % 60, 0).unwrap_or(frame.start);
    Draft {
        first: day,
        last: day,
        from,
        until: from,
        all_day: false,
    }
    .change(Change::Length(60))
}

/// How a series repeats, as far as it can be said in two words (*jeden Freitag*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    Daily,
    /// Once a week, on the weekday of the occurrence.
    Weekly,
    Monthly,
    Yearly,
    /// Every other week, several weekdays, …
    Other,
}

/// Reads the repetition from an iCalendar `RRULE`.
pub fn repeat(rule: &str) -> Repeat {
    let rule = rule.trim().to_uppercase();
    let part = |name: &str| {
        rule.trim_start_matches("RRULE:")
            .split(';')
            .find_map(|p| p.strip_prefix(name)?.strip_prefix('='))
    };
    if part("INTERVAL").is_some_and(|i| i != "1") {
        return Repeat::Other;
    }
    let days = part("BYDAY").map_or(0, |d| d.split(',').count());
    match part("FREQ") {
        Some("DAILY") if days == 0 => Repeat::Daily,
        Some("WEEKLY") if days <= 1 => Repeat::Weekly,
        Some("MONTHLY") if days <= 1 => Repeat::Monthly,
        Some("YEARLY") => Repeat::Yearly,
        _ => Repeat::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn occ(uid: &str, d: u32, from: (u32, u32), until: (u32, u32)) -> Occurrence {
        Occurrence {
            key: OccurrenceKey::new(uid, day(d)),
            title: uid.into(),
            when: When::Timed {
                start: t(from.0, from.1),
                end: t(until.0, until.1),
            },
            origin: Default::default(),
            ends: None,
            absence: Default::default(),
            paused: false,
        }
    }

    #[test]
    fn the_room_knows_what_clashes_and_grows_with_the_event() {
        let all = [
            occ("Markt", 19, (9, 0), (11, 0)),
            occ("Zahnarzt", 19, (14, 30), (15, 30)),
            occ("Brunch", 20, (10, 0), (12, 0)),
        ];
        let clash = |d: &Draft, except: Option<&OccurrenceKey>| -> Vec<String> {
            let r = room(d, except, DayFrame::default(), &all);
            let hit = r.taken.into_iter().filter(|t| t.clashes);
            hit.map(|t| t.title).collect()
        };
        assert_eq!(clash(&draft(19, (10, 30), 19, (11, 30)), None), ["Markt"]);
        // touching is no clash, and an event does not clash with itself
        assert!(clash(&draft(19, (11, 0), 19, (12, 0)), None).is_empty());
        let here = draft(19, (15, 0), 19, (16, 0));
        assert!(clash(&here, Some(&all[1].key)).is_empty());
        let frame = |d: Draft| {
            let r = room(&d, None, DayFrame::default(), &[]);
            (r.start / 60, r.end / 60)
        };
        assert_eq!(frame(draft(19, (10, 0), 19, (11, 0))), (7, 22));
        assert_eq!(frame(draft(19, (5, 45), 19, (6, 30))), (5, 22));
        assert_eq!(frame(draft(19, (22, 30), 20, (0, 30))), (7, 24));
    }

    #[test]
    fn a_new_event_lies_in_the_next_free_hour() {
        let all = [
            occ("Markt", 19, (9, 0), (11, 0)),
            occ("Telefonat", 18, (12, 15), (12, 45)),
        ];
        let now = day(18).and_time(t(11, 20));
        let at = |d, now| {
            let n = new_draft(day(d), now, DayFrame::default(), &all);
            (n.from, n.minutes())
        };
        assert_eq!(at(18, now), (t(13, 0), 60));
        assert_eq!(at(19, now), (t(11, 0), 60));
        assert_eq!(at(21, now), (t(9, 0), 60));
        // late in the evening there is none left: it ends the next day
        assert_eq!(at(18, day(18).and_time(t(23, 40))), (t(23, 0), 60));
    }

    #[test]
    fn a_length_sets_the_end() {
        let d = draft(18, (22, 30), 18, (23, 0));
        assert_eq!(
            d.change(Change::Length(120)),
            draft(18, (22, 30), 19, (0, 30))
        );
        let all = d.change(Change::AllDay(true));
        assert!(!all.change(Change::Length(30)).all_day);
    }

    #[test]
    fn simple_repetitions_have_a_name() {
        assert_eq!(repeat("FREQ=WEEKLY;BYDAY=FR;WKST=MO"), Repeat::Weekly);
        assert_eq!(repeat("RRULE:FREQ=DAILY;UNTIL=20270101"), Repeat::Daily);
        assert_eq!(repeat("FREQ=WEEKLY;INTERVAL=2;BYDAY=FR"), Repeat::Other);
        assert_eq!(repeat("FREQ=WEEKLY;BYDAY=MO,WE"), Repeat::Other);
        assert_eq!(repeat("FREQ=YEARLY"), Repeat::Yearly);
        assert_eq!(repeat(""), Repeat::Other);
    }

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn draft(first: u32, from: (u32, u32), last: u32, until: (u32, u32)) -> Draft {
        Draft {
            first: day(first),
            last: day(last),
            from: t(from.0, from.1),
            until: t(until.0, until.1),
            all_day: false,
        }
    }

    #[test]
    fn a_new_day_or_start_keeps_the_length() {
        let d = draft(18, (14, 30), 18, (15, 30));
        assert_eq!(
            d.change(Change::Day(day(21))),
            draft(21, (14, 30), 21, (15, 30))
        );
        assert_eq!(
            d.change(Change::ShiftDay(-1)),
            draft(17, (14, 30), 17, (15, 30))
        );
        assert_eq!(
            d.change(Change::From(t(9, 0))),
            draft(18, (9, 0), 18, (10, 0))
        );
        // into the night and back
        let late = d.change(Change::From(t(23, 30)));
        assert_eq!(late, draft(18, (23, 30), 19, (0, 30)));
        assert_eq!(late.change(Change::From(t(14, 30))), d);
        // several days move together
        let trip = draft(18, (8, 0), 20, (18, 0));
        assert_eq!(
            trip.change(Change::ShiftDay(2)),
            draft(20, (8, 0), 22, (18, 0))
        );
    }

    #[test]
    fn an_end_before_the_start_is_the_next_day() {
        let d = draft(18, (22, 0), 18, (23, 0));
        let night = d.change(Change::Until(t(1, 0)));
        assert_eq!(night, draft(18, (22, 0), 19, (1, 0)));
        assert_eq!(night.minutes(), 180);
        assert_eq!(night.change(Change::Until(t(23, 0))), d);
        // a longer event keeps its last day
        let trip = draft(18, (8, 0), 20, (18, 0));
        assert_eq!(trip.change(Change::Until(t(7, 0))).last, day(20));
    }

    #[test]
    fn the_last_day_is_never_before_the_first() {
        let d = draft(18, (22, 0), 19, (7, 0));
        let same = d.change(Change::LastDay(day(17)));
        assert_eq!(same, draft(18, (22, 0), 18, (23, 0)));
        let late = draft(18, (23, 30), 19, (7, 0)).change(Change::LastDay(day(18)));
        assert_eq!(late.until, t(23, 59));
    }

    #[test]
    fn all_day_and_back_brings_the_times_again() {
        let d = draft(18, (14, 30), 18, (15, 30));
        let all = d.change(Change::AllDay(true));
        assert!(all.all_day);
        assert_eq!(all.change(Change::AllDay(false)), d);
    }
}
