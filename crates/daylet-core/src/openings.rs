//! *Frei* on the phone (*Wann passt es?*): the free stretches of a day in which something of a given
//! length can begin at the wanted time of day, and what stands right beside them.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike};

use crate::edit::taken;
use crate::{Occurrence, Origin, When, Window};

const DAY: u32 = 24 * 60;

/// In the evening something begins at nine at the latest, but may last until midnight.
const LAST_EVENING_START: u32 = 21 * 60;

/// How near an appointment has to be, in minutes, to be named beside a free stretch.
const BESIDE: u32 = 120;

/// What begins today needs a few minutes, and begins on a quarter of an hour.
const QUARTER: u32 = 15;

/// An appointment beside a free stretch, and the minute it ends or begins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beside {
    pub title: String,
    pub at: u32,
}

/// A free stretch, in minutes since midnight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opening {
    pub from: u32,
    pub until: u32,
    /// The whole day is free.
    pub all_day: bool,
    pub after: Option<Beside>,
    pub before: Option<Beside>,
}

fn minute(t: NaiveTime) -> u32 {
    t.hour() * 60 + t.minute()
}

/// Where something of `length` minutes can begin in `window` on `day`. Asked for the whole day,
/// the length does not matter: the day is free or it is not.
pub fn openings(
    day: NaiveDate,
    now: NaiveDateTime,
    window: Window,
    length: u32,
    occurrences: &[Occurrence],
) -> Vec<Opening> {
    let today = day == now.date();
    if day < now.date() || today && !window.is_ahead(now.time()) && window != Window::Evening {
        return Vec::new();
    }
    let busy = taken(day, None, occurrences);
    let (open, close) = match window {
        // nobody looks for something at seven
        Window::Morning => (8 * 60, 12 * 60),
        Window::Afternoon => (12 * 60, 18 * 60),
        Window::Evening => (18 * 60, DAY),
        Window::WholeDay => (minute(window.span().start), minute(window.span().end)),
    };
    if window == Window::WholeDay {
        let free = !busy.iter().any(|(s, e, _)| *s < close && *e > open);
        return if free {
            vec![Opening {
                from: open,
                until: close,
                all_day: true,
                after: None,
                before: None,
            }]
        } else {
            Vec::new()
        };
    }
    let mut cursor = open;
    if today {
        cursor = cursor.max((minute(now.time()) + QUARTER).div_ceil(QUARTER) * QUARTER);
    }
    let mut found = Vec::new();
    for (start, end) in busy
        .iter()
        .map(|(s, e, _)| (*s, *e))
        .chain([(close, close)])
    {
        let until = start.min(close);
        let begins_in_time = window != Window::Evening || cursor <= LAST_EVENING_START;
        if until >= cursor + length.max(1) && begins_in_time {
            let after = busy
                .iter()
                .filter(|(_, e, _)| *e <= cursor && cursor - e <= BESIDE)
                .max_by_key(|(_, e, _)| *e)
                .map(|(_, e, title)| Beside {
                    title: title.clone(),
                    at: *e,
                });
            let before = busy
                .iter()
                .find(|(s, _, _)| *s >= until && s - until <= BESIDE)
                .map(|(s, _, title)| Beside {
                    title: title.clone(),
                    at: *s,
                });
            found.push(Opening {
                from: cursor,
                until,
                all_day: false,
                after,
                before,
            });
        }
        cursor = cursor.max(end);
    }
    found
}

