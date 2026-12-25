//! The chip on an event for the frontends (`app-beschreibung.md` §3): what it says, what it asks and
//! what it offers. The rules are in `daylet_core::chip`.

use chrono::{NaiveDate, NaiveDateTime};
use daylet_core::chip::during;
use daylet_core::contact::{Contact, contacts_of};
use daylet_core::follow::Later;
use daylet_core::{
    About, Absence, AheadGroup, Chip, ChipAction, DetailsMap, Occurrence, OccurrenceKey, Reason,
    Said, accept, chip,
};
use daylet_store::{Kind, Record, dismissed_id};
use serde::{Deserialize, Serialize};

use crate::absence::SpanDto;
use crate::{Data, SlotDto, State, TypePrepDto, calendar_of};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChipDto {
    /// The event: with `calendar` and `slot` what it takes to open its sheet.
    pub uid: String,
    pub date: String,
    pub title: String,
    pub calendar: Option<String>,
    pub slot: Option<SlotDto>,
    /// Daylet asks; else it is settled and offers what goes with the event.
    pub open: bool,
    /// The type it was recognised as; `null` if only free and away are asked.
    pub type_name: Option<String>,
    pub reason: Option<ReasonDto>,
    /// Free and away, if they belong to it.
    pub span: Option<SpanDto>,
    /// The type's preparations to choose from, while it asks.
    pub preparations: Vec<TypePrepDto>,
    /// `during`, `resting`, `route`, `celebrate`, `follow`.
    pub actions: Vec<&'static str>,
    /// What else is on in its time, for `during`.
    pub during: Vec<DuringDto>,
    /// May be empty.
    pub place: String,
    /// The days for the same event again, for `follow`.
    pub later: Vec<AgainDto>,
}

#[derive(Debug, Serialize)]
pub struct AgainDto {
    /// `fourWeeks`, `threeMonths`, `sixMonths`, `oneYear`.
    pub step: &'static str,
    pub date: String,
}

fn later_name(later: Later) -> &'static str {
    match later {
        Later::FourWeeks => "fourWeeks",
        Later::ThreeMonths => "threeMonths",
        Later::SixMonths => "sixMonths",
        Later::OneYear => "oneYear",
    }
}

#[derive(Debug, Serialize)]
pub struct DuringDto {
    pub uid: String,
    pub date: String,
    pub title: String,
    pub calendar: Option<String>,
    pub slot: Option<SlotDto>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ReasonDto {
    Contacts,
    Calendar { calendar: String },
    Keyword { word: String },
}

impl ReasonDto {
    fn of(reason: &Reason) -> Self {
        match reason {
            Reason::Contacts => Self::Contacts,
            Reason::Calendar(c) => Self::Calendar {
                calendar: c.clone(),
            },
            Reason::Keyword(k) => Self::Keyword { word: k.clone() },
        }
    }
}

/// Somebody in the address book, as the device hands them over.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct PersonDto {
    /// As of their birthday.
    pub uid: String,
    pub name: String,
    pub organization: String,
    pub addresses: Vec<String>,
    pub phones: Vec<String>,
    pub emails: Vec<String>,
}

/// Whom one can call or write to about an event: every number and address that fits.
#[derive(Debug, Default, Serialize)]
pub struct ReachDto {
    pub calls: Vec<WayDto>,
    pub mails: Vec<WayDto>,
}

#[derive(Debug, Serialize)]
pub struct WayDto {
    pub name: String,
    /// The number or the address.
    pub to: String,
}

/// The answer to an open chip, all at once.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ChipAnswer {
    /// The recognised type fits.
    pub fits: bool,
    pub free: bool,
    pub away: bool,
    /// The preparations taken over, as indices into those offered.
    #[serde(default)]
    pub chosen: Vec<usize>,
}

/// How it was before the last answer, for *Rückgängig*.
pub(crate) struct Before {
    key: OccurrenceKey,
    answer: Option<Absence>,
    fits: Option<bool>,
    /// The preparations that came with the answer.
    added: Vec<String>,
}

