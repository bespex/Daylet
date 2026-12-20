//! The main view for one day: its appointments, *Heute* and *Voraus* (`app-beschreibung.md` §2).
//!
//! The core only decides what stands where; wording and layout belong to the apps.

use std::collections::HashMap;

use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime};

use crate::absence::away_since;
use crate::schedule::{casts_shadow_on, due_day, is_possible_on};
use crate::{Lead, Occurrence, OccurrenceKey, Origin, Preparation, When};

/// How many days before a journey *Voraus* shows what falls into it.
const BEFORE_LEAVING: u64 = 3;

/// Everything the main view shows for one day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayView {
    pub day: NaiveDate,
    /// The appointments of the day, all-day first, then by start time.
    pub agenda: Vec<AgendaEntry>,
    /// *Heute*: the preparations due on this day, open and done.
    pub due: Vec<DueEntry>,
    /// *Voraus*: later occurrences that have preparations, earliest first.
    pub ahead: Vec<AheadGroup>,
}

impl DayView {
    /// Open preparations under *Heute*: the shadow of the day.
    pub fn open_count(&self) -> usize {
        self.due.iter().filter(|e| !e.done).count()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaEntry {
    pub occurrence: OccurrenceKey,
    pub title: String,
    /// The part of it on this day.
    pub when: When,
    /// As it begins on its first day.
    pub own: When,
    /// When it ends, if that is on a later day than it begins.
    pub ends: Option<(NaiveDate, NaiveTime)>,
    pub origin: Origin,
    /// Its calendar rests because the user is free.
    pub paused: bool,
    /// Already over (shown paler).
    pub past: bool,
}

/// A preparation under *Heute*, with the occurrence it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueEntry {
    pub id: String,
    pub title: String,
    pub done: bool,
    pub occurrence: OccurrenceKey,
    pub occurrence_title: String,
    /// Here because of a resolution (*↑*): it can be laid back to *Voraus* (*↓*).
    pub intended: bool,
}

/// One later occurrence under *Voraus* with all its preparations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AheadGroup {
    pub occurrence: OccurrenceKey,
    pub title: String,
    pub when: When,
    /// The user is away then (a journey that begins earlier).
    pub away: bool,
    pub preparations: Vec<AheadEntry>,
}

impl AheadGroup {
    /// Open preparations: the shadow of this occurrence. Zero means the line turns sunny.
    pub fn open_count(&self) -> usize {
        self.preparations.iter().filter(|e| !e.done).count()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AheadEntry {
    pub id: String,
    pub title: String,
    pub done: bool,
    pub hint: AheadHint,
}

/// The small note behind a preparation under *Voraus*. At most one, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AheadHint {
    /// Done, or due on the event day without anything special: no note.
    None,
    /// Resolved for this day (*↑*): „für Do 17.“ / „für Heute“.
    Intended(NaiveDate),
    /// Due on the viewed day although the event is later: „heute dran“.
    DueOnDay,
    /// The lead has begun, it is not due yet: „jetzt möglich“.
    Possible,
    /// The lead, not begun yet: „am Vortag“, „ab 3 Tagen vorher“ …
    Lead(Lead),
}

/// Builds the view of `day`, seen at `now`.
///
/// `occurrences` should cover `day` and the horizon *Voraus* is meant to show; the caller decides
/// how far ahead that is. Preparations whose occurrence is missing are left out: their event was
/// deleted or moved out of the counted calendars.
pub fn day_view(
    day: NaiveDate,
    now: NaiveDateTime,
    occurrences: &[Occurrence],
    preparations: &[Preparation],
) -> DayView {
    let today = now.date();
    let by_key: HashMap<&OccurrenceKey, &Occurrence> =
        occurrences.iter().map(|o| (&o.key, o)).collect();

    let mut sorted: Vec<&Occurrence> = occurrences.iter().collect();
    sorted.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));

    let mut agenda: Vec<AgendaEntry> = sorted
        .iter()
        .filter_map(|o| {
            Some(AgendaEntry {
                occurrence: o.key.clone(),
                title: o.title.clone(),
                when: o.when_on(day)?,
                own: o.when,
                ends: o.ends,
                origin: o.origin.clone(),
                paused: o.paused,
                past: o.is_past(now),
            })
        })
        .collect();
    // what began on an earlier day stands where it lies on this one, as in the week list
    agenda.sort_by(|a, b| (a.when, &a.title).cmp(&(b.when, &b.title)));

    // Order of the occurrences, so that *Heute* lists by event, then in input order.
    let rank: HashMap<&OccurrenceKey, usize> = sorted
        .iter()
        .enumerate()
        .map(|(i, o)| (&o.key, i))
        .collect();

    let mut due: Vec<(usize, DueEntry)> = preparations
        .iter()
        .filter_map(|p| {
            let occ = by_key.get(&p.occurrence)?;
            (due_day(p, occ.day(), today) == day).then(|| {
                (
                    rank[&p.occurrence],
                    DueEntry {
                        id: p.id.clone(),
                        title: p.title.clone(),
                        done: p.done,
                        occurrence: p.occurrence.clone(),
                        occurrence_title: occ.title.clone(),
                        intended: p.intended.is_some(),
                    },
                )
            })
        })
        .collect();
    due.sort_by_key(|(r, _)| *r);

    let ahead = sorted
        .iter()
        .filter(|o| o.day() > day)
        .filter_map(|o| {
            let its: Vec<&Preparation> = preparations
                .iter()
                .filter(|p| p.occurrence == o.key)
                .collect();
            if its.is_empty() {
                return None;
            }
            let left = away_since(o, occurrences);
            // what falls into a journey has to be thought of before leaving
            let leaving = left.is_some_and(|l| {
                day < l
                    && l.checked_sub_days(Days::new(BEFORE_LEAVING))
                        .is_none_or(|d| d <= day)
            });
            let shadow = its
                .iter()
                .any(|p| casts_shadow_on(p, o.day(), day) || (leaving && !p.done));
            let preparations = its
                .iter()
                .map(|p| AheadEntry {
                    id: p.id.clone(),
                    title: p.title.clone(),
                    done: p.done,
                    hint: hint(p, o.day(), today, day),
                })
                .collect();
            shadow.then(|| AheadGroup {
                occurrence: o.key.clone(),
                title: o.title.clone(),
                when: o.when,
                away: left.is_some(),
                preparations,
            })
        })
        .collect();

    DayView {
        day,
        agenda,
        due: due.into_iter().map(|(_, e)| e).collect(),
        ahead,
    }
}

fn hint(p: &Preparation, event_day: NaiveDate, today: NaiveDate, day: NaiveDate) -> AheadHint {
    if p.done {
        AheadHint::None
    } else if let Some(d) = p.intended {
        AheadHint::Intended(d)
    } else if due_day(p, event_day, today) == day {
        AheadHint::DueOnDay
    } else if is_possible_on(p, event_day, today, day) {
        AheadHint::Possible
    } else if p.lead != Lead::SameDay {
        AheadHint::Lead(p.lead)
    } else {
        AheadHint::None
    }
}
