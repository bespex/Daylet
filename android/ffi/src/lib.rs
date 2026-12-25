//! The bridge from Daylet's view to the Android app (UniFFI). It only translates: the rules are in
//! `daylet-core`, the view and the example data in `daylet-view`, the stored data in `daylet-store`. The app gets the same JSON the
//! desktop's webview gets and reads it into its own classes (`Model.kt`), so both apps share one
//! description of a day.

uniffi::setup_scaffolding!();

use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::{Local, NaiveDateTime, Utc};
use daylet_view::chip::{ChipAnswer, PersonDto};
use daylet_view::dav::{self, Account};
use daylet_view::edit::{DraftDto, repeat_name, stand_in};
use daylet_view::pairing::{NotPaired, Pairing};
use daylet_view::people::name_offers;
use daylet_view::place::KnownPlaces;
use daylet_view::preps::{PreparationChange, parse_lead};
use daylet_view::problem::Problem;
use daylet_view::rounds::RoundDto;
use daylet_view::sync::Session;
use daylet_view::{Absence, Data, Events, TypeEdit, key, parse_date};

/// Something the app asked for could not be done (unknown id, empty title, a bad date).
#[derive(Debug, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum DayletError {
    #[error("{0}")]
    Invalid(String),
}

impl From<String> for DayletError {
    fn from(message: String) -> Self {
        Self::Invalid(message)
    }
}

type Result<T> = std::result::Result<T, DayletError>;

fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

fn json(value: &impl serde::Serialize) -> Result<String> {
    serde_json::to_string(value).map_err(|e| DayletError::Invalid(e.to_string()))
}

/// The time of an event being edited after one change, both as JSON
/// (`daylet_view::edit::DraftDto`, `ChangeDto`).
#[uniffi::export]
pub fn change_draft(draft: String, change: String) -> Result<String> {
    let bad = |e: serde_json::Error| DayletError::Invalid(e.to_string());
    let draft: DraftDto = serde_json::from_str(&draft).map_err(bad)?;
    json(&draft.change(&serde_json::from_str(&change).map_err(bad)?)?)
}

/// How a series repeats: `daily`, `weekly`, `monthly`, `yearly` or `other`.
#[uniffi::export]
pub fn series_repeat(rule: String) -> String {
    repeat_name(&rule).into()
}

/// Where an event with this title could be, as JSON (`daylet_view::place::PlacesDto`); `known` is
/// what the phone knows about places (`KnownPlaces`).
#[uniffi::export]
pub fn suggest_places(title: String, known: String) -> Result<String> {
    let known: KnownPlaces =
        serde_json::from_str(&known).map_err(|e| DayletError::Invalid(e.to_string()))?;
    json(&known.offers(&title))
}

/// Names that finish `text`, as JSON (list of `daylet_view::people::NameDto`); `contacts` are the
/// names in the phone's address book, `title` says whether the text is the title of an event.
#[uniffi::export]
pub fn suggest_names(text: String, contacts: Vec<String>, title: bool) -> Result<String> {
    json(&name_offers(&text, &contacts, title))
}

/// What stands in for the UID of an event that has none.
#[uniffi::export]
pub fn stand_in_uid(title: String, date: String, start: String) -> Result<String> {
    Ok(stand_in(&title, parse_date(&date)?, &start))
}

/// Daylet's data for the app's lifetime: the stored own data over the phone's events (or, without
/// storage, the example in memory).
#[derive(uniffi::Object)]
pub struct Daylet {
    data: Data,
    /// The account the sync talks to, opened once.
    session: Mutex<Option<Session>>,
}

/// Told after every change that is kept, so it can be sent. Called while the core is at work: only
/// note it, do not ask the core anything.
#[uniffi::export(callback_interface)]
pub trait ChangeListener: Send + Sync {
    fn changed(&self);
}

/// An account that answered, or why it did not.
#[derive(serde::Serialize)]
struct Checked {
    address: Option<String>,
    user: Option<String>,
    provider: Option<String>,
    problem: Option<Problem>,
}