fn action_name(action: ChipAction) -> &'static str {
    match action {
        ChipAction::During => "during",
        ChipAction::Resting => "resting",
        ChipAction::Route => "route",
        ChipAction::Celebrate => "celebrate",
        ChipAction::Follow => "follow",
    }
}

impl State {
    fn chip_of(&self, o: &Occurrence, today: NaiveDate, details: &DetailsMap) -> Option<Chip<'_>> {
        let its = details.get(&(o.key.clone(), o.when));
        let about = About {
            place: its.map_or("", |d| &d.place),
            declined: its.is_some_and(|d| d.declined),
            series: its.is_some_and(|d| d.series),
            prepared: self.preparations.iter().any(|p| p.occurrence == o.key),
        };
        let said = Said {
            types: &self.types,
            answers: &self.answers,
            fits: &self.fits,
        };
        chip(o, about, today, &said)
    }

    /// The chip of one occurrence, if it gets one.
    pub(crate) fn chip(
        &self,
        key: &OccurrenceKey,
        today: NaiveDate,
        details: &DetailsMap,
    ) -> Option<ChipDto> {
        let o = self.occurrences.iter().find(|o| &o.key == key)?;
        let c = self.chip_of(o, today, details)?;
        let lists = c.actions.contains(&ChipAction::During);
        Some(ChipDto {
            uid: o.key.uid.clone(),
            date: o.key.day.to_string(),
            title: o.title.clone(),
            calendar: calendar_of(&o.origin),
            slot: SlotDto::of(o.when),
            open: c.is_open(),
            type_name: c.kind.as_ref().map(|(t, _)| t.name.clone()),
            reason: c.kind.as_ref().map(|(_, r)| ReasonDto::of(r)),
            span: c.places.then(|| self.span(o)),
            preparations: c.offers.iter().map(TypePrepDto::of).collect(),
            actions: c.actions.iter().map(|a| action_name(*a)).collect(),
            during: during(o, &self.occurrences, today)
                .into_iter()
                .filter(|_| lists)
                .map(|o| DuringDto {
                    uid: o.key.uid.clone(),
                    date: o.key.day.to_string(),
                    title: o.title.clone(),
                    calendar: calendar_of(&o.origin),
                    slot: SlotDto::of(o.when),
                })
                .collect(),
            later: Later::ALL
                .into_iter()
                .filter(|_| c.actions.contains(&ChipAction::Follow))
                .map(|l| AgainDto {
                    step: later_name(l),
                    date: l.after(o.day(), today).to_string(),
                })
                .collect(),
            place: details
                .get(&(o.key.clone(), o.when))
                .map(|d| d.place.clone())
                .unwrap_or_default(),
        })
    }

    /// Later events Daylet has a question about that is due by `day` join *Voraus*, even without a
    /// preparation: that is where it asks.
    pub(crate) fn join_questions(
        &self,
        ahead: &mut Vec<AheadGroup>,
        day: NaiveDate,
        today: NaiveDate,
        details: &DetailsMap,
    ) {
        if day < today {
            return;
        }
        for o in self.occurrences.iter().filter(|o| o.day() > day) {
            if ahead.iter().any(|g| g.occurrence == o.key) {
                continue;
            }
            let asks = self
                .chip_of(o, today, details)
                .is_some_and(|c| c.is_open() && c.is_due(o, day));
            if asks {
                ahead.push(AheadGroup {
                    occurrence: o.key.clone(),
                    title: o.title.clone(),
                    when: o.when,
                    away: daylet_core::absence::away_since(o, &self.occurrences).is_some(),
                    preparations: Vec::new(),
                });
            }
        }
        ahead.sort_by(|a, b| {
            (a.occurrence.day, a.when, &a.title).cmp(&(b.occurrence.day, b.when, &b.title))
        });
    }

    fn set_fits(&mut self, key: &OccurrenceKey, fits: Option<bool>) -> Result<(), String> {
        match fits {
            Some(fits) => {
                self.save(Record::Dismissed {
                    occurrence: key.clone(),
                    fits,
                })?;
                self.fits.insert(key.clone(), fits);
            }
            None => {
                self.forget(Kind::Dismissed, &dismissed_id(key))?;
                self.fits.remove(key);
            }
        }
        Ok(())
    }
}

