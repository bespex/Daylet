//! Days off and away (`app-beschreibung.md` §2, *Frei und weg*).
//!
//! The word „Urlaub“ says neither whether someone has the time free nor whether they are away, so
//! Daylet asks both about each single entry and never answers by itself. An answer holds for that
//! one occurrence only.

use std::collections::{HashMap, HashSet};

use chrono::{Days, NaiveDate};

use crate::{Occurrence, OccurrenceKey, Origin, When};

/// What the user said about an entry. Both, one or neither may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Absence {
    /// „Ich habe frei“: the entry takes no sunshine, and paused calendars rest meanwhile.
    pub free: bool,
    /// „Ich bin weg“: not at home.
    pub away: bool,
}

/// How many days before an entry begins Daylet asks about it.
pub const ASK_AHEAD: u64 = 14;

/// An all-day entry of one day is only asked about if its title holds one of these. They decide
/// about the question, never about the answer.
const WORDS: [&str; 5] = ["urlaub", "ferien", "gleittag", "brückentag", "elternzeit"];

/// Whether the two questions make sense for `o`: an all-day entry or one of a whole day or longer,
/// from a calendar.
pub fn can_answer(o: &Occurrence) -> bool {
    o.origin != Origin::Contacts && (o.when == When::AllDay || o.is_long())
}

/// Whether Daylet asks about `o` by itself, at some time.
fn worth_asking(o: &Occurrence) -> bool {
    let title = o.title.to_lowercase();
    can_answer(o) && (o.is_long() || WORDS.iter().any(|w| title.contains(w)))
}

/// The entries of `day` the user can place: those with an answer and, until they are over, those
/// worth asking about.
pub fn spans<'a>(
    day: NaiveDate,
    today: NaiveDate,
    occurrences: &'a [Occurrence],
    answers: &HashMap<OccurrenceKey, Absence>,
) -> Vec<&'a Occurrence> {
    let mut seen = HashSet::new();
    occurrences
        .iter()
        .filter(|o| o.covers(day) && can_answer(o))
        .filter(|o| answers.contains_key(&o.key) || (o.last_day() >= today && worth_asking(o)))
        .filter(|o| seen.insert(&o.key))
        .collect()
}

/// The entry to ask about now: the earliest one without an answer that is not over and begins
/// within [`ASK_AHEAD`] days.
pub fn question<'a>(
    today: NaiveDate,
    occurrences: impl IntoIterator<Item = &'a Occurrence>,
    answers: &HashMap<OccurrenceKey, Absence>,
) -> Option<&'a Occurrence> {
    let horizon = today.checked_add_days(Days::new(ASK_AHEAD))?;
    occurrences
        .into_iter()
        .filter(|o| o.day() <= horizon && o.last_day() >= today)
        .filter(|o| worth_asking(o) && !answers.contains_key(&o.key))
        .min_by(|a, b| a.sort_key().cmp(&b.sort_key()))
}

/// Puts the answers on the occurrences and lets the calendars `paused` rest while the user is free:
/// their timed events then take no sunshine and send no reminders. An entry with an answer of its
/// own never rests.
pub fn mark(
    occurrences: &mut [Occurrence],
    answers: &HashMap<OccurrenceKey, Absence>,
    paused: &[String],
) {
    for o in occurrences.iter_mut() {
        o.absence = match answers.get(&o.key) {
            Some(a) if can_answer(o) => *a,
            _ => Absence::default(),
        };
    }
    let free: Vec<_> = occurrences
        .iter()
        .filter(|o| o.absence.free)
        .map(|o| (o.starts_at(), o.ends_at()))
        .collect();
    for o in occurrences.iter_mut() {
        let rests = matches!(&o.origin, Origin::Calendar(c) if paused.contains(c));
        let at = o.starts_at();
        o.paused = rests
            && o.when != When::AllDay
            && !answers.contains_key(&o.key)
            && free.iter().any(|(from, until)| *from <= at && at < *until);
    }
}

/// Whether the user has `day` off.
pub fn is_free(day: NaiveDate, occurrences: &[Occurrence]) -> bool {
    occurrences.iter().any(|o| o.absence.free && o.covers(day))
}

