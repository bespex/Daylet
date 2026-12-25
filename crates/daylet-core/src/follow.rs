//! The same event again some time later (`app-beschreibung.md` §3): the next check-up, set while the
//! last one is at hand.

use chrono::{Days, Months, NaiveDate};

/// How much later, as one says it when leaving.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Later {
    FourWeeks,
    ThreeMonths,
    SixMonths,
    OneYear,
}

impl Later {
    pub const ALL: [Later; 4] = [
        Later::FourWeeks,
        Later::ThreeMonths,
        Later::SixMonths,
        Later::OneYear,
    ];

    /// That much after an event on `day`, on the same day of the week: who was there on a Tuesday
    /// gets no Sunday. Counted from today if it is over.
    pub fn after(self, day: NaiveDate, today: NaiveDate) -> NaiveDate {
        let from = day.max(today);
        let months = |n| from.checked_add_months(Months::new(n));
        let about = match self {
            Later::FourWeeks => from.checked_add_days(Days::new(28)),
            Later::ThreeMonths => months(3),
            Later::SixMonths => months(6),
            Later::OneYear => months(12),
        }
        .unwrap_or(from);
        let weekday = chrono::Datelike::weekday(&day);
        let off = chrono::Datelike::weekday(&about).days_since(weekday);
        // to the nearest one, up to three days on either side
        let nearest = if off <= 3 {
            about.checked_sub_days(Days::new(off.into()))
        } else {
            about.checked_add_days(Days::new((7 - off).into()))
        };
        nearest.unwrap_or(about)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn all(day: &str, today: &str) -> Vec<String> {
        let after = |l: Later| l.after(d(day), d(today)).to_string();
        Later::ALL.into_iter().map(after).collect()
    }

    #[test]
    fn the_day_of_the_week_stays() {
        // a Tuesday
        let later = ["2027-02-09", "2027-04-13", "2027-07-13", "2028-01-11"];
        assert_eq!(all("2027-01-12", "2026-12-25"), later);
    }

    #[test]
    fn what_is_over_counts_from_today() {
        // last Tuesday, seen on a Friday
        let later = ["2027-01-19", "2027-03-23", "2027-06-22", "2027-12-28"];
        for day in ["2026-12-22", "2026-03-10"] {
            let after = all(day, "2026-12-25");
            assert_eq!(after, later, "{day}");
        }
    }

    #[test]
    fn a_month_too_short_ends_earlier() {
        assert_eq!(
            Later::ThreeMonths.after(d("2026-11-30"), d("2026-11-01")),
            d("2027-03-01")
        );
    }
}