impl Data {
    /// The chip of one event, for its sheet.
    pub fn chip(&self, key: &OccurrenceKey, now: NaiveDateTime) -> Option<ChipDto> {
        let st = self.state();
        let details = st.source.details();
        st.chip(key, now.date(), &details)
    }

    /// Whom one can call or write to about an event.
    pub fn reach(&self, key: &OccurrenceKey, people: Vec<PersonDto>) -> ReachDto {
        let st = self.state();
        let Some(o) = st.occurrences.iter().find(|o| &o.key == key) else {
            return ReachDto::default();
        };
        let details = st.source.details();
        let place = details
            .get(&(o.key.clone(), o.when))
            .map_or("", |d| &d.place);
        let contacts: Vec<Contact> = people
            .into_iter()
            .map(|p| Contact {
                uid: p.uid,
                name: p.name,
                organization: p.organization,
                addresses: p.addresses,
                phones: p.phones,
                emails: p.emails,
            })
            .collect();
        let found = contacts_of(o, place, &contacts);
        let ways = |of: fn(&Contact) -> &Vec<String>| {
            let each = |c: &Contact| -> Vec<WayDto> {
                let way = |to: &String| WayDto {
                    name: c.name.clone(),
                    to: to.trim().into(),
                };
                of(c).iter().map(way).collect()
            };
            found.iter().flat_map(each).collect()
        };
        ReachDto {
            calls: ways(|c| &c.phones),
            mails: ways(|c| &c.emails),
        }
    }

    /// Answers the chip of an event: whether the type fits, free and away, the preparations. It also
    /// takes back a type that was settled before. [`Data::undo_chip`] brings back what was.
    pub fn answer_chip(
        &self,
        key: &OccurrenceKey,
        answer: &ChipAnswer,
        now: NaiveDateTime,
    ) -> Result<(), String> {
        let mut st = self.state();
        let details = st.source.details();
        let o = st
            .occurrences
            .iter()
            .find(|o| &o.key == key)
            .ok_or("this event is no longer there")?;
        let c = st
            .chip_of(o, now.date(), &details)
            .ok_or("there is nothing to ask any more")?;
        let (typed, places) = (c.kind.is_some(), c.places);
        let mut new = if answer.fits {
            accept(key, c.offers, &answer.chosen)
        } else {
            Vec::new()
        };
        new.retain(|p| st.preparations.iter().all(|q| q.id != p.id));

        let before = Before {
            key: key.clone(),
            answer: st.answers.get(key).copied(),
            fits: st.fits.get(key).copied(),
            added: new.iter().map(|p| p.id.clone()).collect(),
        };
        if typed {
            st.set_fits(key, Some(answer.fits))?;
        }
        for p in new {
            st.save(Record::Preparation(p.clone()))?;
            st.preparations.push(p);
        }
        st.before = Some(before);
        drop(st);
        if places {
            let absence = Absence {
                free: answer.free,
                away: answer.away,
            };
            self.answer(key, Some(absence), None)?;
        }
        Ok(())
    }