/// What the desktop's code says, as JSON (`address`, `user`, `password`, `provider`); the error is
/// `foreign` for another code and `newer` for one of a newer Daylet.
#[uniffi::export]
pub fn read_pairing(text: String) -> Result<String> {
    match Pairing::read(&text) {
        Ok(p) => json(&p),
        Err(NotPaired::Foreign) => Err(DayletError::Invalid("foreign".into())),
        Err(NotPaired::Newer) => Err(DayletError::Invalid("newer".into())),
    }
}

/// Looks for the account at what was typed (an e-mail address, a domain, the server) and signs in;
/// JSON `address`, `user`, `provider`, or `problem`. Blocks on the network.
#[uniffi::export]
pub fn check_account(typed: String, user: String, password: String) -> Result<String> {
    let list = bespex_dav::providers::Providers::load(None).current();
    let provider = list.find(&typed);
    let user = match user.trim() {
        "" => provider
            .and_then(|p| p.user_for(&typed))
            .unwrap_or_else(|| typed.trim().to_string()),
        u => u.to_string(),
    };
    json(&match dav::check(&typed, provider, &user, &password) {
        Ok((account, _)) => Checked {
            address: Some(account.address),
            user: Some(account.user),
            provider: provider.map(|p| p.name.clone()),
            problem: None,
        },
        Err(e) => Checked {
            address: None,
            user: None,
            provider: None,
            problem: Some(e.into()),
        },
    })
}

#[derive(serde::Serialize)]
struct SyncAnswer {
    /// Something changed here: show it.
    changed: bool,
    waiting: usize,
    problem: Option<Problem>,
}

#[uniffi::export]
impl Daylet {
    /// The example data, placed around today, kept in memory only.
    #[uniffi::constructor]
    pub fn example() -> Arc<Self> {
        Arc::new(Self {
            data: Data::example(now().date()),
            session: Mutex::default(),
        })
    }

    /// Daylet's own data in the folder `dir` (the app's files); the events come from the phone
    /// ([`Daylet::set_phone`]).
    #[uniffi::constructor]
    pub fn open(dir: String) -> Result<Arc<Self>> {
        Ok(Arc::new(Self {
            data: Data::open(Path::new(&dir), now().date(), Events::Phone)?,
            session: Mutex::default(),
        }))
    }

    /// What the phone's calendars and contacts hold, read by the app (JSON of
    /// `daylet_view::source::SourceData`).
    pub fn set_phone(&self, json: String) -> Result<()> {
        self.data.set_phone(&json)?;
        self.data.tidy(now().date())?;
        Ok(())
    }

    /// Hear of every change from now on.
    pub fn on_change(&self, listener: Box<dyn ChangeListener>) {
        self.data.when_changed(move || listener.changed());
    }

    /// Before the first sync with an account.
    pub fn prepare_sync(&self) -> Result<()> {
        Ok(self.data.prepare_sync()?)
    }

    /// Bring Daylet's own data together with the lists in the account; JSON `changed`, `waiting`,
    /// `problem`. Blocks on the network; one at a time.
    pub fn sync(&self, address: String, user: String, password: String) -> Result<String> {
        let account = Account {
            address,
            contacts: None,
            user,
            password,
        };
        let mut session = self.session.lock().unwrap_or_else(|e| e.into_inner());
        let done = self.data.sync_account(
            &account,
            &mut session,
            Local::now().date_naive(),
            Utc::now(),
        );
        json(&match done {
            Ok(done) => SyncAnswer {
                changed: done.changed,
                waiting: done.waiting,
                problem: None,
            },
            // part of it may have come through
            Err(e) => SyncAnswer {
                changed: true,
                waiting: self.data.waiting(),
                problem: Some(e.into()),
            },
        })
    }

    /// Show the birthdays of the contacts or not.
    pub fn choose_birthdays(&self, shown: bool) -> Result<()> {
        Ok(self.data.choose_birthdays(shown)?)
    }

    /// The calendars and whether each counts, as JSON.
    pub fn calendars(&self) -> Result<String> {
        json(&self.data.calendars())
    }

    /// Let a calendar count or not.
    pub fn choose_calendar(&self, address: String, chosen: bool) -> Result<()> {
        Ok(self.data.choose_calendar(&address, chosen)?)
    }

