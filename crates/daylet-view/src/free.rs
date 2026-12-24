//! *Frei* on the phone (*Wann passt es?*): where something of a length fits, day by day.

use chrono::{NaiveDate, NaiveDateTime};
use daylet_core::{Beside, Opening, Window, openings, whole_day_titles};
use serde::Serialize;

use crate::{Data, State};

/// A free stretch of a day; minutes since midnight.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeTimeDto {
    pub date: String,
    pub from: u32,
    pub until: u32,
    pub all_day: bool,
    /// The day's all-day entries: they take no time, but one should know.
    pub whole_day: Vec<String>,
    pub after: Option<BesideDto>,
    pub before: Option<BesideDto>,
    /// The round that offers a time in it to others.
    pub offered: Option<String>,
}

/// An appointment beside it and the minute it ends or begins.
#[derive(Debug, Serialize)]
pub struct BesideDto {
    pub title: String,
    pub at: u32,
}

impl BesideDto {
    fn of(b: Beside) -> Self {
        Self {
            title: b.title,
            at: b.at,
        }
    }
}

impl FreeTimeDto {
    fn of(day: NaiveDate, o: Opening, whole_day: Vec<String>, offered: Option<String>) -> Self {
        Self {
            date: day.to_string(),
            from: o.from,
            until: o.until,
            all_day: o.all_day,
            whole_day,
            after: o.after.map(BesideDto::of),
            before: o.before.map(BesideDto::of),
            offered,
        }
    }
}

impl Data {
    /// Where something of `length` minutes fits on the `days` days from `start` on. `window` is
    /// `morning`, `afternoon`, `evening` or `wholeDay`.
    pub fn free_times(
        &self,
        start: NaiveDate,
        days: u32,
        window: &str,
        length: u32,
        now: NaiveDateTime,
    ) -> Result<Vec<FreeTimeDto>, String> {
        let window = Window::ALL
            .into_iter()
            .find(|w| crate::window_name(*w) == window)
            .ok_or_else(|| format!("unknown time of day {window}"))?;
        let st = self.state();
        let rounds = st.rounds()?;
        Ok(start
            .iter_days()
            .take(days as usize)
            .flat_map(|day| {
                openings(day, now, window, length, &st.occurrences)
                    .into_iter()
                    .map(move |o| (day, o))
            })
            .map(|(day, o)| {
                let offered = State::offered(&rounds, day, o.from, o.until);
                FreeTimeDto::of(day, o, whole_day_titles(day, &st.occurrences), offered)
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_times_keep_their_shape() {
        // the example has "Projekt-Sync" at ten today
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let data = Data::example(today);
        let early = today.and_hms_opt(6, 0, 0).unwrap();
        let ask = |window: &str| data.free_times(today, 2, window, 60, early);
        let json = serde_json::to_value(ask("morning").unwrap()).unwrap();
        assert_eq!(json[0]["date"], "2026-12-16");
        assert_eq!(json[0]["from"], 480);
        assert_eq!(json[0]["until"], 600);
        assert_eq!(json[0]["allDay"], false);
        assert_eq!(json[0]["before"]["title"], "Projekt-Sync");
        assert_eq!(json[0]["before"]["at"], 600);
        assert!(json[0]["after"].is_null());
        assert!(json[0]["wholeDay"].is_array());
        assert!(ask("night").is_err());
    }
}
