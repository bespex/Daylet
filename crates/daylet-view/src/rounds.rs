//! Rounds (*Andere fragen*) for the frontends. They stay on this device: the other side answers in
//! a chat, so there is nothing to sync, and names of others do not leave it.

use chrono::{NaiveDate, NaiveDateTime};
use daylet_core::round::{Answer, Round};
use daylet_store::fresh_id;
use serde::{Deserialize, Serialize};

use crate::edit::DraftDto;
use crate::{Data, State};

/// Where the rounds are kept among the settings of this device.
const KEY: &str = "device.rounds";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerDto {
    pub name: String,
    pub suits: Vec<usize>,
}

/// A round as it is kept and handed over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundDto {
    #[serde(default)]
    pub id: String,
    pub title: String,
    pub offers: Vec<DraftDto>,
    #[serde(default)]
    pub answers: Vec<AnswerDto>,
    /// The offers that suit most; worked out here, not read.
    #[serde(default)]
    pub best: Vec<usize>,
    /// Every time offered is over; worked out here, not read.
    #[serde(default)]
    pub over: bool,
}

impl RoundDto {
    fn round(&self) -> Result<Round, String> {
        Ok(Round {
            id: self.id.clone(),
            title: self.title.clone(),
            offers: self
                .offers
                .iter()
                .map(DraftDto::draft)
                .collect::<Result<_, _>>()?,
            answers: self
                .answers
                .iter()
                .map(|a| Answer {
                    name: a.name.clone(),
                    suits: a.suits.clone(),
                })
                .collect(),
        })
    }

    fn of(r: &Round, now: NaiveDateTime) -> Self {
        RoundDto {
            id: r.id.clone(),
            title: r.title.clone(),
            offers: r.offers.iter().map(|o| DraftDto::of(*o)).collect(),
            answers: r
                .answers
                .iter()
                .map(|a| AnswerDto {
                    name: a.name.clone(),
                    suits: a.suits.clone(),
                })
                .collect(),
            best: r.best(),
            over: r.offers.iter().all(|o| {
                if o.all_day {
                    o.last < now.date()
                } else {
                    o.last.and_time(o.until) <= now
                }
            }),
        }
    }
}

impl State {
    pub(crate) fn rounds(&self) -> Result<Vec<Round>, String> {
        let kept = match &self.store {
            Some(store) => store.meta(KEY)?,
            None => None,
        };
        let Some(kept) = kept else {
            return Ok(Vec::new());
        };
        let all: Vec<RoundDto> = serde_json::from_str(&kept).map_err(|e| e.to_string())?;
        all.iter().map(RoundDto::round).collect()
    }

    fn keep_rounds(&self, rounds: &[Round], now: NaiveDateTime) -> Result<(), String> {
        let Some(store) = &self.store else {
            return Err("without stored data nothing is kept".into());
        };
        let all: Vec<RoundDto> = rounds.iter().map(|r| RoundDto::of(r, now)).collect();
        let text = serde_json::to_string(&all).map_err(|e| e.to_string())?;
        Ok(store.set_meta(KEY, &text)?)
    }

    /// The title of the round that offers a time on `day` between these minutes.
    pub(crate) fn offered(
        rounds: &[Round],
        day: NaiveDate,
        from: u32,
        until: u32,
    ) -> Option<String> {
        rounds
            .iter()
            .find(|r| r.touches(day, from, until))
            .map(|r| r.title.clone())
    }
}

impl Data {
    /// The open rounds, the oldest first.
    pub fn rounds(&self, now: NaiveDateTime) -> Result<Vec<RoundDto>, String> {
        let rounds = self.state().rounds()?;
        Ok(rounds.iter().map(|r| RoundDto::of(r, now)).collect())
    }