    /// The view of a day (`YYYY-MM-DD`, or today) as JSON.
    pub fn day(&self, date: Option<String>) -> Result<String> {
        let now = now();
        let day = match date {
            Some(d) => parse_date(&d)?,
            None => now.date(),
        };
        json(&self.data.day(day, now))
    }

    /// Where something of `length` minutes fits on the `days` days from `start` on, as JSON
    /// (`daylet_view::free::FreeTimeDto`). `window`: `morning`, `afternoon`, `evening`, `wholeDay`.
    pub fn free_times(
        &self,
        start: String,
        days: u32,
        window: String,
        length: u32,
    ) -> Result<String> {
        let start = parse_date(&start)?;
        json(&self.data.free_times(start, days, &window, length, now())?)
    }

    /// The open rounds (*Andere fragen*), as JSON (`daylet_view::rounds::RoundDto`).
    pub fn rounds(&self) -> Result<String> {
        json(&self.data.rounds(now())?)
    }

    /// Keep a round, a new one without an id; returns it as it is kept.
    pub fn put_round(&self, round: String) -> Result<String> {
        let round: RoundDto =
            serde_json::from_str(&round).map_err(|e| DayletError::Invalid(e.to_string()))?;
        json(&self.data.put_round(&round, now())?)
    }

    /// Enter who can when; `suits` are indices into the offers.
    pub fn answer_round(&self, id: String, name: String, suits: Vec<u32>) -> Result<()> {
        let suits: Vec<usize> = suits.into_iter().map(|i| i as usize).collect();
        Ok(self.data.answer_round(&id, &name, &suits, now())?)
    }

    pub fn end_round(&self, id: String) -> Result<()> {
        Ok(self.data.end_round(&id, now())?)
    }

    /// The days of the month of `date` and how much of each is free, as JSON.
    pub fn month(&self, date: String) -> Result<String> {
        json(&self.data.month(parse_date(&date)?, now()))
    }

    /// Where a new event on `date` is laid first, as JSON (`daylet_view::edit::DraftDto`).
    pub fn new_event(&self, date: String) -> Result<String> {
        json(&self.data.new_event(parse_date(&date)?, now()))
    }

    /// What is taken on the day of a draft, as JSON (`daylet_view::edit::RoomDto`). `uid` and
    /// `date` name the event itself where it is now, if there is one.
    pub fn room(&self, draft: String, uid: Option<String>, date: Option<String>) -> Result<String> {
        let draft: DraftDto =
            serde_json::from_str(&draft).map_err(|e| DayletError::Invalid(e.to_string()))?;
        let itself = match (uid, date) {
            (Some(u), Some(d)) => Some(key(u, &d)?),
            _ => None,
        };
        json(&self.data.room(&draft, itself.as_ref(), now())?)
    }

    /// The preparations of one event, as JSON.
    pub fn event_preparations(&self, uid: String, date: String) -> Result<String> {
        json(&self.data.event_preparations(&key(uid, &date)?))
    }

    /// What an event with this title usually needs, as JSON; `null` if no type fits.
    pub fn offer(&self, title: String) -> Result<String> {
        json(&self.data.offer(&title))
    }

    /// Take that offer for a new event.
    pub fn take_offer(&self, uid: String, date: String, title: String) -> Result<()> {
        Ok(self.data.take_offer(&key(uid, &date)?, &title)?)
    }

    /// The app moved an event: its preparations go along.
    pub fn move_event(
        &self,
        uid: String,
        date: String,
        to_uid: String,
        to_date: String,
    ) -> Result<()> {
        Ok(self
            .data
            .move_event(&key(uid, &date)?, &key(to_uid, &to_date)?)?)
    }

    /// Tick or untick a preparation.
    pub fn toggle_preparation(&self, id: String) -> Result<()> {
        Ok(self.data.preparation(&id, |p| p.done = !p.done)?)
    }

    /// Resolve a preparation for a day (*↑*), or take the resolution back (`None`).
    pub fn intend_preparation(&self, id: String, date: Option<String>) -> Result<()> {
        let intended = date.as_deref().map(parse_date).transpose()?;
        Ok(self.data.preparation(&id, |p| p.intended = intended)?)
    }

