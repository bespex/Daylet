//! Sunshine: the free time of a day within its frame (`app-beschreibung.md` §2, *Sonnenband*).
//!
//! Sunshine is described as a feeling, not counted in hours: the core finds the free and busy
//! parts of the day and picks the kind of sentence ([`Phrase`]); the apps word it. Open shadow
//! takes no time, it only lays a veil over the bar ([`crate::DayView::open_count`]).

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike};

use crate::{Occurrence, When};

/// The part of the day in which sunshine counts (setting *Anzeige*, default 07:00 to 22:00).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayFrame {
    pub start: NaiveTime,
    pub end: NaiveTime,
}

impl Default for DayFrame {
    fn default() -> Self {
        Self {
            start: NaiveTime::from_hms_opt(7, 0, 0).unwrap(),
            end: NaiveTime::from_hms_opt(22, 0, 0).unwrap(),
        }
    }
}

impl DayFrame {
    pub fn minutes(&self) -> i64 {
        (self.end - self.start).num_minutes().max(0)
    }
}

/// A stretch of time within the frame, `start < end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: NaiveTime,
    pub end: NaiveTime,
}

impl Span {
    pub fn minutes(&self) -> i64 {
        (self.end - self.start).num_minutes()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartOfDay {
    /// Before 12:00.
    Morning,
    /// 12:00 to 17:00.
    Afternoon,
    /// From 17:00.
    Evening,
}

impl PartOfDay {
    pub fn of(time: NaiveTime) -> Self {
        let h = time.hour();
        if h < 12 {
            PartOfDay::Morning
        } else if h < 17 {
            PartOfDay::Afternoon
        } else {
            PartOfDay::Evening
        }
    }
}

/// The kind of sentence under the bar. The apps turn it into words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phrase {
    /// No appointment in the frame all day: „Ganzer Tag frei“.
    WholeDay,
    /// At least [`MOSTLY_FREE_PERCENT`] free: „Fast ganzer Tag frei“.
    MostlyFree,
    /// The largest free stretch runs to the end of the frame: „Freier Nachmittag ab 16 Uhr“,
    /// „Ab 11 Uhr alles frei“.
    FreeFrom { from: NaiveTime, part: PartOfDay },
    /// The largest free stretch starts with the frame: „Vormittag frei bis 15 Uhr“.
    FreeUntil { until: NaiveTime, part: PartOfDay },
    /// The largest free stretch lies in between: „Frei von 11 bis 14 Uhr“.
    FreeBetween {
        from: NaiveTime,
        until: NaiveTime,
        part: PartOfDay,
    },
    /// No free stretch of at least [`MIN_FREE_MINUTES`]: „Kaum Luft heute“.
    Busy,
    /// Today, and less than [`MIN_FREE_MINUTES`] of the frame are left: nothing more to say.
    DayOver,
}

/// Share of free time from which a day counts as almost free.
pub const MOSTLY_FREE_PERCENT: i64 = 90;
/// Shortest stretch that counts as sunshine in the sentence.
pub const MIN_FREE_MINUTES: i64 = 60;

/// Sunshine of one day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SunDay {
    pub day: NaiveDate,
    pub frame: DayFrame,
    /// Appointments within the frame, merged where they overlap or touch.
    pub busy: Vec<Span>,
    /// The rest of the frame.
    pub free: Vec<Span>,
    pub free_minutes: i64,
    /// Free share of the frame in percent (0–100), for the length of the sun line in the week.
    pub free_percent: i64,
    pub phrase: Phrase,
}

/// Sunshine of `day`. All-day occurrences take no sunshine; occurrences of other days are
/// ignored, so the caller may pass a whole week. Neither does what the user has free or
/// what rests meanwhile ([`Occurrence::takes_time`]). When `day` is today and has appointments, the
/// sentence looks only at what is left of the frame, from the next quarter hour after `now`; the
/// bar still shows the whole day.
pub fn sun_day(
    day: NaiveDate,
    frame: DayFrame,
    now: NaiveDateTime,
    occurrences: &[Occurrence],
) -> SunDay {
    let busy = busy_spans(day, frame, occurrences);
    let free = complement(frame.start, frame.end, &busy);
    let free_minutes: i64 = free.iter().map(Span::minutes).sum();
    let free_percent = match frame.minutes() {
        0 => 0,
        total => free_minutes * 100 / total,
    };

    let phrase = if busy.is_empty() {
        Phrase::WholeDay
    } else if day == now.date() && now.time() > frame.start {
        // Today, part of the frame has passed: speak only of what is left, from the next quarter.
        let from = quarter_up(now.time());
        if frame.end <= from || (frame.end - from).num_minutes() < MIN_FREE_MINUTES {
            Phrase::DayOver
        } else {
            let rest = DayFrame {
                start: from,
                end: frame.end,
            };
            phrase(rest, &complement(rest.start, rest.end, &busy), false)
        }
    } else {
        phrase(frame, &free, true)
    };

    SunDay {
        day,
        frame,
        busy,
        free,
        free_minutes,
        free_percent,
        phrase,
    }
}

