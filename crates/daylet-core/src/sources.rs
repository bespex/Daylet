//! What the event sources deliver, turned into occurrences (`umsetzung.md` §3.2).
//!
//! Calendars come with their recurrences already resolved (the phone's `Instances`, later the
//! desktop's CalDAV client). Birthdays come from the contacts as a day in the year and become one
//! occurrence per year. A server's birthday calendar would show the same birthdays a second time;
//! such doubles are dropped in favour of the contact.

use chrono::{Datelike, NaiveDate};

use crate::{Occurrence, OccurrenceKey, Origin, When};

/// A birthday from the address book: the contact's UID and name, the day in the year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Birthday {
    pub uid: String,
    pub name: String,
    pub month: u32,
    pub day: u32,
}

impl Birthday {
    /// Its day in `year`; 29 February is the 28th in other years.
    fn in_year(&self, year: i32) -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(year, self.month, self.day).or_else(|| {
            (self.month == 2 && self.day == 29)
                .then(|| NaiveDate::from_ymd_opt(year, 2, 28))
                .flatten()
        })
    }
}

/// The occurrences between `from` and `to` (both included): the calendars' `events` and one per
/// year and birthday, all-day events that double a birthday dropped, sorted.
///
/// A double is an all-day event on the birthday whose title contains the contact's name, as the
/// server's birthday calendar has them („Lea Meier“, „Geburtstag: Lea Meier“).
pub fn with_birthdays(
    events: Vec<Occurrence>,
    birthdays: &[Birthday],
    from: NaiveDate,
    to: NaiveDate,
) -> Vec<Occurrence> {
    let mut born: Vec<(NaiveDate, &Birthday)> = Vec::new();
    // the same person from two address books counts once
    let mut seen: Vec<(&str, u32, u32)> = Vec::new();
    for b in birthdays {
        let person = (b.name.trim(), b.month, b.day);
        if seen.contains(&person) {
            continue;
        }
        seen.push(person);
        for year in from.year()..=to.year() {
            if let Some(day) = b.in_year(year).filter(|d| (from..=to).contains(d)) {
                born.push((day, b));
            }
        }
    }
    let doubled = |o: &Occurrence| {
        o.when == When::AllDay
            && born.iter().any(|(day, b)| {
                *day == o.day() && !b.name.trim().is_empty() && o.title.contains(b.name.trim())
            })
    };
    let mut all: Vec<Occurrence> = events.into_iter().filter(|o| !doubled(o)).collect();
    all.extend(born.iter().map(|(day, b)| Occurrence {
        key: OccurrenceKey::new(b.uid.clone(), *day),
        title: format!("{} hat Geburtstag", b.name.trim()),
        when: When::AllDay,
        origin: Origin::Contacts,
        ends: None,
        absence: Default::default(),
        paused: false,
    }));
    all.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn lea(month: u32, day: u32) -> Birthday {
        Birthday {
            uid: "lea-uid".into(),
            name: "Lea Meier".into(),
            month,
            day,
        }
    }

    fn all_day(uid: &str, day: NaiveDate, title: &str) -> Occurrence {
        Occurrence {
            key: OccurrenceKey::new(uid, day),
            title: title.into(),
            when: When::AllDay,
            origin: Origin::Calendar("/cal/geburtstage/".into()),
            ends: None,
            absence: Default::default(),
            paused: false,
        }
    }

    #[test]
    fn a_birthday_comes_once_a_year_within_the_range() {
        let occ = with_birthdays(vec![], &[lea(1, 3)], d(2026, 12, 1), d(2028, 2, 1));
        let days: Vec<NaiveDate> = occ.iter().map(Occurrence::day).collect();
        assert_eq!(days, [d(2027, 1, 3), d(2028, 1, 3)]);
        assert_eq!(occ[0].title, "Lea Meier hat Geburtstag");
        assert_eq!(occ[0].origin, Origin::Contacts);
        assert_eq!(occ[0].key.uid, "lea-uid");
    }

    #[test]
    fn the_29th_of_february_is_kept_in_other_years() {
        let occ = with_birthdays(vec![], &[lea(2, 29)], d(2027, 1, 1), d(2028, 12, 31));
        let days: Vec<NaiveDate> = occ.iter().map(Occurrence::day).collect();
        assert_eq!(days, [d(2027, 2, 28), d(2028, 2, 29)]);
    }

    #[test]
    fn the_servers_birthday_calendar_does_not_double_the_contact() {
        let day = d(2026, 12, 19);
        let events = vec![
            all_day("srv-1", day, "Geburtstag: Lea Meier"),
            all_day("srv-2", day, "Tom Berg"),
            all_day("other", d(2026, 12, 20), "Lea Meier"),
        ];
        let twice = Birthday {
            uid: "lea-google".into(),
            ..lea(12, 19)
        };
        let occ = with_birthdays(
            events,
            &[lea(12, 19), twice],
            d(2026, 12, 18),
            d(2026, 12, 31),
        );
        let uids: Vec<&str> = occ.iter().map(|o| o.key.uid.as_str()).collect();
        assert_eq!(uids, ["lea-uid", "srv-2", "other"]);
    }
}
