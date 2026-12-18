//! The main view for one day: its appointments, *Heute* and *Voraus* (`app-beschreibung.md` §2).
//!
//! The core only decides what stands where; wording and layout belong to the apps.

use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime};

use crate::schedule::{casts_shadow_on, due_day, is_possible_on};
use crate::{Lead, Occurrence, OccurrenceKey, Origin, Preparation, When};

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
    pub when: When,
    pub origin: Origin,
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

    let agenda = sorted
        .iter()
        .filter(|o| o.day() == day)
        .map(|o| AgendaEntry {
            occurrence: o.key.clone(),
            title: o.title.clone(),
            when: o.when,
            origin: o.origin.clone(),
            past: o.is_past(now),
        })
        .collect();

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
            let shadow = preparations
                .iter()
                .filter(|p| p.occurrence == o.key)
                .any(|p| casts_shadow_on(p, o.day(), day));
            let preparations: Vec<AheadEntry> = preparations
                .iter()
                .filter(|p| p.occurrence == o.key)
                .map(|p| AheadEntry {
                    id: p.id.clone(),
                    title: p.title.clone(),
                    done: p.done,
                    hint: hint(p, o.day(), today, day),
                })
                .collect();
            (shadow && !preparations.is_empty()).then(|| AheadGroup {
                occurrence: o.key.clone(),
                title: o.title.clone(),
                when: o.when,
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