/// The day the user leaves, if they are away when `o` takes place.
pub fn away_since(o: &Occurrence, occurrences: &[Occurrence]) -> Option<NaiveDate> {
    occurrences
        .iter()
        .filter(|t| t.absence.away && t.key != o.key)
        .filter(|t| t.day() < o.day() && t.covers(o.day()))
        .map(Occurrence::day)
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDateTime, NaiveTime};

    use crate::{
        DayFrame, Lead, NotifySettings, Phrase, Preparation, SheetEntry, day_sheet, day_view,
        notices, sun_day,
    };

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn t(h: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, 0, 0).unwrap()
    }

    fn now() -> NaiveDateTime {
        d(10).and_time(t(6))
    }

    fn occ(uid: &str, day: u32, calendar: &str, hours: Option<(u32, u32)>) -> Occurrence {
        Occurrence::new(
            OccurrenceKey::new(uid, d(day)),
            uid,
            match hours {
                None => When::AllDay,
                Some((a, b)) => When::Timed {
                    start: t(a),
                    end: t(b),
                },
            },
            Origin::Calendar(calendar.into()),
        )
    }

    /// All-day from the 21st to the 27th, a work meeting and a private date on the 22nd.
    fn list() -> Vec<Occurrence> {
        let mut trip = occ("Urlaub Tirol", 21, "privat", None);
        trip.ends = Some((d(27), NaiveTime::MIN));
        vec![
            trip,
            occ("Jour fixe", 22, "büro", Some((9, 10))),
            occ("Skikurs", 22, "privat", Some((14, 16))),
            occ("Müllabfuhr", 24, "privat", None),
        ]
    }

    fn answer(free: bool, away: bool) -> HashMap<OccurrenceKey, Absence> {
        [(
            OccurrenceKey::new("Urlaub Tirol", d(21)),
            Absence { free, away },
        )]
        .into()
    }

    #[test]
    fn it_asks_from_two_weeks_before_until_it_is_over_and_only_once() {
        let l = list();
        let none = HashMap::new();
        assert!(question(d(6), &l, &none).is_none());
        for day in [7, 21, 27] {
            assert_eq!(question(d(day), &l, &none).unwrap().title, "Urlaub Tirol");
        }
        assert!(question(d(28), &l, &none).is_none());
        // "neither" is an answer, too
        assert!(question(d(16), &l, &answer(false, false)).is_none());
    }

    #[test]
    fn what_is_over_is_only_offered_with_an_answer() {
        let l = list();
        let on = |today, answers: &_| spans(d(22), d(today), &l, answers).len();
        assert_eq!(on(27, &HashMap::new()), 1);
        assert_eq!(on(28, &HashMap::new()), 0);
        assert_eq!(on(28, &answer(true, false)), 1);
    }

    #[test]
    fn single_days_are_asked_about_by_their_title_only() {
        let none = HashMap::new();
        let one = |title: &str, hours| [occ(title, 18, "privat", hours)];
        assert!(question(d(16), &one("Sommerurlaub", None), &none).is_some());
        assert!(question(d(16), &one("Müllabfuhr", None), &none).is_none());
        assert!(question(d(16), &one("Urlaub planen", Some((9, 10))), &none).is_none());
        // a party past midnight is no stay
        let mut party = occ("Feier", 18, "privat", Some((20, 23)));
        party.ends = Some((d(19), t(2)));
        assert!(question(d(16), &[party], &none).is_none());
    }

    #[test]
    fn nothing_changes_without_an_answer_or_without_a_paused_calendar() {
        let paused = ["büro".to_string()];
        let mut l = list();
        mark(&mut l, &HashMap::new(), &paused);
        assert!(l.iter().all(|o| !o.paused) && !is_free(d(22), &l));
        mark(&mut l, &answer(true, false), &[]);
        assert!(l.iter().all(|o| !o.paused) && is_free(d(27), &l) && !is_free(d(28), &l));
        mark(&mut l, &answer(false, true), &paused);
        assert!(l.iter().all(|o| !o.paused) && !is_free(d(22), &l));
    }

    #[test]
    fn a_paused_calendar_rests_while_free() {
        let mut l = list();
        l.remove(2);
        mark(&mut l, &answer(true, true), &["büro".to_string()]);
        let sun = sun_day(d(22), DayFrame::default(), now(), &l);
        assert_eq!(sun.phrase, Phrase::WholeDay);
        let sheet = day_sheet(d(22), now(), DayFrame::default(), &l, &[]);
        assert!(sheet.iter().any(
            |e| matches!(e, SheetEntry::Event { title, paused: true, .. } if title == "Jour fixe")
        ));
        assert_eq!(
            sheet
                .iter()
                .filter(|e| matches!(e, SheetEntry::Free { .. }))
                .count(),
            1
        );
        let said = notices(
            now(),
            &l,
            &[],
            &Default::default(),
            &NotifySettings::default(),
        );
        assert!(said.iter().all(|n| {
            n.occurrence
                .as_ref()
                .is_some_and(|o| o.title != "Jour fixe")
        }));
    }

    #[test]
    fn a_meeting_before_the_holiday_begins_still_counts() {
        let mut off = occ("Urlaub", 18, "privat", Some((14, 23)));
        off.ends = Some((d(20), t(18)));
        let mut l = vec![
            off,
            occ("früh", 18, "büro", Some((9, 10))),
            occ("spät", 18, "büro", Some((15, 16))),
        ];
        let key = l[0].key.clone();
        let free = Absence {
            free: true,
            away: false,
        };
        mark(&mut l, &[(key, free)].into(), &["büro".into()]);
        assert!(!l[1].paused && l[2].paused);
        // the holiday itself takes no sunshine, though it has times
        assert_eq!(
            sun_day(d(19), DayFrame::default(), now(), &l).phrase,
            Phrase::WholeDay
        );
    }

    #[test]
    fn what_falls_into_a_journey_is_shown_before_leaving() {
        let mut l = list();
        mark(&mut l, &answer(true, true), &[]);
        let key = OccurrenceKey::new("Müllabfuhr", d(24));
        let prep = [Preparation::new("p", key, "Tonne", Lead::SameDay)];
        let ahead = |day| day_view(d(day), now(), &l, &prep).ahead;
        assert!(ahead(17).is_empty());
        assert!(ahead(18)[0].away);
        mark(&mut l, &answer(true, false), &[]);
        assert!(day_view(d(18), now(), &l, &prep).ahead.is_empty());
    }
}