fn busy_spans(day: NaiveDate, frame: DayFrame, occurrences: &[Occurrence]) -> Vec<Span> {
    let mut spans: Vec<Span> = occurrences
        .iter()
        .filter(|o| o.takes_time())
        .filter_map(|o| match o.when_on(day)? {
            When::AllDay => None,
            When::Timed { start, end } => {
                // an end before the start runs past midnight
                let end = if end <= start { frame.end } else { end };
                let span = Span {
                    start: start.max(frame.start),
                    end: end.min(frame.end),
                };
                (span.start < span.end).then_some(span)
            }
        })
        .collect();
    spans.sort_by_key(|s| s.start);

    let mut merged: Vec<Span> = Vec::with_capacity(spans.len());
    for s in spans {
        match merged.last_mut() {
            Some(last) if s.start <= last.end => last.end = last.end.max(s.end),
            _ => merged.push(s),
        }
    }
    merged
}

/// The parts of `start..end` not covered by `busy` (sorted, merged).
fn complement(start: NaiveTime, end: NaiveTime, busy: &[Span]) -> Vec<Span> {
    let mut free = Vec::new();
    let mut cursor = start;
    for b in busy {
        if b.end <= cursor {
            continue;
        }
        if b.start >= end {
            break;
        }
        if b.start > cursor {
            free.push(Span {
                start: cursor,
                end: b.start,
            });
        }
        cursor = cursor.max(b.end);
    }
    if cursor < end {
        free.push(Span { start: cursor, end });
    }
    free
}

/// The next full quarter hour at or after `t` (23:50 stays 23:50: no wrap past midnight).
fn quarter_up(t: NaiveTime) -> NaiveTime {
    let m = t.hour() * 60 + t.minute() + u32::from(t.second() > 0);
    let q = m.div_ceil(15) * 15;
    NaiveTime::from_hms_opt(q / 60, q % 60, 0).unwrap_or(t)
}

