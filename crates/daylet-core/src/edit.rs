//! Editing an event's time (`termine-bearbeiten.md`): what follows from one change, so that a draft
//! always makes sense. An event keeps its length when it moves; only a new end changes it.

use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Timelike};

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

#[cfg(test)]
mod tests {
    use super::*;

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
