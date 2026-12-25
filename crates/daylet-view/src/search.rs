//! The search ([`daylet_core::search`]) for the frontends: events, preparations and the own types.
//!
//! The day needs only the weeks around it. For the search the device reads two years back and one
//! ahead when it opens ([`range`], [`Data::set_wide`]); until then, or if that fails, it looks
//! through what the day knows.

use std::collections::HashSet;

use chrono::{Days, NaiveDate, NaiveDateTime};
use daylet_core::search::{Entry, Hit, Query, search};
use serde::Serialize;

use crate::source::SourceData;
use crate::{Data, Events, SlotDto, State, calendar_of};

const BACK: Days = Days::new(730);
const AHEAD: Days = Days::new(365);

/// The days the search goes over.
pub fn range(today: NaiveDate) -> (NaiveDate, NaiveDate) {
    (
        today.checked_sub_days(BACK).unwrap_or(today),
        today.checked_add_days(AHEAD).unwrap_or(today),
    )
}

/// What was read for the search.
pub(crate) struct Wide {
    from: NaiveDate,
    to: NaiveDate,
    source: SourceData,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundDto {
    pub coming: Vec<HitDto>,
    pub past: Vec<HitDto>,
    pub types: Vec<TypeHitDto>,
    /// Not all hits are listed.
    pub more: bool,
    /// The days that were searched; `null` for the example.
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HitDto {
    pub uid: String,
    pub date: String,
    /// The day to open: today for one that is going on.
    pub show: String,
    pub title: String,
    pub calendar: Option<String>,
    pub slot: Option<SlotDto>,
    /// The last day, if it runs over several.
    pub until: Option<String>,
    pub place: String,
    /// The preparation that was found.
    pub preparation: Option<String>,
    /// A series: when it was on last.
    pub last: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TypeHitDto {
    pub id: String,
    pub name: String,
    pub preparations: Vec<String>,
}

impl HitDto {
    fn of(hit: Hit, today: NaiveDate) -> Self {
        let o = hit.entry.occurrence;
        let show = if o.covers(today) { today } else { o.day() };
        Self {
            until: (o.last_day() > o.day()).then(|| o.last_day().to_string()),
            slot: SlotDto::of(o.when),
            calendar: calendar_of(&o.origin),
            date: o.key.day.to_string(),
            show: show.to_string(),
            uid: o.key.uid,
            title: o.title,
            place: hit.entry.place,
            preparation: hit.preparation,
            last: hit.last.map(|d| d.to_string()),
        }
    }
}

impl State {
    /// All events there are to look through. Near today what the day shows counts: it is newer.
    fn entries(&self) -> Vec<Entry> {
        let details = self.source.details();
        let mut entries: Vec<Entry> = self
            .occurrences
            .iter()
            .map(|o| Entry {
                place: details
                    .get(&(o.key.clone(), o.when))
                    .map(|d| d.place.clone())
                    .unwrap_or_default(),
                occurrence: o.clone(),
            })
            .collect();
        let Some(wide) = &self.wide else {
            return entries;
        };
        let near = self.source.from.zip(self.source.to);
        let known: HashSet<_> = entries.iter().map(|e| e.occurrence.key.clone()).collect();
        let details = wide.source.details();
        entries.extend(
            wide.source
                .occurrences(&self.counting(), self.settings.hide_birthdays)
                .into_iter()
                .filter(|o| !near.is_some_and(|(from, to)| (from..=to).contains(&o.day())))
                .filter(|o| !known.contains(&o.key))
                .map(|o| Entry {
                    place: details
                        .get(&(o.key.clone(), o.when))
                        .map(|d| d.place.clone())
                        .unwrap_or_default(),
                    occurrence: o,
                }),
        );
        entries
    }
}

impl Data {
    /// The events of the days of [`range`], read when the search opens; `None` lets them go. The
    /// birthdays are the ones the day knows.
    pub fn set_wide(&self, source: Option<SourceData>) {
        let mut st = self.state();
        st.wide = source
            .and_then(|s| Some((s.from?, s.to?, s)))
            .filter(|_| st.events != Events::Example)
            .map(|(from, to, mut source)| {
                source.birthdays = st.source.birthdays.clone();
                source.objects = Vec::new();
                Wide { from, to, source }
            });
    }

    /// Like [`Data::set_wide`], as the phone hands its events over (JSON of [`SourceData`]).
    pub fn set_wide_phone(&self, json: Option<&str>) -> Result<(), String> {
        let source = json.map(serde_json::from_str).transpose();
        self.set_wide(source.map_err(|e| e.to_string())?);
        Ok(())
    }

    /// What fits `typed`; nothing for less than two letters.
    pub fn search(&self, typed: &str, now: NaiveDateTime) -> Option<FoundDto> {
        let query = Query::new(typed)?;
        let st = self.state();
        let found = search(&query, &st.entries(), &st.preparations, now);
        let mut types: Vec<_> = st
            .types
            .iter()
            .filter_map(|t| {
                let mut texts = vec![t.name.as_str()];
                texts.extend(t.preparations.iter().map(|p| p.title.as_str()));
                query.fits(&texts).map(|fit| (fit, t))
            })
            .collect();
        let best = types.iter().map(|(f, _)| *f).min();
        types.retain(|(f, _)| Some(*f) == best);
        let list = |hits: Vec<Hit>| {
            let dto = |h| HitDto::of(h, now.date());
            hits.into_iter().map(dto).collect()
        };
        let near = |of: fn(&SourceData) -> Option<NaiveDate>| of(&st.source);
        Some(FoundDto {
            coming: list(found.coming),
            past: list(found.past),
            types: types
                .into_iter()
                .map(|(_, t)| TypeHitDto {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    preparations: t.preparations.iter().map(|p| p.title.clone()).collect(),
                })
                .collect(),
            more: found.more,
            from: st
                .wide
                .as_ref()
                .map(|w| w.from)
                .into_iter()
                .chain(near(|s| s.from))
                .min()
                .map(|d| d.to_string()),
            to: st
                .wide
                .as_ref()
                .map(|w| w.to)
                .into_iter()
                .chain(near(|s| s.to))
                .max()
                .map(|d| d.to_string()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daylet_store::Store;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn source(from: &str, to: &str, events: &[(&str, &str, &str)]) -> String {
        let events: Vec<_> = events
            .iter()
            .map(|(uid, date, title)| {
                serde_json::json!({
                    "uid": uid, "calendar": "c", "title": title, "date": date,
                    "start": "09:00", "end": "10:00", "place": "Marktplatz 1",
                })
            })
            .collect();
        serde_json::json!({
            "from": from, "to": to, "events": events,
            "calendars": [{ "address": "c", "name": "Privat" }],
            "birthdays": [{ "uid": "lea", "name": "Lea", "date": "--03-04" }],
        })
        .to_string()
    }

    fn phone() -> Data {
        let today = day("2026-12-25");
        let store = Store::in_memory().unwrap();
        let data = Data::with_store(store, today, Events::Phone).unwrap();
        data.set_phone(&source(
            "2026-12-11",
            "2027-04-24",
            &[("a", "2027-01-12", "Zahnarzt")],
        ))
        .unwrap();
        data
    }

    fn dates(hits: &[HitDto]) -> Vec<&str> {
        hits.iter().map(|h| h.date.as_str()).collect()
    }

    #[test]
    fn the_years_around_are_searched_once_they_were_read() {
        let data = phone();
        let now = day("2026-12-25").and_hms_opt(12, 0, 0).unwrap();
        let near = data.search("zahn", now).unwrap();
        assert_eq!(dates(&near.coming), ["2027-01-12"]);
        assert!(near.past.is_empty());
        assert_eq!(near.from.as_deref(), Some("2026-12-11"));

        // near today the newer reading counts: the event of the 12th has moved there since
        let wide = source(
            "2024-12-25",
            "2027-12-25",
            &[
                ("old", "2025-02-03", "Zahnarzt"),
                ("a", "2027-01-05", "Zahnarzt"),
                ("a", "2027-01-12", "Zahnarzt"),
                ("late", "2027-11-02", "Zahnarzt"),
            ],
        );
        data.set_wide_phone(Some(&wide)).unwrap();
        let all = data.search("zahn", now).unwrap();
        assert_eq!(dates(&all.coming), ["2027-01-12", "2027-11-02"]);
        assert_eq!(dates(&all.past), ["2025-02-03"]);
        assert_eq!(all.past[0].place, "Marktplatz 1");
        assert_eq!(all.from.as_deref(), Some("2024-12-25"));

        // a birthday is a series: the next one, and when it was last
        let lea = data.search("lea", now).unwrap();
        assert_eq!(dates(&lea.coming), ["2027-03-04"]);
        assert_eq!(lea.coming[0].last.as_deref(), Some("2026-03-04"));

        data.set_wide_phone(None).unwrap();
        assert!(data.search("zahn", now).unwrap().past.is_empty());
    }

    #[test]
    fn types_are_found_by_name_and_preparation() {
        let data = Data::example(day("2026-12-25"));
        let now = day("2026-12-25").and_hms_opt(12, 0, 0).unwrap();
        let names = |typed: &str| -> Vec<String> {
            let found = data.search(typed, now).unwrap();
            found.types.into_iter().map(|t| t.name).collect()
        };
        assert_eq!(names("reise"), ["Reise"]);
        assert_eq!(names("koffer"), ["Reise"]);
        assert!(data.search("k", now).is_none());
    }

    #[test]
    fn the_json_keeps_its_shape() {
        let data = phone();
        let now = day("2026-12-25").and_hms_opt(12, 0, 0).unwrap();
        let json = serde_json::to_value(data.search("zahnarzt", now)).unwrap();
        assert_eq!(
            json["coming"][0],
            serde_json::json!({
                "uid": "a", "date": "2027-01-12", "show": "2027-01-12",
                "title": "Zahnarzt", "calendar": "c",
                "slot": { "start": "09:00", "end": "10:00" }, "until": null,
                "place": "Marktplatz 1", "preparation": null, "last": null,
            })
        );
        assert_eq!(json["more"], false);
    }
}