    /// What the search finds, as JSON (`daylet_view::search::FoundDto`); `null` for less than two letters.
    pub fn search(&self, query: String) -> Result<String> {
        json(&self.data.search(&query, now()))
    }

    /// The first and last day the search goes over, to read the phone's events of them.
    pub fn search_range(&self) -> Vec<String> {
        let (from, to) = daylet_view::search::range(now().date());
        vec![from.to_string(), to.to_string()]
    }

    /// The phone's events of these days (JSON of `SourceData`); `None` lets them go.
    pub fn set_wide(&self, phone: Option<String>) -> Result<()> {
        Ok(self.data.set_wide_phone(phone.as_deref())?)
    }

    /// The chip of an event as JSON, for its sheet; `null` if it has none.
    pub fn event_chip(&self, uid: String, date: String) -> Result<String> {
        json(&self.data.chip(&key(uid, &date)?, now()))
    }

    /// Whom one can call or write to about an event (`ReachDto`), out of the phone's contacts (JSON of
    /// `PersonDto`s), which are kept nowhere.
    pub fn reach(&self, uid: String, date: String, people: String) -> Result<String> {
        let people: Vec<PersonDto> =
            serde_json::from_str(&people).map_err(|e| DayletError::Invalid(e.to_string()))?;
        json(&self.data.reach(&key(uid, &date)?, people))
    }

    /// Answer the chip of an event, all at once: whether the recognised type fits, free and away,
    /// the preparations to take over (indices).
    pub fn answer_chip(
        &self,
        uid: String,
        date: String,
        fits: bool,
        free: bool,
        away: bool,
        chosen: Vec<u32>,
    ) -> Result<()> {
        let answer = ChipAnswer {
            fits,
            free,
            away,
            chosen: chosen.into_iter().map(|i| i as usize).collect(),
        };
        Ok(self.data.answer_chip(&key(uid, &date)?, &answer, now())?)
    }

    /// Take the last answer to a chip back.
    pub fn undo_chip(&self) -> Result<()> {
        Ok(self.data.undo_chip()?)
    }

    /// What was said about an entry (free, away), as JSON; `null` if it is no whole day or longer.
    pub fn absence(&self, uid: String, date: String) -> Result<String> {
        json(&self.data.absence(&key(uid, &date)?))
    }

    /// Say whether the user is free and away during an entry. `last` is its last day, for an event
    /// just written.
    pub fn answer_absence(
        &self,
        uid: String,
        date: String,
        free: bool,
        away: bool,
        last: Option<String>,
    ) -> Result<()> {
        let last = last.as_deref().map(parse_date).transpose()?;
        let absence = Absence { free, away };
        Ok(self.data.answer(&key(uid, &date)?, Some(absence), last)?)
    }

    /// Take the answer back: Daylet asks again.
    pub fn forget_absence(&self, uid: String, date: String) -> Result<()> {
        Ok(self.data.answer(&key(uid, &date)?, None, None)?)
    }

    /// Let a calendar rest while the user is free, or not.
    pub fn pause_calendar(&self, address: String, paused: bool) -> Result<()> {
        Ok(self.data.pause_calendar(&address, paused)?)
    }

    /// A freely typed preparation for an event; `lead` as in the JSON (`sameDay` …).
    pub fn add_preparation(
        &self,
        uid: String,
        date: String,
        title: String,
        lead: String,
    ) -> Result<()> {
        let lead = parse_lead(&lead)?;
        Ok(self
            .data
            .add_preparation_with(&key(uid, &date)?, &title, lead)?)
    }

    /// A preparation as its sheet shows it, as JSON (`daylet_view::preps::PreparationDto`); `null`
    /// if it is gone.
    pub fn preparation(&self, id: String) -> Result<String> {
        json(&self.data.preparation_detail(&id, now()))
    }

    /// Another name or lead for one preparation; `None` leaves it.
    pub fn change_preparation(
        &self,
        id: String,
        title: Option<String>,
        lead: Option<String>,
    ) -> Result<()> {
        let change = PreparationChange { title, lead };
        Ok(self.data.change_preparation(&id, &change)?)
    }

