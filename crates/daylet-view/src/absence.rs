//! Free and away for the frontends: the question about an entry, the answer, the calendars that rest.
//! The rules are in `daylet_core::absence`.

use chrono::{NaiveDate, NaiveDateTime};
use daylet_core::absence::{can_answer, mark};
use daylet_core::{Absence, DetailsMap, Occurrence, OccurrenceKey, question, spans};
use daylet_store::{Kind, Record, Settings, dismissed_id};
use serde::Serialize;

use crate::{Data, State};

/// An entry the user can place: are they free, are they away?
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SpanDto {
    pub uid: String,
    /// Its first and its last day.
    pub date: String,
    pub until: String,
    pub title: String,
    /// The user has answered; then `free` and `away` count, also if both are false.
    pub answered: bool,
    pub free: bool,
    pub away: bool,
}

impl State {
    fn span(&self, o: &Occurrence) -> SpanDto {
        let answer = self.answers.get(&o.key);
        let a = answer.copied().unwrap_or_default();
        SpanDto {
            uid: o.key.uid.clone(),
            date: o.day().to_string(),
            until: o.last_day().to_string(),
            title: o.title.clone(),
            answered: answer.is_some(),
            free: a.free,
            away: a.away,
        }
    }

    /// Puts the answers and the resting calendars on the occurrences.
    pub(crate) fn mark(&mut self) {
        let resting = self.resting();
        mark(&mut self.occurrences, &self.answers, &resting);
    }

    /// An entry that now lasts longer keeps its answer as long. Never shorter: the other device may
    /// not have read the calendar yet, and the two would keep correcting each other through the
    /// sync. An answer that cannot be written is tried again with the next events.
    pub(crate) fn prolong_answers(&self) {
        let Some(store) = &self.store else { return };
        for o in &self.occurrences {
            if !self.answers.contains_key(&o.key) {
                continue;
            }
            if let Ok(Some(Record::Absence {
                occurrence,
                until,
                absence,
            })) = store.get(Kind::Absence, &dismissed_id(&o.key))
                && until < o.last_day()
            {
                let _ = self.save(Record::Absence {
                    occurrence,
                    until: o.last_day(),
                    absence,
                });
            }
        }
    }

    /// The entry to ask about, if any; not an invitation the user has declined.
    pub(crate) fn question(&self, now: NaiveDateTime, details: &DetailsMap) -> Option<SpanDto> {
        let open = self.occurrences.iter().filter(|o| {
            !details
                .get(&(o.key.clone(), o.when))
                .is_some_and(|d| d.declined)
        });
        question(now.date(), open, &self.answers).map(|o| self.span(o))
    }

    pub(crate) fn spans(&self, day: NaiveDate, today: NaiveDate) -> Vec<SpanDto> {
        spans(day, today, &self.occurrences, &self.answers)
            .into_iter()
            .map(|o| self.span(o))
            .collect()
    }
}

impl Data {
    /// What was said about one entry; `None` if the two questions make no sense for it.
    pub fn absence(&self, key: &OccurrenceKey) -> Option<SpanDto> {
        let st = self.state();
        st.occurrences
            .iter()
            .find(|o| &o.key == key && can_answer(o))
            .map(|o| st.span(o))
    }

    /// The answer for one entry, or (`None`) taken back, so Daylet asks again. `last` is its last
    /// day, for an event just written that has not been read yet.
    pub fn answer(
        &self,
        key: &OccurrenceKey,
        absence: Option<Absence>,
        last: Option<NaiveDate>,
    ) -> Result<(), String> {
        let mut st = self.state();
        match absence {
            Some(absence) => {
                let known = st.occurrences.iter().find(|o| &o.key == key);
                let until = known
                    .map(Occurrence::last_day)
                    .or(last)
                    .unwrap_or(key.day)
                    .max(key.day);
                st.save(Record::Absence {
                    occurrence: key.clone(),
                    until,
                    absence,
                })?;
                st.answers.insert(key.clone(), absence);
            }
            None => {
                st.forget(Kind::Absence, &dismissed_id(key))?;
                st.answers.remove(key);
            }
        }
        st.mark();
        Ok(())
    }

    /// Let a calendar rest while the user is free, or not (shared by both devices).
    pub fn pause_calendar(&self, address: &str, paused: bool) -> Result<(), String> {
        let mut st = self.state();
        let mut list = st.settings.paused.clone();
        list.retain(|a| !crate::choice::same(a, address));
        if paused {
            list.push(address.to_string());
        }
        let settings = Settings {
            paused: list,
            ..st.settings.clone()
        };
        st.save(Record::Settings(settings.clone()))?;
        st.settings = settings;
        st.mark();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Events, source::SourceData};
    use daylet_store::Store;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn data(last: &str) -> Data {
        let data = Data::with_store(Store::in_memory().unwrap(), d(16), Events::Phone).unwrap();
        data.set_phone(&phone(last)).unwrap();
        data
    }