    /// *Rückgängig* for the last answer to a chip.
    pub fn undo_chip(&self) -> Result<(), String> {
        let mut st = self.state();
        let Some(before) = st.before.take() else {
            return Ok(());
        };
        st.take_out(|p| before.added.contains(&p.id))?;
        if st.fits.get(&before.key).copied() != before.fits {
            st.set_fits(&before.key, before.fits)?;
        }
        let changed = st.answers.get(&before.key).copied() != before.answer;
        drop(st);
        if changed {
            self.answer(&before.key, before.answer, None)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Events;
    use daylet_store::Store;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn now(day: u32) -> NaiveDateTime {
        d(day).and_hms_opt(12, 0, 0).unwrap()
    }

    fn data() -> Data {
        let data = Data::with_store(Store::in_memory().unwrap(), d(16), Events::Phone).unwrap();
        data.set_phone(
            r#"{"from": "2026-12-01", "to": "2027-01-31",
            "calendars": [{"address": "p", "name": "Privat"}],
            "events": [
              {"uid": "trip", "calendar": "p", "title": "Reise nach Hamburg", "date": "2026-12-28",
                "allDay": true, "endDate": "2026-12-30"},
              {"uid": "hair", "calendar": "p", "title": "Friseur", "date": "2026-12-29",
                "start": "09:00", "end": "10:00"}]}"#,
        )
        .unwrap();
        data
    }

    fn trip() -> OccurrenceKey {
        OccurrenceKey::new("trip", d(28))
    }

    fn json(data: &Data, day: u32) -> serde_json::Value {
        serde_json::to_value(data.day(d(day), now(16))).unwrap()
    }

    #[test]
    fn the_question_stands_at_the_event_under_voraus() {
        let data = data();
        let day = json(&data, 16);
        let g = &day["ahead"][0];
        assert_eq!((&g["uid"], &g["open"]), (&"trip".into(), &0.into()));
        let c = &g["chip"];
        assert_eq!(
            (&c["open"], &c["typeName"]),
            (&true.into(), &"Reise".into())
        );
        assert_eq!(c["reason"]["word"], "Reise");
        assert_eq!(c["span"]["answered"], false);
        assert_eq!(c["preparations"][0]["title"], "Tickets prüfen");
        // on its own days it stands at the event itself, and nobody asks on a day gone by
        assert_eq!(json(&data, 29)["agenda"][0]["chip"]["uid"], "trip");
        assert!(json(&data, 29)["agenda"][1]["chip"].is_null());
        assert_eq!(json(&data, 15)["ahead"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn one_answer_settles_all_and_can_be_taken_back() {
        let data = data();
        let answer = ChipAnswer {
            fits: true,
            free: false,
            away: true,
            chosen: vec![1],
        };
        data.answer_chip(&trip(), &answer, now(16)).unwrap();
        let c = serde_json::to_value(data.chip(&trip(), now(16))).unwrap();
        assert_eq!(
            (&c["open"], &c["span"]["away"]),
            (&false.into(), &true.into())
        );
        assert_eq!(c["actions"], serde_json::json!(["during"]));
        assert_eq!(c["during"][0]["title"], "Friseur");
        assert_eq!(data.event_preparations(&trip()).len(), 1);
        // settled: it waits for its day
        assert!(data.day(d(16), now(16)).ahead.is_empty());
        // without preparations the type stays settled
        let id = data.event_preparations(&trip())[0].id.clone();
        data.remove_preparation(&id).unwrap();
        assert!(!data.chip(&trip(), now(16)).unwrap().open);
        data.restore_removed().unwrap();

        data.undo_chip().unwrap();
        assert!(data.event_preparations(&trip()).is_empty());
        let c = data.chip(&trip(), now(16)).unwrap();
        assert!(c.open && !c.span.unwrap().answered);
        assert_eq!(c.preparations.len(), 2);
    }

    #[test]
    fn what_does_not_fit_is_not_asked_again() {
        let data = data();
        data.answer_chip(&trip(), &ChipAnswer::default(), now(16))
            .unwrap();
        assert!(data.chip(&trip(), now(16)).is_none());
        assert!(data.day(d(16), now(16)).ahead.is_empty());
        assert!(
            data.answer_chip(&trip(), &ChipAnswer::default(), now(16))
                .is_err()
        );
        data.undo_chip().unwrap();
        assert!(data.chip(&trip(), now(16)).unwrap().open);
        // nothing left to take back
        data.undo_chip().unwrap();
        assert!(data.chip(&trip(), now(16)).unwrap().open);
    }
}