/// The kind of sentence for the free stretches of `frame`. `whole_day`: the frame is a whole day,
/// so „Fast ganzer Tag frei“ may be said; for the rest of today it may not.
fn phrase(frame: DayFrame, free: &[Span], whole_day: bool) -> Phrase {
    let free_minutes: i64 = free.iter().map(Span::minutes).sum();
    let total = frame.minutes();
    if whole_day && total > 0 && free_minutes * 100 >= total * MOSTLY_FREE_PERCENT {
        return Phrase::MostlyFree;
    }
    // the largest stretch; on a tie the later one, the rest of the day reads more naturally
    let Some(best) = free
        .iter()
        .copied()
        .filter(|s| s.minutes() >= MIN_FREE_MINUTES)
        .max_by_key(|s| (s.minutes(), s.start))
    else {
        return Phrase::Busy;
    };
    if best.end == frame.end {
        Phrase::FreeFrom {
            from: best.start,
            part: PartOfDay::of(best.start),
        }
    } else if best.start == frame.start {
        Phrase::FreeUntil {
            until: best.end,
            part: PartOfDay::of(best.start),
        }
    } else {
        Phrase::FreeBetween {
            from: best.start,
            until: best.end,
            part: PartOfDay::of(best.start),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OccurrenceKey;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn occ(day: u32, from: (u32, u32), to: (u32, u32)) -> Occurrence {
        Occurrence {
            key: OccurrenceKey::new(format!("{day}-{}{}", from.0, from.1), d(day)),
            title: "Termin".into(),
            when: When::Timed {
                start: t(from.0, from.1),
                end: t(to.0, to.1),
            },
            origin: Default::default(),
            ends: None,
            absence: Default::default(),
            paused: false,
        }
    }

    /// Seen from another day, so the whole frame counts for the sentence.
    fn sun(day: u32, occs: &[Occurrence]) -> SunDay {
        sun_day(d(day), DayFrame::default(), d(1).and_time(t(12, 0)), occs)
    }

    #[test]
    fn no_appointments_is_a_whole_free_day() {
        let s = sun(20, &[]);
        assert_eq!(s.phrase, Phrase::WholeDay);
        assert_eq!(s.free_percent, 100);
        assert_eq!(
            s.free,
            [Span {
                start: t(7, 0),
                end: t(22, 0)
            }]
        );
    }

    #[test]
    fn all_day_entries_take_no_sunshine() {
        let mut bin = occ(17, (0, 0), (0, 0));
        bin.when = When::AllDay;
        assert_eq!(sun(17, &[bin]).phrase, Phrase::WholeDay);
    }

    #[test]
    fn a_short_call_leaves_the_day_mostly_free() {
        let s = sun(17, &[occ(17, (16, 0), (16, 30))]);
        assert_eq!(s.phrase, Phrase::MostlyFree);
        assert_eq!(s.free_minutes, 870);
        assert_eq!(s.free_percent, 96);
    }

    #[test]
    fn free_afternoon_after_the_dentist() {
        let s = sun(
            16,
            &[occ(16, (10, 0), (11, 0)), occ(16, (14, 30), (15, 30))],
        );
        assert_eq!(
            s.phrase,
            Phrase::FreeFrom {
                from: t(15, 30),
                part: PartOfDay::Afternoon
            }
        );
        assert_eq!(s.busy.len(), 2);
        assert_eq!(s.free.len(), 3);
    }

    #[test]
    fn overlapping_appointments_merge() {
        // train 08:30–18:30 with a workshop inside
        let s = sun(18, &[occ(18, (8, 30), (18, 30)), occ(18, (13, 0), (17, 0))]);
        assert_eq!(
            s.busy,
            [Span {
                start: t(8, 30),
                end: t(18, 30)
            }]
        );
        assert_eq!(
            s.phrase,
            Phrase::FreeFrom {
                from: t(18, 30),
                part: PartOfDay::Evening
            }
        );
    }

    #[test]
    fn free_until_a_visit_in_the_afternoon() {
        let s = sun(23, &[occ(23, (15, 0), (17, 0))]);
        assert_eq!(
            s.phrase,
            Phrase::FreeUntil {
                until: t(15, 0),
                part: PartOfDay::Morning
            }
        );
    }

    #[test]
    fn free_between_two_blocks() {
        let s = sun(22, &[occ(22, (7, 0), (11, 0)), occ(22, (14, 0), (22, 0))]);
        assert_eq!(
            s.phrase,
            Phrase::FreeBetween {
                from: t(11, 0),
                until: t(14, 0),
                part: PartOfDay::Morning
            }
        );
    }

    #[test]
    fn no_hour_left_is_busy() {
        let s = sun(22, &[occ(22, (7, 0), (12, 0)), occ(22, (12, 45), (22, 0))]);
        assert_eq!(s.phrase, Phrase::Busy);
    }

    #[test]
    fn appointments_outside_the_frame_are_clipped() {
        let s = sun(22, &[occ(22, (5, 0), (8, 0)), occ(22, (21, 0), (23, 30))]);
        assert_eq!(
            s.busy,
            [
                Span {
                    start: t(7, 0),
                    end: t(8, 0)
                },
                Span {
                    start: t(21, 0),
                    end: t(22, 0)
                }
            ]
        );
    }

    #[test]
    fn past_midnight_counts_to_the_end_of_the_frame() {
        let s = sun(31, &[occ(31, (19, 30), (1, 0))]);
        assert_eq!(
            s.busy,
            [Span {
                start: t(19, 30),
                end: t(22, 0)
            }]
        );
    }

    #[test]
    fn today_looks_only_at_what_is_left() {
        // morning free until 15:00, but it is already 14:00: the evening is what is left
        let occs = [occ(23, (15, 0), (17, 0))];
        let s = sun_day(d(23), DayFrame::default(), d(23).and_time(t(14, 0)), &occs);
        assert_eq!(
            s.phrase,
            Phrase::FreeFrom {
                from: t(17, 0),
                part: PartOfDay::Evening
            }
        );
        // the bar still shows the whole day
        assert_eq!(s.free_minutes, 780);
    }

    #[test]
    fn today_never_says_whole_day_when_the_appointments_are_past() {
        // dentist in the afternoon, it is 20:05: the evening from 20:15 is what is left
        let occs = [occ(17, (14, 30), (15, 30))];
        let s = sun_day(d(17), DayFrame::default(), d(17).and_time(t(20, 5)), &occs);
        assert_eq!(
            s.phrase,
            Phrase::FreeFrom {
                from: t(20, 15),
                part: PartOfDay::Evening
            }
        );
    }

    #[test]
    fn today_with_less_than_an_hour_left_says_nothing() {
        let occs = [occ(17, (14, 30), (15, 30))];
        let s = sun_day(d(17), DayFrame::default(), d(17).and_time(t(21, 55)), &occs);
        assert_eq!(s.phrase, Phrase::DayOver);
    }

    #[test]
    fn a_day_without_appointments_stays_whole_even_late() {
        let s = sun_day(d(20), DayFrame::default(), d(20).and_time(t(21, 55)), &[]);
        assert_eq!(s.phrase, Phrase::WholeDay);
    }

    #[test]
    fn quarter_up_rounds_to_the_next_quarter() {
        assert_eq!(quarter_up(t(20, 5)), t(20, 15));
        assert_eq!(quarter_up(t(20, 15)), t(20, 15));
        assert_eq!(quarter_up(t(23, 50)), t(23, 50));
    }

    #[test]
    fn today_after_the_frame_is_over() {
        let occs = [occ(23, (15, 0), (17, 0))];
        let s = sun_day(d(23), DayFrame::default(), d(23).and_time(t(22, 30)), &occs);
        assert_eq!(s.phrase, Phrase::DayOver);
    }

    #[test]
    fn other_days_are_ignored() {
        let s = sun(20, &[occ(21, (9, 0), (17, 0))]);
        assert_eq!(s.phrase, Phrase::WholeDay);
    }
}
