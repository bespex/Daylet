use chrono::{Days, NaiveDate};

/// How long before its event a preparation becomes due (`app-beschreibung.md` §2).
///
/// Deliberately only four steps; there is no free choice of days.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lead {
    /// On the day of the event (default, also for freely typed preparations).
    #[default]
    SameDay,
    /// The day before the event.
    DayBefore,
    /// Three days before the event.
    ThreeDays,
    /// One week before the event.
    OneWeek,
}

impl Lead {
    /// All steps in the order the UI cycles through them.
    pub const ALL: [Lead; 4] = [
        Lead::SameDay,
        Lead::DayBefore,
        Lead::ThreeDays,
        Lead::OneWeek,
    ];

    /// Number of days before the event.
    pub fn days(self) -> u64 {
        match self {
            Lead::SameDay => 0,
            Lead::DayBefore => 1,
            Lead::ThreeDays => 3,
            Lead::OneWeek => 7,
        }
    }

    /// The next step, wrapping around (a click on the lead tag under *Typen*).
    pub fn next(self) -> Lead {
        let i = Lead::ALL.iter().position(|&l| l == self).unwrap_or(0);
        Lead::ALL[(i + 1) % Lead::ALL.len()]
    }

    /// From this day on the preparation is possible (*Voraus*, „jetzt möglich“).
    ///
    /// Saturates at the earliest representable date instead of panicking.
    pub fn before(self, event_day: NaiveDate) -> NaiveDate {
        sub_days(event_day, self.days())
    }

    /// On this day the preparation must be done (*Heute*): the event day for [`Lead::SameDay`],
    /// the day before for every longer lead.
    pub fn must(self, event_day: NaiveDate) -> NaiveDate {
        sub_days(event_day, self.days().min(1))
    }
}

fn sub_days(day: NaiveDate, n: u64) -> NaiveDate {
    day.checked_sub_days(Days::new(n)).unwrap_or(NaiveDate::MIN)
}

/// One thing to do before an event: a name and a check box, nothing more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preparation {
    pub title: String,
    pub done: bool,
    /// The day the user has resolved to do it (*↑ Heute*). A resolution, not a deadline.
    pub intended: Option<NaiveDate>,
    pub lead: Lead,
}

impl Preparation {
    /// A new open preparation without resolution.
    pub fn new(title: impl Into<String>, lead: Lead) -> Self {
        Self {
            title: title.into(),
            done: false,
            intended: None,
            lead,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_cycles_through_all_steps() {
        let mut lead = Lead::default();
        let mut seen = vec![lead];
        for _ in 0..Lead::ALL.len() {
            lead = lead.next();
            seen.push(lead);
        }
        assert_eq!(
            seen,
            [
                Lead::SameDay,
                Lead::DayBefore,
                Lead::ThreeDays,
                Lead::OneWeek,
                Lead::SameDay
            ]
        );
    }

    #[test]
    fn before_counts_back_across_month_and_year() {
        let new_year = NaiveDate::from_ymd_opt(2027, 1, 2).unwrap();
        assert_eq!(
            Lead::OneWeek.before(new_year),
            NaiveDate::from_ymd_opt(2026, 12, 26).unwrap()
        );
        assert_eq!(Lead::SameDay.before(new_year), new_year);
    }

    #[test]
    fn must_is_the_event_day_or_the_day_before() {
        let event = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
        let eve = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        assert_eq!(Lead::SameDay.must(event), event);
        for lead in [Lead::DayBefore, Lead::ThreeDays, Lead::OneWeek] {
            assert_eq!(lead.must(event), eve);
        }
    }

    #[test]
    fn before_saturates() {
        assert_eq!(Lead::OneWeek.before(NaiveDate::MIN), NaiveDate::MIN);
    }
}
