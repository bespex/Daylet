//! Where a preparation stands: under *Heute* („heute muss das sein“) or under *Voraus*, there
//! possibly marked „jetzt möglich“ (`app-beschreibung.md` §2, *Wann eine Vorbereitung dran ist*).

use chrono::NaiveDate;

use crate::Preparation;

/// The day on which `prep` stands under *Heute*, for an event on `event_day`, seen on `today`.
///
/// 1. A resolution (*↑*) wins.
/// 2. Otherwise the event day for a lead of *am Tag*, the day before for every longer lead.
/// 3. An open preparation whose day has passed moves along to today, until the event is over.
///
/// A preparation is never due after its event: a resolution later than the event counts as the
/// event day.
pub fn due_day(prep: &Preparation, event_day: NaiveDate, today: NaiveDate) -> NaiveDate {
    let planned = prep
        .intended
        .unwrap_or_else(|| prep.lead.must(event_day))
        .min(event_day);
    if !prep.done && planned < today && event_day >= today {
        today
    } else {
        planned
    }
}

/// Whether `prep` stands under *Heute* when the user looks at `day`.
pub fn is_due_on(
    prep: &Preparation,
    event_day: NaiveDate,
    today: NaiveDate,
    day: NaiveDate,
) -> bool {
    due_day(prep, event_day, today) == day
}

/// Whether `prep` is open, not yet due on `day`, but its lead has begun: *Voraus* shows
/// „jetzt möglich“.
pub fn is_possible_on(
    prep: &Preparation,
    event_day: NaiveDate,
    today: NaiveDate,
    day: NaiveDate,
) -> bool {
    !prep.done && prep.lead.before(event_day) <= day && due_day(prep, event_day, today) > day
}

/// Whether `prep` casts its shadow on `day`: its lead has begun, or it is a resolution. Only events
/// with such a preparation stand under *Voraus*; the rest is not yet anything to think about.
pub fn casts_shadow_on(prep: &Preparation, event_day: NaiveDate, day: NaiveDate) -> bool {
    prep.intended.is_some() || prep.lead.before(event_day) <= day
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Lead;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    /// Wednesday, 16 December 2026, as in the click dummy.
    const TODAY: u32 = 16;

    /// The event day does not matter to the schedule functions; they get it as argument.
    fn prep(title: &str, lead: Lead) -> Preparation {
        Preparation::new(title, crate::OccurrenceKey::new("ev", d(1)), title, lead)
    }

    #[test]
    fn same_day_is_due_on_the_event_day() {
        let p = prep("Versichertenkarte einstecken", Lead::SameDay);
        assert_eq!(due_day(&p, d(18), d(TODAY)), d(18));
        // not even „possible“ before: it belongs to the day itself
        assert!(!is_possible_on(&p, d(18), d(TODAY), d(TODAY)));
    }

    #[test]
    fn day_before_puts_the_bin_out_on_the_eve() {
        let p = prep("Tonne an die Straße stellen", Lead::DayBefore);
        assert!(is_due_on(&p, d(17), d(TODAY), d(TODAY)));
        assert!(!is_due_on(&p, d(17), d(TODAY), d(17)));
    }

    #[test]
    fn longer_lead_is_possible_early_and_due_the_day_before() {
        // birthday on Saturday the 19th, gift from one week before
        let p = prep("Geschenk besorgen", Lead::OneWeek);
        assert_eq!(due_day(&p, d(19), d(TODAY)), d(18));
        assert!(is_possible_on(&p, d(19), d(TODAY), d(TODAY)));
        assert!(!is_possible_on(&p, d(19), d(TODAY), d(18)));
    }

    #[test]
    fn longer_lead_is_not_possible_before_it_begins() {
        let p = prep("Wichtelgeschenk einpacken", Lead::ThreeDays);
        assert!(!is_possible_on(&p, d(21), d(TODAY), d(TODAY)));
        assert!(is_possible_on(&p, d(21), d(TODAY), d(18)));
    }

    #[test]
    fn resolution_wins_over_lead() {
        let mut p = prep("Koffer packen", Lead::DayBefore);
        p.intended = Some(d(TODAY));
        assert_eq!(due_day(&p, d(18), d(TODAY)), d(TODAY));
    }

    #[test]
    fn missed_resolution_moves_along() {
        let mut p = prep("Bahnticket herunterladen", Lead::SameDay);
        p.intended = Some(d(14));
        assert_eq!(due_day(&p, d(18), d(TODAY)), d(TODAY));
    }

    #[test]
    fn open_preparation_stays_until_the_event() {
        // due on the 20th, still open on the event day
        let p = prep("Wichtelgeschenk einpacken", Lead::ThreeDays);
        assert_eq!(due_day(&p, d(21), d(21)), d(21));
    }

    #[test]
    fn done_preparation_stays_on_its_day() {
        let mut p = prep("Tischreservierung bestätigen", Lead::ThreeDays);
        p.done = true;
        assert_eq!(due_day(&p, d(21), d(21)), d(20));
        assert!(!is_possible_on(&p, d(21), d(TODAY), d(19)));
    }

    #[test]
    fn nothing_moves_after_the_event() {
        let p = prep("Versichertenkarte einstecken", Lead::SameDay);
        assert_eq!(due_day(&p, d(15), d(TODAY)), d(15));
    }

    #[test]
    fn resolution_after_the_event_counts_as_event_day() {
        let mut p = prep("Raclette-Zutaten besorgen", Lead::DayBefore);
        p.intended = Some(d(31));
        assert_eq!(due_day(&p, d(28), d(TODAY)), d(28));
    }
}