    fn phone(last: &str) -> String {
        format!(
            r#"{{"from": "2026-12-01", "to": "2027-01-31",
            "calendars": [{{"address": "p", "name": "Privat"}}, {{"address": "b", "name": "Büro"}}],
            "events": [
              {{"uid": "tirol", "calendar": "p", "title": "Urlaub Tirol", "date": "2026-12-21",
                "allDay": true, "endDate": "{last}"}},
              {{"uid": "jour", "calendar": "b", "title": "Jour fixe", "date": "2026-12-22",
                "start": "09:00", "end": "10:00"}}]}}"#
        )
    }

    #[test]
    fn asked_answered_and_taken_back() {
        let _: SourceData = serde_json::from_str(&phone("2026-12-29")).unwrap();
        let data = data("2026-12-29");
        let now = d(16).and_hms_opt(12, 0, 0).unwrap();
        let key = OccurrenceKey::new("tirol", d(21));
        let json = |day| serde_json::to_value(data.day(day, now)).unwrap();

        assert_eq!(json(d(16))["question"]["until"], "2026-12-29");
        assert_eq!(json(d(22))["spans"][0]["answered"], false);
        assert_eq!(json(d(22))["week"][1]["free"], false);

        data.pause_calendar("b", true).unwrap();
        let both = Absence {
            free: true,
            away: true,
        };
        data.answer(&key, Some(both), None).unwrap();
        let day = json(d(22));
        assert!(day["question"].is_null());
        assert_eq!(day["sun"]["phrase"]["kind"], "wholeDay");
        // the holiday stands on its second day, under the day it began
        assert_eq!(day["agenda"][0]["title"], "Urlaub Tirol");
        assert_eq!(day["agenda"][0]["date"], "2026-12-21");
        assert_eq!(day["agenda"][0]["later"]["date"], "2026-12-29");
        assert_eq!(day["agenda"][1]["paused"], true);
        // a day off is a day to put something on; what rests does not take its morning
        assert_eq!(day["week"][1]["free"], true);
        assert_eq!(day["week"][1]["fits"]["morning"], true);
        assert_eq!(day["week"][1]["fits"]["wholeDay"], true);
        // the bracket begins on the Monday and goes on in the next week
        assert_eq!(day["week"][0]["freeBegins"], true);
        assert_eq!(day["week"][6]["freeEnds"], false);
        assert_eq!(json(d(29))["week"][0]["freeBegins"], false);
        assert_eq!(json(d(29))["week"][1]["freeEnds"], true);
        assert_eq!(json(d(29))["week"][2]["free"], false);

        data.answer(&key, None, None).unwrap();
        assert_eq!(json(d(16))["question"]["uid"], "tirol");
        assert_eq!(json(d(22))["agenda"][1]["paused"], false);
    }

    #[test]
    fn the_answer_outlives_a_restart_and_lasts_as_long_as_the_entry() {
        let dir = tempfile::tempdir().unwrap();
        let open = |day| Data::open(dir.path(), d(day), Events::Phone).unwrap();
        let key = OccurrenceKey::new("tirol", d(21));
        let first = open(16);
        first.set_phone(&phone("2026-12-23")).unwrap();
        first.answer(&key, Some(Absence::default()), None).unwrap();
        first.set_phone(&phone("2026-12-29")).unwrap();
        drop(first);
        let later = open(28);
        later.set_phone(&phone("2026-12-29")).unwrap();
        assert!(later.absence(&key).unwrap().answered);
        // an ordinary event is not asked about
        assert!(later.absence(&OccurrenceKey::new("jour", d(22))).is_none());
    }

    #[test]
    fn a_timed_event_keeps_its_own_start_on_every_day() {
        let data = data("2026-12-29");
        let events = |start: &str| {
            format!(
                r#"{{"from": "2026-12-01", "to": "2027-01-31",
                "calendars": [{{"address": "p", "name": "Privat"}}],
                "events": [{{"uid": "hut", "calendar": "p", "title": "Hütte", "date": "2026-12-21",
                  "start": "{start}", "end": "14:00", "endDate": "2026-12-23"}}]}}"#
            )
        };
        let now = d(16).and_hms_opt(12, 0, 0).unwrap();
        for start in ["18:00", "00:00"] {
            data.set_phone(&events(start)).unwrap();
            for (i, slot) in [(0, Some(start)), (1, None), (2, Some("00:00"))] {
                let json = serde_json::to_value(data.day(d(21 + i), now)).unwrap();
                let entry = json["week"][i as usize]["entries"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|e| e["kind"] == "event")
                    .unwrap();
                for e in [entry, &json["agenda"][0]] {
                    assert_eq!(e["date"], "2026-12-21");
                    assert_eq!(e["own"]["start"], start);
                    assert_eq!(e["slot"]["start"].as_str(), slot);
                }
            }
        }
    }

    #[test]
    fn the_answer_moves_with_the_event() {
        let data = data("2026-12-29");
        let (from, to) = (
            OccurrenceKey::new("tirol", d(20)),
            OccurrenceKey::new("tirol", d(21)),
        );
        let free = Absence {
            free: true,
            away: false,
        };
        data.answer(&from, Some(free), Some(d(28))).unwrap();
        data.move_event(&from, &to).unwrap();
        assert!(data.absence(&to).unwrap().free);
    }
}
