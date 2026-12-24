//! The outlook (*Wann passt es?*) and the parts of the day: which windows of a day are still free,
//! which appointments are routine and to which part of the day an appointment belongs.

use std::collections::{BTreeSet, HashMap, HashSet};

use chrono::{NaiveTime, Timelike};

use crate::{Occurrence, Origin, Span, When};

/// From how many occurrences in the outlook's range on a title counts as routine.
pub const ROUTINE_FROM: usize = 3;

/// A time of day the outlook can be asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    Morning,
    Afternoon,
    Evening,
    WholeDay,
}

const fn hour(h: u32) -> NaiveTime {
    match NaiveTime::from_hms_opt(h, 0, 0) {
        Some(t) => t,
        None => panic!("no such hour"),
    }
}

impl Window {
    pub const ALL: [Window; 4] = [
        Window::Morning,
        Window::Afternoon,
        Window::Evening,
        Window::WholeDay,
    ];

    /// Whether it can still be taken today: a part of the day until it ends, the whole day only
    /// before it begins.
    pub fn is_ahead(self, now: NaiveTime) -> bool {
        let span = self.span();
        now < if self == Window::WholeDay {
            span.start
        } else {
            span.end
        }
    }

    pub fn span(self) -> Span {
        let (start, end) = match self {
            Window::Morning => (7, 12),
            Window::Afternoon => (12, 18),
            Window::Evening => (18, 22),
            Window::WholeDay => (7, 22),
        };
        Span {
            start: hour(start),
            end: hour(end),
        }
    }

    /// Where a new appointment in this window is laid first.
    pub fn suggest(self) -> NaiveTime {
        let minutes = match self {
            Window::Morning => 9 * 60,
            Window::Afternoon => 14 * 60,
            Window::Evening => 18 * 60 + 30,
            Window::WholeDay => 10 * 60,
        };
        hour(0) + chrono::TimeDelta::minutes(minutes)
    }

    /// Nothing that takes time (`busy`, from the day's sunshine) reaches into the window.
    pub fn is_free(self, busy: &[Span]) -> bool {
        let w = self.span();
        !busy.iter().any(|b| b.end > w.start && b.start < w.end)
    }
}

/// The part of the day an appointment stands in, six hours each: from 6, from 12 and from 18 o'clock.
/// The night from 0 to 6 has no part of its own; what stands there is listed first in the morning, so
/// that no appointment is lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Morning,
    Afternoon,
    Evening,
}

impl Phase {
    /// The phase of the part of an appointment on a day. All day counts as morning, and so does
    /// the night before six.
    pub fn of(when: When) -> Phase {
        match when {
            When::AllDay => Phase::Morning,
            When::Timed { start, .. } if start < hour(12) => Phase::Morning,
            When::Timed { start, .. } if start < hour(18) => Phase::Afternoon,
            When::Timed { .. } => Phase::Evening,
        }
    }
}

/// The shortest free stretch a part of the day names, in minutes.
const PHASE_FREE: u32 = 60;

/// A free stretch within a part of the day, in minutes since midnight (past 24:00 in the evening).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gap {
    /// The index of the appointment it stands before; `None` after the last one.
    pub before: Option<usize>,
    pub from: u32,
    pub until: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseFree {
    /// Nothing stands in this part and nothing reaches into it.
    pub calm: bool,
    pub gaps: Vec<Gap>,
}

impl Phase {
    pub const ALL: [Phase; 3] = [Phase::Morning, Phase::Afternoon, Phase::Evening];

    /// Where free time is named in this part, in minutes: the morning from 8, the evening until 23.
    fn open_hours(self) -> (u32, u32) {
        match self {
            Phase::Morning => (8 * 60, 12 * 60),
            Phase::Afternoon => (12 * 60, 18 * 60),
            Phase::Evening => (18 * 60, 23 * 60),
        }
    }

    /// The free stretches of this part of a day. `agenda` holds the day's appointments in their
    /// order: the part of each on this day and whether it takes time.
    pub fn free(self, agenda: &[(When, bool)]) -> PhaseFree {
        let minute = |t: NaiveTime| t.hour() * 60 + t.minute();
        let (open, close) = self.open_hours();
        let mut cursor = open;
        let mut here = false;
        let mut timed = false;
        let mut reached = false;
        let mut gaps = Vec::new();
        for (i, (when, takes_time)) in agenda.iter().enumerate() {
            let inside = Phase::of(*when) == self;
            here |= inside;
            let When::Timed { start, end } = *when else {
                continue;
            };
            let from = minute(start);
            // an end before the start runs past midnight
            let until = if end > start {
                minute(end)
            } else if end < start {
                24 * 60 + minute(end)
            } else {
                from + 45
            };
            if inside {
                timed = true;
                if from >= cursor + PHASE_FREE {
                    gaps.push(Gap {
                        before: Some(i),
                        from: cursor,
                        until: from,
                    });
                }
            }
            // what began earlier and lasts into this part takes its time here too
            if *takes_time && (inside || from < open) {
                reached |= !inside && until > open;
                cursor = cursor.max(until);
            }
        }
        if (timed || reached) && close >= cursor + PHASE_FREE {
            gaps.push(Gap {
                before: None,
                from: cursor,
                until: close,
            });
        }
        PhaseFree {
            calm: !here && !reached,
            gaps,
        }
    }
}

