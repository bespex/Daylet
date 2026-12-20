//! One day of the week list (the week as a calendar sheet): its appointments in order, the free
//! stretches between them and, today, the line for now.
//!
//! Free stretches are those of the sunshine: within the day's frame, at least [`MIN_FREE`] long,
//! and only from now on, so a day that is over and the past part of today show none. They are where
//! a new appointment could go later.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};

use crate::{DayFrame, Occurrence, OccurrenceKey, Origin, Preparation, When};

/// The shortest free stretch worth a line, in minutes.
pub const MIN_FREE: i64 = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetEntry {
    Event {
        key: OccurrenceKey,
        title: String,
        /// The part of it on this day.
        when: When,
        /// As it begins on its first day.
        own: When,
        origin: Origin,
        /// Preparations not yet done.
        open: usize,
        /// Over at the moment of looking.
        past: bool,
        /// Its calendar rests because the user is free.
        paused: bool,
    },
    Free {
        from: NaiveTime,
        until: NaiveTime,
    },
    /// Today only: where the present stands among the entries.
    Now(NaiveTime),
}

/// The entries of `day` seen at `now`: all-day events first, then the timed ones by start, free
/// stretches between them, and today the line for now before the first entry still to come.
pub fn day_sheet(
    day: NaiveDate,
    now: NaiveDateTime,
    frame: DayFrame,
    occurrences: &[Occurrence],
    preparations: &[Preparation],
) -> Vec<SheetEntry> {
    let today = now.date();
    let mut of_day: Vec<(When, &Occurrence)> = occurrences
        .iter()
        .filter_map(|o| Some((o.when_on(day)?, o)))
        .collect();
    of_day.sort_by(|a, b| (a.0, &a.1.title).cmp(&(b.0, &b.1.title)));
    let event = |when: When, o: &Occurrence| SheetEntry::Event {
        key: o.key.clone(),
        title: o.title.clone(),
        when,
        own: o.when,
        origin: o.origin.clone(),
        open: preparations
            .iter()
            .filter(|p| p.occurrence == o.key && !p.done)
            .count(),
        past: o.is_past(now),
        paused: o.paused,
    };

    let mut entries: Vec<SheetEntry> = of_day
        .iter()
        .filter(|(when, _)| *when == When::AllDay)
        .map(|(when, o)| event(*when, o))
        .collect();

    // Free time counts from the frame's start, today from now; a past day has none.
    let mut cursor = if day < today {
        frame.end
    } else if day == today {
        frame.start.max(now.time())
    } else {
        frame.start
    };
    let mut now_shown = day != today;
    let free = |entries: &mut Vec<SheetEntry>, cursor: NaiveTime, until: NaiveTime| {
        let until = until.min(frame.end);
        if (until - cursor).num_minutes() >= MIN_FREE {
            entries.push(SheetEntry::Free {
                from: cursor,
                until,
            });
        }
    };

    for (when, o) in of_day {
        let When::Timed { start, end } = when else {
            continue;
        };
        if !now_shown && start > now.time() {
            entries.push(SheetEntry::Now(now.time()));
            now_shown = true;
        }
        if o.takes_time() {
            free(&mut entries, cursor, start);
            cursor = cursor.max(end);
        }
        entries.push(event(when, o));
    }
    if !now_shown {
        entries.push(SheetEntry::Now(now.time()));
    }
    free(&mut entries, cursor, frame.end);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Lead;

    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn timed(uid: &str, day: u32, from: NaiveTime, to: NaiveTime) -> Occurrence {
        Occurrence {
            key: OccurrenceKey::new(uid, d(day)),
            title: uid.into(),
            when: When::Timed {
                start: from,
                end: to,
            },
            origin: Origin::Calendar("/cal/".into()),
            ends: None,
            absence: Default::default(),
            paused: false,
        }
    }

    fn kinds(entries: &[SheetEntry]) -> Vec<String> {
        entries
            .iter()
            .map(|e| match e {
                SheetEntry::Event { title, past, .. } => {
                    format!("{title}{}", if *past { " (vorbei)" } else { "" })
                }
                SheetEntry::Free { from, until } => {
                    format!("frei {}–{}", from.format("%H:%M"), until.format("%H:%M"))
                }
                SheetEntry::Now(at) => format!("jetzt {}", at.format("%H:%M")),
            })
            .collect()
    }

    fn week() -> Vec<Occurrence> {
        vec![
            timed("sync", 18, t(10, 0), t(11, 0)),
            timed("zahnarzt", 18, t(14, 30), t(15, 30)),
            Occurrence {
                key: OccurrenceKey::new("muell", d(19)),
                title: "muell".into(),
                when: When::AllDay,
                origin: Origin::Calendar("/cal/".into()),
                ends: None,
                absence: Default::default(),
                paused: false,
            },
            timed("markt", 19, t(11, 0), t(12, 30)),
            timed("kurz", 19, t(13, 0), t(13, 30)),
        ]
    }

    #[test]
    fn today_shows_now_and_free_time_only_from_now_on() {
        let now = d(18).and_time(t(12, 40));
        let entries = day_sheet(d(18), now, DayFrame::default(), &week(), &[]);
        assert_eq!(
            kinds(&entries),
            [
                "sync (vorbei)",
                "jetzt 12:40",
                "frei 12:40–14:30",
                "zahnarzt",
                "frei 15:30–22:00"
            ]
        );
    }

    #[test]
    fn another_day_has_its_free_stretches_of_an_hour_or_more() {
        let now = d(18).and_time(t(12, 40));
        let entries = day_sheet(d(19), now, DayFrame::default(), &week(), &[]);
        // 12:30–13:00 is too short to mention
        assert_eq!(
            kinds(&entries),
            [
                "muell",
                "frei 07:00–11:00",
                "markt",
                "kurz",
                "frei 13:30–22:00"
            ]
        );
    }

    #[test]
    fn a_past_day_has_no_free_time_and_an_empty_day_is_free_all_day() {
        let now = d(18).and_time(t(12, 40));
        let past = day_sheet(
            d(17),
            now,
            DayFrame::default(),
            &[timed("x", 17, t(9, 0), t(10, 0))],
            &[],
        );
        assert_eq!(kinds(&past), ["x (vorbei)"]);
        let empty = day_sheet(d(21), now, DayFrame::default(), &[], &[]);
        assert_eq!(kinds(&empty), ["frei 07:00–22:00"]);
    }

    #[test]
    fn now_after_the_last_appointment_and_overlaps() {
        let occ = vec![
            timed("a", 18, t(9, 0), t(12, 0)),
            timed("b", 18, t(11, 0), t(13, 0)),
        ];
        let now = d(18).and_time(t(20, 0));
        let entries = day_sheet(d(18), now, DayFrame::default(), &occ, &[]);
        assert_eq!(
            kinds(&entries),
            [
                "a (vorbei)",
                "b (vorbei)",
                "jetzt 20:00",
                "frei 20:00–22:00"
            ]
        );
    }

    #[test]
    fn open_preparations_are_counted_per_event() {
        let key = OccurrenceKey::new("zahnarzt", d(18));
        let mut done = Preparation::new("p2", key.clone(), "b", Lead::SameDay);
        done.done = true;
        let preps = vec![Preparation::new("p1", key, "a", Lead::SameDay), done];
        let now = d(18).and_time(t(8, 0));
        let entries = day_sheet(d(18), now, DayFrame::default(), &week(), &preps);
        let open: Vec<usize> = entries
            .iter()
            .filter_map(|e| match e {
                SheetEntry::Event { open, .. } => Some(*open),
                _ => None,
            })
            .collect();
        assert_eq!(open, [0, 1]);
    }
}