    /// Remove a preparation; `restore_preparations` brings it back.
    pub fn remove_preparation(&self, id: String) -> Result<()> {
        Ok(self.data.remove_preparation(&id)?)
    }

    /// What was removed last comes back.
    pub fn restore_preparations(&self) -> Result<()> {
        Ok(self.data.restore_removed()?)
    }

    /// Preparations whose event left its day: they go to the one on `to`, or away.
    pub fn settle_lost(&self, uid: String, date: String, to: Option<String>) -> Result<()> {
        let to = to.as_deref().map(parse_date).transpose()?;
        Ok(self.data.settle_lost(&key(uid, &date)?, to)?)
    }

    /// The reminders to show now and when to look again, as JSON
    /// (`daylet_view::notify::NotificationsDto`).
    pub fn notifications(&self) -> Result<String> {
        json(&self.data.notifications(now())?)
    }

    /// The messages `ids` of the answer made at `seen` (its `now`) are shown.
    pub fn notified(&self, seen: String, ids: Vec<String>) -> Result<()> {
        Ok(self.data.notified(&seen, &ids, &[])?)
    }

    /// *Später* on a message.
    pub fn snooze(&self, id: String) -> Result<()> {
        Ok(self.data.snooze(&id, now())?)
    }

    /// *Erledigt* on a message: the preparation is done, however often it is pressed.
    pub fn finish_preparation(&self, id: String) -> Result<()> {
        Ok(self.data.finish(&id)?)
    }

    /// *Morgen* on a message.
    pub fn put_off_preparation(&self, id: String) -> Result<()> {
        Ok(self.data.put_off(&id, now().date())?)
    }

    /// Reminders on this device on or off.
    pub fn notify_on_device(&self, on: bool) -> Result<()> {
        Ok(self.data.notify_on_device(on)?)
    }

    /// The general reminders and whether this device shows them, as JSON
    /// (`daylet_view::notify::NotifyDto`).
    pub fn notify_settings(&self) -> Result<String> {
        json(&self.data.notify_settings()?)
    }

    /// Change the general reminders (the same JSON).
    pub fn set_notify_settings(&self, settings: String) -> Result<()> {
        let new =
            serde_json::from_str(&settings).map_err(|e| DayletError::Invalid(e.to_string()))?;
        Ok(self.data.set_notify_settings(&new)?)
    }

    /// Remember an event as a type, with its preparations.
    pub fn learn_type(&self, uid: String, date: String) -> Result<()> {
        Ok(self.data.learn_type(&key(uid, &date)?)?)
    }

    /// Own types and the catalog types not taken over yet, as JSON.
    pub fn types(&self) -> Result<String> {
        json(&self.data.types())
    }

    /// Change an own type or take a catalog type over; `edit` is the JSON the desktop sends
    /// (`{"kind":"cycleLead","id":…,"index":…}`).
    pub fn edit_type(&self, edit: String) -> Result<()> {
        let edit: TypeEdit =
            serde_json::from_str(&edit).map_err(|e| DayletError::Invalid(e.to_string()))?;
        Ok(self.data.edit_type(edit)?)
    }

    /// Take the last type rename, cue edit, or deletion back.
    pub fn undo_type(&self) -> Result<()> {
        Ok(self.data.undo_type()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bridge_answers_with_the_view() {
        let d = Daylet::example();
        let day: serde_json::Value = serde_json::from_str(&d.day(None).unwrap()).unwrap();
        assert_eq!(day["week"].as_array().unwrap().len(), 7);
        let ahead = day["ahead"].as_array().unwrap();
        let c = &ahead.iter().find(|g| g["chip"]["open"] == true).unwrap()["chip"];
        let (uid, date) = (c["uid"].as_str().unwrap(), c["date"].as_str().unwrap());
        d.answer_chip(uid.into(), date.into(), true, false, false, vec![0])
            .unwrap();
        let c = d.event_chip(uid.into(), date.into()).unwrap();
        assert!(c.contains(r#""open":false"#));
        assert!(d.day(Some("kein Datum".into())).is_err());
        d.edit_type(r#"{"kind":"copy","id":"c-car"}"#.into())
            .unwrap();
        assert!(d.types().unwrap().contains("Werkstatt"));
    }
}