/// The titles of timed appointments that occur at least [`ROUTINE_FROM`] times among `occurrences`
/// (the outlook's range). The outlook does not name them as something special.
pub fn routine_titles<'a>(
    occurrences: impl IntoIterator<Item = &'a Occurrence>,
) -> BTreeSet<String> {
    let mut seen = HashSet::new();
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for o in occurrences {
        if o.origin != Origin::Contacts && o.when != When::AllDay && seen.insert(&o.key) {
            *counts.entry(o.title.as_str()).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .filter(|(_, n)| *n >= ROUTINE_FROM)
        .map(|(title, _)| title.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::OccurrenceKey;

    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn timed(from: NaiveTime, to: NaiveTime) -> When {
        When::Timed {
            start: from,
            end: to,
        }
    }

    fn span(from: u32, to: u32) -> Span {
        Span {
            start: hour(from),
            end: hour(to),
        }
    }

    #[test]
    fn a_window_is_free_up_to_its_borders() {
        let busy = [span(10, 12), span(18, 19)];
        assert!(!Window::Morning.is_free(&busy));
        assert!(Window::Afternoon.is_free(&busy));
        assert!(!Window::Evening.is_free(&busy));
        assert!(!Window::WholeDay.is_free(&busy));
        assert!(Window::WholeDay.is_free(&[]));
        assert_eq!(Window::Evening.suggest(), t(18, 30));
    }

    #[test]
    fn phases_begin_at_6_12_and_18() {
        assert_eq!(Phase::of(When::AllDay), Phase::Morning);
        assert_eq!(Phase::of(timed(t(6, 0), t(7, 0))), Phase::Morning);
        assert_eq!(Phase::of(timed(t(11, 59), t(13, 0))), Phase::Morning);
        assert_eq!(Phase::of(timed(t(12, 0), t(13, 0))), Phase::Afternoon);
        assert_eq!(Phase::of(timed(t(18, 0), t(19, 0))), Phase::Evening);
        assert_eq!(Phase::of(timed(t(23, 0), t(2, 0))), Phase::Evening);
        // the night has no part of its own: it comes before the morning
        assert_eq!(Phase::of(timed(t(0, 0), t(2, 0))), Phase::Morning);
        assert_eq!(Phase::of(timed(t(5, 30), t(6, 0))), Phase::Morning);
        assert_eq!(Phase::of(timed(t(0, 0), t(10, 0))), Phase::Morning);
    }

    #[test]
    fn free_stretches_of_a_part_of_the_day() {
        let gap = |before, from: u32, until: u32| Gap {
            before,
            from: from * 60,
            until: until * 60,
        };
        let day = [
            (timed(t(9, 0), t(14, 0)), true),
            (timed(t(16, 0), t(17, 0)), true),
        ];
        assert_eq!(Phase::Morning.free(&day).gaps, [gap(Some(0), 8, 9)]);
        // the morning's appointment lasts until two
        assert_eq!(
            Phase::Afternoon.free(&day).gaps,
            [gap(Some(1), 14, 16), gap(None, 17, 18)]
        );
        let evening = Phase::Evening.free(&day);
        assert!(evening.calm && evening.gaps.is_empty());
        // a flight in the night is not lost, and leaves the morning and the evening free
        let night = [(timed(t(4, 0), t(5, 30)), true)];
        let morning = Phase::Morning.free(&night);
        assert!(!morning.calm);
        assert_eq!(morning.gaps, [gap(None, 8, 12)]);
        assert!(Phase::Evening.free(&night).calm);
        let long = [(timed(t(10, 0), t(15, 0)), true)];
        let afternoon = Phase::Afternoon.free(&long);
        assert!(!afternoon.calm);
        assert_eq!(afternoon.gaps, [gap(None, 15, 18)]);
        assert!(!Phase::Morning.free(&[(When::AllDay, false)]).calm);
    }

    #[test]
    fn routine_needs_three_occurrences() {
        let occ = |uid: &str, title: &str, day: u32| Occurrence {
            key: OccurrenceKey::new(uid, NaiveDate::from_ymd_opt(2026, 12, day).unwrap()),
            title: title.into(),
            when: timed(t(10, 0), t(11, 0)),
            origin: Origin::Calendar("/cal/".into()),
            ends: None,
            absence: Default::default(),
            paused: false,
        };
        let list = [
            occ("s", "Sport", 1),
            occ("s", "Sport", 8),
            occ("s", "Sport", 15),
            occ("z", "Zahnarzt", 2),
            occ("z", "Zahnarzt", 2),
            occ("z", "Zahnarzt", 9),
        ];
        assert_eq!(
            routine_titles(&list).into_iter().collect::<Vec<_>>(),
            ["Sport"]
        );
    }
}