    /// Keep a round: a new one without an id gets one, a known one is replaced, one that was ended
    /// comes back. Returns it as it is kept.
    pub fn put_round(&self, round: &RoundDto, now: NaiveDateTime) -> Result<RoundDto, String> {
        let mut round = round.round()?;
        if round.offers.is_empty() {
            return Err("a round without times".into());
        }
        if round.id.is_empty() {
            round.id = fresh_id("r");
        }
        let st = self.state();
        let mut rounds = st.rounds()?;
        match rounds.iter_mut().find(|r| r.id == round.id) {
            Some(known) => *known = round.clone(),
            None => rounds.push(round.clone()),
        }
        st.keep_rounds(&rounds, now)?;
        Ok(RoundDto::of(&round, now))
    }

    /// Enter who can when; `suits` are indices into the offers.
    pub fn answer_round(
        &self,
        id: &str,
        name: &str,
        suits: &[usize],
        now: NaiveDateTime,
    ) -> Result<(), String> {
        let st = self.state();
        let mut rounds = st.rounds()?;
        rounds
            .iter_mut()
            .find(|r| r.id == id)
            .ok_or_else(|| format!("unknown round {id}"))?
            .answer(name, suits);
        st.keep_rounds(&rounds, now)
    }

    /// The round is over; its other times are free again.
    pub fn end_round(&self, id: &str, now: NaiveDateTime) -> Result<(), String> {
        let st = self.state();
        let mut rounds = st.rounds()?;
        rounds.retain(|r| r.id != id);
        st.keep_rounds(&rounds, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Events;

    fn offer(date: &str, from: &str, until: &str) -> DraftDto {
        DraftDto {
            first: date.into(),
            last: date.into(),
            from: from.into(),
            until: until.into(),
            all_day: false,
            minutes: 0,
        }
    }

    #[test]
    fn a_round_from_asking_to_its_end() {
        let dir = tempfile::tempdir().unwrap();
        let today = NaiveDate::from_ymd_opt(2027, 1, 2).unwrap();
        let now = today.and_hms_opt(10, 0, 0).unwrap();
        let open = || Data::open(dir.path(), today, Events::Phone).unwrap();
        let data = open();
        let asked: RoundDto = serde_json::from_value(serde_json::json!({
            "title": "Spieleabend",
            "offers": [offer("2027-01-04", "18:00", "21:00"), offer("2027-01-07", "19:00", "22:00")],
        }))
        .unwrap();
        let kept = data.put_round(&asked, now).unwrap();
        assert!(!kept.id.is_empty());
        assert_eq!(kept.offers[0].minutes, 180);
        data.answer_round(&kept.id, "Mira", &[1], now).unwrap();

        // still there after a restart
        let data = open();
        let json = serde_json::to_value(data.rounds(now).unwrap()).unwrap();
        assert_eq!(json[0]["title"], "Spieleabend");
        assert_eq!(json[0]["answers"][0]["name"], "Mira");
        assert_eq!(json[0]["best"][0], 1);
        assert_eq!(json[0]["over"], false);
        assert_eq!(json[0]["offers"][0]["allDay"], false);

        // the times offered are marked where free time is looked for
        let free = data.free_times(today, 7, "evening", 60, now).unwrap();
        let on = |d: &str| {
            free.iter()
                .find(|f| f.date == d)
                .and_then(|f| f.offered.clone())
        };
        assert_eq!(on("2027-01-04").as_deref(), Some("Spieleabend"));
        assert_eq!(on("2027-01-05"), None);

        let answered = data.rounds(now).unwrap().remove(0);
        data.end_round(&kept.id, now).unwrap();
        assert!(data.rounds(now).unwrap().is_empty());
        // the undo brings it back with its answers
        data.put_round(&answered, now).unwrap();
        let later = now + chrono::TimeDelta::days(30);
        let back = data.rounds(later).unwrap();
        assert_eq!(back[0].answers.len(), 1);
        assert!(back[0].over);
        assert!(data.answer_round("nobody", "Tom", &[0], now).is_err());
    }
}