/// The all-day entries of a calendar on `day`. They take no time, and Daylet does not guess what
/// they mean; it names them, so that nobody plans over them unknowingly.
pub fn whole_day_titles(day: NaiveDate, occurrences: &[Occurrence]) -> Vec<String> {
    let mut titles: Vec<String> = Vec::new();
    for o in occurrences {
        if o.origin != Origin::Contacts
            && !o.paused
            && o.when_on(day) == Some(When::AllDay)
            && !titles.contains(&o.title)
        {
            titles.push(o.title.clone());
        }
    }
    titles
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OccurrenceKey;

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 1, 5).unwrap()
    }

    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn occ(title: &str, when: When) -> Occurrence {
        Occurrence {
            key: OccurrenceKey::new(title, day()),
            title: title.into(),
            when,
            origin: Origin::Calendar("/cal/".into()),
            ends: None,
            absence: Default::default(),
            paused: false,
        }
    }

    fn at(title: &str, from: (u32, u32), to: (u32, u32)) -> Occurrence {
        occ(
            title,
            When::Timed {
                start: t(from.0, from.1),
                end: t(to.0, to.1),
            },
        )
    }

    /// The stretches as hours, asked some days before.
    fn ask(window: Window, length: u32, list: &[Occurrence]) -> Vec<(f32, f32)> {
        let before = day().pred_opt().unwrap().and_time(t(10, 0));
        spans(&openings(day(), before, window, length, list))
    }

    fn spans(found: &[Opening]) -> Vec<(f32, f32)> {
        found
            .iter()
            .map(|o| (o.from as f32 / 60.0, o.until as f32 / 60.0))
            .collect()
    }

    #[test]
    fn the_length_decides_what_fits() {
        let choir = [at("Arbeit", (9, 0), (17, 0)), at("Chor", (19, 30), (21, 0))];
        assert_eq!(
            ask(Window::Evening, 30, &choir),
            [(18.0, 19.5), (21.0, 24.0)]
        );
        assert_eq!(ask(Window::Evening, 180, &choir), [(21.0, 24.0)]);
        assert!(ask(Window::Evening, 240, &choir).is_empty());
        assert_eq!(ask(Window::Morning, 60, &choir), [(8.0, 9.0)]);
        assert!(ask(Window::Afternoon, 60, &choir[..1]) == [(17.0, 18.0)]);
        assert!(ask(Window::WholeDay, 60, &choir).is_empty());
        assert_eq!(ask(Window::WholeDay, 60, &[]), [(7.0, 22.0)]);
    }

    #[test]
    fn an_evening_does_not_begin_after_nine() {
        let late = [at("Kino", (18, 0), (21, 30))];
        assert!(ask(Window::Evening, 30, &late).is_empty());
    }

    #[test]
    fn overlapping_and_nightly_appointments() {
        let list = [
            at("Lang", (12, 0), (16, 0)),
            at("Kurz", (13, 0), (14, 0)),
            at("Party", (22, 0), (2, 0)),
        ];
        assert_eq!(ask(Window::Afternoon, 60, &list), [(16.0, 18.0)]);
        assert_eq!(ask(Window::Evening, 60, &list), [(18.0, 22.0)]);
    }

    #[test]
    fn what_stands_beside_is_named() {
        let list = [at("Arbeit", (9, 0), (17, 0)), at("Chor", (19, 30), (21, 0))];
        let before = day().pred_opt().unwrap().and_time(t(10, 0));
        let found = openings(day(), before, Window::Evening, 60, &list);
        let near = |title: &str, h: u32, m: u32| {
            Some(Beside {
                title: title.into(),
                at: h * 60 + m,
            })
        };
        assert_eq!(found[0].after, near("Arbeit", 17, 0));
        assert_eq!(found[0].before, near("Chor", 19, 30));
        assert_eq!(found[1].after, near("Chor", 21, 0));
        assert_eq!(found[1].before, None);
    }

    #[test]
    fn today_begins_now() {
        let ask = |h, m, window| spans(&openings(day(), day().and_time(t(h, m)), window, 60, &[]));
        assert_eq!(ask(14, 5, Window::Afternoon), [(14.5, 18.0)]);
        assert!(ask(17, 30, Window::Afternoon).is_empty());
        assert!(ask(14, 5, Window::Morning).is_empty());
        assert_eq!(ask(20, 0, Window::Evening), [(20.25, 24.0)]);
        assert!(ask(23, 50, Window::Evening).is_empty());
        assert!(ask(9, 0, Window::WholeDay).is_empty());
        // over
        let later = day().succ_opt().unwrap().and_time(t(8, 0));
        assert!(openings(day(), later, Window::Evening, 60, &[]).is_empty());
    }

    #[test]
    fn what_takes_no_time_does_not_stand_in_the_way() {
        let mut work = at("Arbeit", (9, 0), (17, 0));
        work.paused = true;
        let mut birthday = occ("Anna", When::AllDay);
        birthday.origin = Origin::Contacts;
        let list = [work, birthday, occ("Sommerurlaub", When::AllDay)];
        assert_eq!(ask(Window::Morning, 60, &list), [(8.0, 12.0)]);
        assert_eq!(ask(Window::WholeDay, 60, &list), [(7.0, 22.0)]);
        assert_eq!(whole_day_titles(day(), &list), ["Sommerurlaub"]);
    }
}
