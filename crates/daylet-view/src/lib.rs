//! What both Daylet apps show, as data that serialise to the JSON the frontends read: the view of a
//! day with its week, the chips on its events and the types. The desktop hands it to its webview, the
//! Android app gets it through `android/ffi`, so both show the same and behave the same.
//!
//! The events are either the example of the click dummy, placed around today (the browser preview,
//! the desktop without a server), or what calendars and contacts hold ([`source`]): the phone's, set
//! by the Android app, or a CalDAV/CardDAV account's, read by the desktop ([`dav`]). What the user adds and changes (preparations, own types, ignored
//! suggestions) is kept in `daylet-store` when the app opens one ([`Data::open`]), else in memory
//! ([`Data::example`], the browser preview and tests). The rules are in `daylet-core`; this crate
//! only assembles and translates.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;

use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use daylet_core::absence::is_free;
use daylet_core::{
    AheadHint, Cue, EventType, Lead, Occurrence, OccurrenceKey, Origin, PartOfDay, Phase,
    PhaseFree, Phrase, Preparation, SheetEntry, SunDay, TypePreparation, When, Window, day_sheet,
    day_view, offers_type, routine_titles, sun_day, type_from_event,
};
use daylet_store::{Kind, Record, Settings, Store, fresh_id};
use serde::{Deserialize, Serialize};

use crate::chip::ChipDto;

pub mod absence;
pub mod assist;
pub mod chip;
mod choice;
pub mod dav;
pub mod edit;
pub mod free;
pub mod ics;
pub mod notify;
pub mod order;
pub mod pairing;
pub mod people;
pub mod place;
pub mod preps;
pub mod problem;
pub mod rounds;
pub mod saved;
pub mod search;
pub mod server;
pub mod source;
pub mod sync;

pub use daylet_core::Absence;

use source::{SourceCalendar, SourceData};

/// Where the events come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Events {
    /// The example of the click dummy around today.
    Example,
    /// The phone's calendars and contacts, handed over with [`Data::set_phone`].
    Phone,
    /// A CalDAV/CardDAV account, read with [`dav::read`] and handed over with [`Data::set_source`].
    Server,
}

/// The key of an occurrence from its UID and day (`YYYY-MM-DD`), as the frontends send it.
pub fn key(uid: impl Into<String>, date: &str) -> Result<OccurrenceKey, String> {
    Ok(OccurrenceKey::new(uid, parse_date(date)?))
}

/// A day as `YYYY-MM-DD`.
pub fn parse_date(date: &str) -> Result<NaiveDate, String> {
    date.parse().map_err(|e| format!("{date}: {e}"))
}

/// Occurrences and what Daylet keeps about them.
pub struct Data {
    state: Mutex<State>,
    /// Held during a sync, so that two never mix.
    syncing: Mutex<()>,
}

/// The events and what the user changes: preparations, own types, what was said about events, shared
/// settings. The catalog is read-only.
struct State {
    events: Events,
    occurrences: Vec<Occurrence>,
    /// What the source handed over last; kept to choose calendars anew.
    source: SourceData,
    /// The events of the years around, for the search only ([`Data::set_wide`]).
    wide: Option<search::Wide>,
    settings: Settings,
    preparations: Vec<Preparation>,
    /// What was removed last, for *Rückgängig*.
    removed: Vec<Preparation>,
    /// How it was before the last answer to a chip, for *Rückgängig*.
    before: Option<chip::Before>,
    /// How a type was before the last rename/cue change or deletion, for *Rückgängig*.
    type_before: Option<TypeBefore>,
    /// The calendars were read since the start, not only shown as they were kept.
    read: bool,
    types: Vec<EventType>,
    catalog: Vec<EventType>,
    /// Whether the type Daylet recognised fits, once the user has said so.
    fits: HashMap<OccurrenceKey, bool>,
    /// What the user said about entries: free, away.
    answers: HashMap<OccurrenceKey, Absence>,
    /// Where changes go at once; `None` keeps them in memory only.
    store: Option<Store>,
    /// Told after every change that is kept ([`Data::when_changed`]).
    changed: Option<Box<dyn Fn() + Send>>,
}

impl State {
    /// An id `prefix-N` that no preparation has yet.
    fn new_id(&self, prefix: &str) -> String {
        let taken = |id: &str| self.preparations.iter().any(|p| p.id == id);
        (1..)
            .map(|n| format!("{prefix}-{n}"))
            .find(|id| !taken(id))
            .unwrap_or_default()
    }

    /// The occurrences of what the source handed over, as the settings choose them.
    fn unfold(&mut self) {
        self.occurrences = self
            .source
            .occurrences(&self.counting(), self.settings.hide_birthdays);
        self.mark();
        self.prolong_answers();
    }

    /// Replaces what the user added and changed by what is stored.
    fn fill(&mut self, records: Vec<Record>) {
        self.preparations.clear();
        self.types.clear();
        self.fits.clear();
        self.answers.clear();
        for record in records {
            match record {
                Record::Preparation(p) => self.preparations.push(p),
                Record::Type(t) => self.types.push(t),
                Record::Dismissed { occurrence, fits } => {
                    self.fits.insert(occurrence, fits);
                }
                Record::Absence {
                    occurrence,
                    absence,
                    ..
                } => {
                    self.answers.insert(occurrence, absence);
                }
                Record::Settings(s) => self.settings = s,
            }
        }
    }

    /// A day as the week list and the outlook show it.
    fn week_day(&self, d: NaiveDate, now: NaiveDateTime) -> WeekDayDto {
        let (occurrences, preps) = (&self.occurrences, &self.preparations);
        let frame = self.settings.frame;
        let v = day_view(d, now, occurrences, preps);
        let free = |d: Option<NaiveDate>| d.is_some_and(|d| is_free(d, occurrences));
        let sun = sun_day(d, frame, now, occurrences);
        let day_off = free(Some(d));
        WeekDayDto {
            free: day_off,
            free_begins: day_off && !free(d.pred_opt()),
            free_ends: day_off && !free(d.succ_opt()),
            fits: FitsDto::of(&sun, d, now),
            entries: day_sheet(d, now, frame, occurrences, preps)
                .into_iter()
                .map(|e| SheetDto::of(e, d, &self.source.calendars))
                .collect(),
            date: d.to_string(),
            sun: SunDto::of(&sun),
            open: v.open_count(),
            agenda: v
                .agenda
                .iter()
                .map(|a| match a.when {
                    When::AllDay => a.title.clone(),
                    When::Timed { .. } if a.occurrence.day < d => a.title.clone(),
                    When::Timed { start, .. } => format!("{} {}", hhmm(start), a.title),
                })
                .collect(),
        }
    }

    fn save(&self, record: Record) -> Result<(), String> {
        match &self.store {
            Some(store) => store.put(&record)?,
            None => return Ok(()),
        }
        match &record {
            Record::Preparation(p) => {
                self.note_row(&p.occurrence)?;
                self.note_seen(&p.occurrence)?;
            }
            Record::Dismissed {
                occurrence: key, ..
            }
            | Record::Absence {
                occurrence: key, ..
            } => self.note_seen(key)?,
            _ => {}
        }
        self.tell();
        Ok(())
    }

    fn forget(&self, kind: Kind, id: &str) -> Result<(), String> {
        match &self.store {
            Some(store) => store.delete(kind, id)?,
            None => return Ok(()),
        }
        self.tell();
        Ok(())
    }

    fn tell(&self) {
        if let Some(f) = &self.changed {
            f();
        }
    }
}

fn kw(words: &[&str]) -> Vec<Cue> {
    words.iter().map(|w| Cue::Keyword((*w).into())).collect()
}

fn tp(items: &[(&str, Lead)]) -> Vec<TypePreparation> {
    items
        .iter()
        .map(|(t, l)| TypePreparation::new(*t, *l))
        .collect()
}

fn ty(id: &str, name: &str, cues: Vec<Cue>, preps: Vec<TypePreparation>) -> EventType {
    EventType {
        id: id.into(),
        name: name.into(),
        cues,
        preparations: preps,
    }
}

impl Data {
    /// The example of the click dummy, its Wednesday moved to `today`.
    pub fn example(today: NaiveDate) -> Self {
        let day = |offset: i64| {
            if offset >= 0 {
                today.checked_add_days(Days::new(offset as u64))
            } else {
                today.checked_sub_days(Days::new(offset.unsigned_abs()))
            }
            .unwrap_or(today)
        };
        let t = |h, m| NaiveTime::from_hms_opt(h, m, 0).unwrap_or_default();
        let occ = |uid: &str, offset, title: &str, when| Occurrence {
            key: OccurrenceKey::new(uid, day(offset)),
            title: title.into(),
            when,
            // Lea's birthday comes from the contacts, the rest from one calendar
            origin: if uid == "lea" {
                Origin::Contacts
            } else {
                Origin::Calendar("example/privat".into())
            },
            ends: None,
            absence: Default::default(),
            paused: false,
        };
        let timed = |h, m, eh, em| When::Timed {
            start: t(h, m),
            end: t(eh, em),
        };
        let occurrences = vec![
            occ("sync", 0, "Projekt-Sync", timed(10, 0, 11, 0)),
            occ("dentist", 0, "Zahnarzt", timed(14, 30, 15, 30)),
            occ("trash", 1, "Müllabfuhr (Restmüll)", When::AllDay),
            occ("call", 1, "Kurzes Telefonat", timed(16, 0, 16, 30)),
            occ("trip", 2, "Kurzreise nach Hamburg", timed(8, 30, 18, 30)),
            occ("lea", 3, "Leas Geburtstag", timed(18, 0, 22, 0)),
            occ("review", 5, "Wochenrückblick", timed(10, 0, 11, 0)),
            occ("dinner", 5, "Jahresabschluss-Essen", timed(19, 0, 22, 0)),
            occ("tires", 6, "Reifenwechsel Werkstatt", timed(9, 0, 10, 0)),
            occ("visit", 7, "Besuch von Mama", timed(15, 0, 17, 0)),
            occ("nye", 15, "Silvester mit Freunden", timed(19, 30, 23, 30)),
        ];
        let key = |uid: &str, offset| OccurrenceKey::new(uid, day(offset));
        let prep = |id: &str, k, title: &str, lead| Preparation::new(id, k, title, lead);
        let mut ticket = prep(
            "p3",
            key("trip", 2),
            "Bahnticket herunterladen",
            Lead::ThreeDays,
        );
        ticket.intended = Some(today);
        let mut booking = prep(
            "p6",
            key("dinner", 5),
            "Tischreservierung bestätigen",
            Lead::ThreeDays,
        );
        booking.done = true;
        let preparations = vec![
            prep(
                "p1",
                key("dentist", 0),
                "Versichertenkarte & Befund einstecken",
                Lead::SameDay,
            ),
            prep(
                "p2",
                key("trash", 1),
                "Tonne an die Straße stellen",
                Lead::DayBefore,
            ),
            ticket,
            prep("p4", key("trip", 2), "Koffer packen", Lead::DayBefore),
            prep(
                "p5",
                key("dinner", 5),
                "Wichtelgeschenk einpacken",
                Lead::ThreeDays,
            ),
            booking,
            prep(
                "p7",
                key("nye", 15),
                "Raclette-Zutaten besorgen",
                Lead::DayBefore,
            ),
        ];
        let types = vec![
            {
                let mut t = ty(
                    "t-bday",
                    "Geburtstag",
                    kw(&["Geburtstag"]),
                    tp(&[
                        ("Geschenk besorgen", Lead::OneWeek),
                        ("Glückwunsch vorbereiten", Lead::SameDay),
                    ]),
                );
                t.cues.insert(0, Cue::Birthday);
                t
            },
            ty(
                "t-doc",
                "Arzttermin",
                kw(&["Arzt", "Vorsorge"]),
                tp(&[("Versichertenkarte & Unterlagen einstecken", Lead::SameDay)]),
            ),
            ty(
                "t-trash",
                "Müllabfuhr",
                kw(&["Müll", "Tonne"]),
                tp(&[("Tonne an die Straße stellen", Lead::DayBefore)]),
            ),
            ty(
                "t-trip",
                "Reise",
                kw(&["Reise", "Fahrt", "Flug"]),
                tp(&[
                    ("Tickets prüfen", Lead::ThreeDays),
                    ("Koffer packen", Lead::DayBefore),
                ]),
            ),
        ];
        let catalog = vec![
            ty(
                "c-visit",
                "Besuch",
                kw(&["Besuch", "Gäste"]),
                tp(&[
                    ("Wohnung herrichten", Lead::DayBefore),
                    ("Einkaufen", Lead::DayBefore),
                ]),
            ),
            ty(
                "c-car",
                "Werkstatt / Auto",
                kw(&["Werkstatt", "TÜV", "Reifen"]),
                tp(&[
                    ("Fahrzeugschein bereitlegen", Lead::SameDay),
                    ("Ersatzschlüssel einpacken", Lead::SameDay),
                ]),
            ),
            ty(
                "c-event",
                "Konzert / Event",
                kw(&["Konzert", "Theater", "Kino"]),
                tp(&[
                    ("Tickets bereithalten", Lead::SameDay),
                    ("Anfahrt prüfen", Lead::DayBefore),
                ]),
            ),
        ];
        Self {
            state: Mutex::new(State {
                events: Events::Example,
                occurrences,
                source: SourceData::default(),
                wide: None,
                settings: Settings::default(),
                preparations,
                removed: Vec::new(),
                before: None,
                type_before: None,
                read: false,
                types,
                catalog,
                fits: HashMap::new(),
                answers: HashMap::new(),
                store: None,
                changed: None,
            }),
            syncing: Mutex::new(()),
        }
    }

    /// The data kept in the database in `dir`, over the given events. At the very first start the
    /// example's types are placed there, with the example events also its preparations (neither
    /// queued for sync); entries of past days are dropped.
    pub fn open(dir: &Path, today: NaiveDate, events: Events) -> Result<Self, String> {
        Self::with_store(Store::open_in(dir)?, today, events)
    }

    /// Like [`Data::open`] over a given store.
    pub fn with_store(store: Store, today: NaiveDate, events: Events) -> Result<Self, String> {
        let mut data = Self::example(today);
        let st = data.state.get_mut().unwrap_or_else(|e| e.into_inner());
        if events != Events::Example {
            st.events = events;
            st.occurrences.clear();
            st.preparations.clear();
        }
        if store.meta("seeded")?.is_none() {
            if store.is_empty()? {
                for p in &st.preparations {
                    store.put_quietly(&Record::Preparation(p.clone()))?;
                }
                for t in &st.types {
                    store.put_quietly(&Record::Type(t.clone()))?;
                }
            }
            store.set_meta("seeded", "1")?;
        }
        // else past days go once the calendars were read (Data::tidy)
        if events == Events::Example {
            store.prune(today)?;
        }
        st.fill(store.load()?.records);
        st.store = Some(store);
        Ok(data)
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Calls `f` after every change that is kept, so it can be synced soon. The data are locked
    /// meanwhile: `f` may only leave a note, not ask for them.
    pub fn when_changed(&self, f: impl Fn() + Send + 'static) {
        self.state().changed = Some(Box::new(f));
    }

    /// A setting of this device only, never synced (the desktop's key, for one); `None` without
    /// stored data.
    pub fn device_value(&self, key: &str) -> Result<Option<String>, String> {
        match &self.state().store {
            Some(store) => Ok(store.meta(&format!("device.{key}"))?),
            None => Ok(None),
        }
    }

    /// Keeps or (with `None`) forgets a setting of this device.
    pub fn set_device_value(&self, key: &str, value: Option<&str>) -> Result<(), String> {
        let st = self.state();
        let Some(store) = &st.store else {
            return Err("without stored data nothing is kept".into());
        };
        let key = format!("device.{key}");
        match value {
            Some(v) => store.set_meta(&key, v)?,
            None => store.delete_meta(&key)?,
        }
        Ok(())
    }

    fn occurrence(&self, key: &OccurrenceKey) -> Result<Occurrence, String> {
        self.state()
            .occurrences
            .iter()
            .find(|o| &o.key == key)
            .cloned()
            .ok_or_else(|| format!("unknown event {}@{}", key.uid, key.day))
    }

    /// Open preparations under *Heute* today: the dot on the tray icon.
    pub fn open_today(&self, now: NaiveDateTime) -> usize {
        let st = self.state();
        day_view(now.date(), now, &st.occurrences, &st.preparations).open_count()
    }

    /// What the phone's calendars and contacts hold now (JSON of [`SourceData`]); replaces the
    /// events if they come from the phone.
    pub fn set_phone(&self, json: &str) -> Result<(), String> {
        let phone: SourceData = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if self.state().events != Events::Phone {
            return Err("the events do not come from the phone".into());
        }
        self.set_source(phone)
    }

    /// What the calendars and contacts hold now; replaces the events unless they are the example.
    pub fn set_source(&self, source: SourceData) -> Result<(), String> {
        self.set_kept(source)?;
        self.state().read = true;
        Ok(())
    }

    /// Like [`Data::set_source`], with what the last run kept: it may be out of date.
    pub fn set_kept(&self, source: SourceData) -> Result<(), String> {
        let mut st = self.state();
        if st.events == Events::Example {
            return Err("the events are the example".into());
        }
        st.source = source;
        st.unfold();
        drop(st);
        self.follow_events();
        Ok(())
    }

    /// The birthdays of the contacts, read after the events; the events stay as they are.
    pub fn set_birthdays(&self, birthdays: Vec<source::SourceBirthday>) {
        let mut st = self.state();
        if st.events != Events::Example {
            st.source.birthdays = birthdays;
            st.unfold();
        }
    }

    /// An account was connected and read: its events replace the example (or the account before).
    /// What was prepared for the example goes; a choice of calendars this account does not know
    /// would leave nothing, so then all count.
    pub fn connect(&self, source: SourceData, today: NaiveDate) -> Result<(), String> {
        let mut st = self.state();
        if st.events == Events::Example {
            let example: HashSet<String> = Self::example(today)
                .state()
                .occurrences
                .iter()
                .map(|o| o.key.uid.clone())
                .collect();
            let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut st.preparations)
                .into_iter()
                .partition(|p| example.contains(&p.occurrence.uid));
            st.preparations = kept;
            for p in gone {
                st.forget(Kind::Preparation, &p.id)?;
            }
            st.events = Events::Server;
        }
        let known = |a: &String| source.calendars.iter().any(|c| &c.address == a);
        if !st.settings.calendars.is_empty() && !st.settings.calendars.iter().any(known) {
            let settings = Settings {
                calendars: Vec::new(),
                ..st.settings.clone()
            };
            st.save(Record::Settings(settings.clone()))?;
            st.settings = settings;
        }
        st.source = source;
        st.wide = None;
        st.read = false; // only the calendars, their events follow
        st.unfold();
        Ok(())
    }

    /// The account was disconnected: the example again. Daylet's own data stay.
    pub fn disconnect(&self, today: NaiveDate) {
        let mut st = self.state();
        st.events = Events::Example;
        st.source = SourceData::default();
        st.wide = None;
        st.occurrences = std::mem::take(&mut Self::example(today).state().occurrences);
    }

    /// The addresses of the calendars that count; empty: all of them.
    pub fn chosen_calendars(&self) -> Vec<String> {
        self.state().counting()
    }

    /// The calendars there are and whether each counts.
    pub fn calendars(&self) -> CalendarsDto {
        let st = self.state();
        let chosen = st.counting();
        let resting = st.resting();
        CalendarsDto {
            source: source_name(st.events),
            calendars: st
                .source
                .calendars
                .iter()
                .map(|c| CalendarDto {
                    chosen: chosen.is_empty() || chosen.contains(&c.address),
                    paused: resting.contains(&c.address),
                    calendar: c.clone(),
                })
                .collect(),
            birthdays: st.source.birthdays.len(),
            show_birthdays: !st.settings.hide_birthdays,
        }
    }

    /// Show the birthdays of the contacts or not (shared by both devices).
    pub fn choose_birthdays(&self, shown: bool) -> Result<(), String> {
        let mut st = self.state();
        let settings = Settings {
            hide_birthdays: !shown,
            ..st.settings.clone()
        };
        st.save(Record::Settings(settings.clone()))?;
        st.settings = settings;
        st.unfold();
        Ok(())
    }

    pub fn preparation(
        &self,
        id: &str,
        change: impl FnOnce(&mut Preparation),
    ) -> Result<(), String> {
        let mut st = self.state();
        let p = st
            .preparations
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("unknown preparation {id}"))?;
        change(p);
        let record = Record::Preparation(p.clone());
        st.save(record)
    }

    /// A freely typed preparation for the day of the event itself.
    pub fn add_preparation(&self, key: &OccurrenceKey, title: &str) -> Result<(), String> {
        self.add_preparation_with(key, title, Lead::SameDay)
    }

    /// *Als Typ merken*.
    pub fn learn_type(&self, key: &OccurrenceKey) -> Result<(), String> {
        let occ = self.occurrence(key)?;
        let mut st = self.state();
        let id = fresh_id("t");
        let learned = type_from_event(id, &occ, &st.preparations);
        st.save(Record::Type(learned.clone()))?;
        st.types.push(learned);
        Ok(())
    }

    pub fn types(&self) -> TypesDto {
        let st = self.state();
        let own: HashSet<&str> = st.types.iter().map(|t| t.name.as_str()).collect();
        TypesDto {
            own: st.types.iter().map(TypeDto::of).collect(),
            catalog: st
                .catalog
                .iter()
                .filter(|t| !own.contains(t.name.as_str()))
                .map(TypeDto::of)
                .collect(),
        }
    }

    pub fn edit_type(&self, edit: TypeEdit) -> Result<(), String> {
        let mut st = self.state();
        if let TypeEdit::Copy { id } = &edit {
            let t = st
                .catalog
                .iter()
                .find(|t| &t.id == id)
                .cloned()
                .ok_or_else(|| format!("unknown catalog type {id}"))?;
            let new = EventType {
                id: fresh_id("t"),
                ..t
            };
            st.save(Record::Type(new.clone()))?;
            st.types.push(new);
            return Ok(());
        }
        if let TypeEdit::Delete { id } = &edit {
            let pos = st
                .types
                .iter()
                .position(|t| &t.id == id)
                .ok_or_else(|| format!("unknown type {id}"))?;
            let removed = st.types.remove(pos);
            st.forget(Kind::Type, &removed.id)?;
            st.type_before = Some(TypeBefore::Deleted(pos, removed));
            return Ok(());
        }
        let id = match &edit {
            TypeEdit::CycleLead { id, .. }
            | TypeEdit::Remove { id, .. }
            | TypeEdit::Add { id, .. }
            | TypeEdit::Update { id, .. } => id.clone(),
            TypeEdit::Copy { .. } | TypeEdit::Delete { .. } => unreachable!(),
        };
        let pos = st
            .types
            .iter()
            .position(|t| t.id == id)
            .ok_or_else(|| format!("unknown type {id}"))?;
        let old = st.types[pos].clone();
        match edit {
            TypeEdit::CycleLead { index, .. } => {
                let p = st.types[pos]
                    .preparations
                    .get_mut(index)
                    .ok_or("no such preparation")?;
                p.lead = p.lead.next();
            }
            TypeEdit::Remove { index, .. } => {
                if index < st.types[pos].preparations.len() {
                    st.types[pos].preparations.remove(index);
                }
            }
            TypeEdit::Add { title, .. } => {
                let title = title.trim();
                if title.is_empty() {
                    return Err("empty title".into());
                }
                st.types[pos]
                    .preparations
                    .push(TypePreparation::new(title, Lead::SameDay));
            }
            TypeEdit::Update { name, cues, .. } => {
                let name = name.trim();
                if name.is_empty() {
                    return Err("Name darf nicht leer sein.".into());
                }
                let t = &mut st.types[pos];
                t.name = name.to_string();
                // Keep non-keyword cues (Birthday, Calendar) intact and replace keyword cues.
                let fixed: Vec<Cue> = t
                    .cues
                    .iter()
                    .filter(|c| !matches!(c, Cue::Keyword(_)))
                    .cloned()
                    .collect();
                let fixed_labels: HashSet<String> = fixed
                    .iter()
                    .map(|c| match c {
                        Cue::Birthday => "Kontakte".to_string(),
                        Cue::Calendar(cal) => format!("Kalender {cal}"),
                        Cue::Keyword(k) => k.clone(),
                    })
                    .collect();
                let mut next_cues = fixed;
                let mut seen: HashSet<String> = HashSet::new();
                for raw in cues {
                    let word = raw.trim();
                    if word.is_empty() || fixed_labels.contains(word) {
                        continue;
                    }
                    let lower = word.to_lowercase();
                    if seen.insert(lower) {
                        next_cues.push(Cue::Keyword(word.to_string()));
                    }
                }
                t.cues = next_cues;
                st.type_before = Some(TypeBefore::Updated(old));
            }
            TypeEdit::Copy { .. } | TypeEdit::Delete { .. } => {}
        }
        let record = Record::Type(st.types[pos].clone());
        st.save(record)
    }

    /// Take the last type rename, cue edit, or deletion back.
    pub fn undo_type(&self) -> Result<(), String> {
        let mut st = self.state();
        let Some(before) = st.type_before.take() else {
            return Ok(());
        };
        match before {
            TypeBefore::Deleted(pos, t) => {
                let at = pos.min(st.types.len());
                st.save(Record::Type(t.clone()))?;
                st.types.insert(at, t);
            }
            TypeBefore::Updated(old) => {
                st.save(Record::Type(old.clone()))?;
                if let Some(slot) = st.types.iter_mut().find(|t| t.id == old.id) {
                    *slot = old;
                } else {
                    st.types.push(old);
                }
            }
        }
        Ok(())
    }

    /// `weeks` weeks from the one of `start` on, for the outlook.
    pub fn outlook(&self, start: NaiveDate, weeks: u32, now: NaiveDateTime) -> OutlookDto {
        let st = self.state();
        let monday = start
            .checked_sub_days(Days::new(start.weekday_from_monday()))
            .unwrap_or(start);
        let days: Vec<NaiveDate> = monday.iter_days().take(weeks as usize * 7).collect();
        let routine = routine_titles(
            st.occurrences
                .iter()
                .filter(|o| days.iter().any(|d| o.when_on(*d).is_some())),
        );
        OutlookDto {
            weeks: days
                .chunks(7)
                .map(|week| week.iter().map(|d| st.week_day(*d, now)).collect())
                .collect(),
            routine: routine.into_iter().collect(),
            windows: Window::ALL.into_iter().map(WindowDto::of).collect(),
        }
    }

    pub fn day(&self, day: NaiveDate, now: NaiveDateTime) -> DayDto {
        let st = self.state();
        let preps = &st.preparations;
        let (occurrences, frame) = (&st.occurrences, st.settings.frame);
        let mut view = day_view(day, now, occurrences, preps);
        let details = st.source.details();
        st.join_questions(&mut view.ahead, day, now.date(), &details);
        let sun = sun_day(day, frame, now, occurrences);
        let week_start = day
            .checked_sub_days(Days::new(day.weekday_from_monday()))
            .unwrap_or(day);
        let week = (0..7)
            .filter_map(|i| week_start.checked_add_days(Days::new(i)))
            .map(|d| st.week_day(d, now))
            .collect();
        let timed: Vec<(When, bool)> = view.agenda.iter().map(|a| (a.when, !a.paused)).collect();
        DayDto {
            phases: Phase::ALL
                .into_iter()
                .map(|p| PhaseDto::of(p, p.free(&timed)))
                .collect(),
            source: source_name(st.events),
            date: day.to_string(),
            today: now.date().to_string(),
            week_number: chrono::Datelike::iso_week(&day).week(),
            week,
            agenda: view
                .agenda
                .iter()
                .map(|a| AgendaDto {
                    uid: a.occurrence.uid.clone(),
                    date: a.occurrence.day.to_string(),
                    own: SlotDto::of(a.own),
                    paused: a.paused,
                    calendar: calendar_of(&a.origin),
                    title: a.title.clone(),
                    slot: SlotDto::on(day, a.occurrence.day, a.when),
                    place: details
                        .get(&(a.occurrence.clone(), a.own))
                        .map(|d| d.place.clone())
                        .unwrap_or_default(),
                    later: a
                        .ends
                        .filter(|(last, _)| *last > day)
                        .map(|(date, at)| LaterDto {
                            date: date.to_string(),
                            time: hhmm(at),
                        }),
                    past: a.past,
                    phase: phase_name(Phase::of(a.when)),
                    chip: st.chip(&a.occurrence, now.date(), &details),
                })
                .collect(),
            due: view
                .due
                .iter()
                .map(|e| DueDto {
                    id: e.id.clone(),
                    title: e.title.clone(),
                    done: e.done,
                    uid: e.occurrence.uid.clone(),
                    event: e.occurrence_title.clone(),
                    event_date: e.occurrence.day.to_string(),
                    intended: e.intended,
                })
                .collect(),
            ahead: view
                .ahead
                .iter()
                .map(|g| AheadDto {
                    uid: g.occurrence.uid.clone(),
                    calendar: occurrences
                        .iter()
                        .find(|o| o.key == g.occurrence)
                        .and_then(|o| calendar_of(&o.origin)),
                    learn: occurrences
                        .iter()
                        .find(|o| o.key == g.occurrence)
                        .is_some_and(|o| offers_type(o, preps, &st.types)),
                    away: g.away,
                    chip: st.chip(&g.occurrence, now.date(), &details),
                    title: g.title.clone(),
                    date: g.occurrence.day.to_string(),
                    slot: SlotDto::of(g.when),
                    open: g.open_count(),
                    preparations: g
                        .preparations
                        .iter()
                        .map(|p| AheadPrepDto {
                            id: p.id.clone(),
                            title: p.title.clone(),
                            done: p.done,
                            hint: HintDto::of(p.hint),
                        })
                        .collect(),
                })
                .collect(),
            open: view.open_count(),
            sun: SunDto::of(&sun),
            lost: st.lost(now.date()),
        }
    }
}

/// Weekday as a number, Monday 0 (chrono's `Datelike` without importing it everywhere).
trait WeekdayFromMonday {
    fn weekday_from_monday(&self) -> u64;
}

impl WeekdayFromMonday for NaiveDate {
    fn weekday_from_monday(&self) -> u64 {
        chrono::Datelike::weekday(self)
            .num_days_from_monday()
            .into()
    }
}

fn minutes(t: NaiveTime) -> u32 {
    t.hour() * 60 + t.minute()
}

fn hhmm(t: NaiveTime) -> String {
    t.format("%H:%M").to_string()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayDto {
    /// Where the events come from: `example`, `phone` or `server`.
    pub source: &'static str,
    pub date: String,
    pub today: String,
    pub week_number: u32,
    pub week: Vec<WeekDayDto>,
    pub agenda: Vec<AgendaDto>,
    /// Morning, afternoon and evening with their free stretches.
    pub phases: Vec<PhaseDto>,
    pub due: Vec<DueDto>,
    pub ahead: Vec<AheadDto>,
    /// Open preparations under *Heute*.
    pub open: usize,
    pub sun: SunDto,
    /// Preparations whose event is no longer on its day, to ask where they belong; before all else.
    pub lost: Option<preps::LostDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekDayDto {
    pub date: String,
    /// The user has this day off; the bracket under such days begins and ends here.
    pub free: bool,
    pub free_begins: bool,
    pub free_ends: bool,
    pub sun: SunDto,
    pub open: usize,
    /// The day's appointments as one line each (`10:00 Projekt-Sync`), for the tooltip.
    pub agenda: Vec<String>,
    /// The day in the week list: appointments, free stretches, today the line for now.
    pub entries: Vec<SheetDto>,
    /// Which windows of the day are still free and not over. A day
    /// off fits like any other: nothing that rests meanwhile takes its time.
    pub fits: FitsDto,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FitsDto {
    pub morning: bool,
    pub afternoon: bool,
    pub evening: bool,
    pub whole_day: bool,
}

impl FitsDto {
    fn of(sun: &SunDay, day: NaiveDate, now: NaiveDateTime) -> Self {
        let ahead = |w: Window| day > now.date() || day == now.date() && w.is_ahead(now.time());
        let fits = |w: Window| ahead(w) && w.is_free(&sun.busy);
        Self {
            morning: fits(Window::Morning),
            afternoon: fits(Window::Afternoon),
            evening: fits(Window::Evening),
            whole_day: fits(Window::WholeDay),
        }
    }
}

#[derive(Serialize)]
pub struct PhaseDto {
    pub kind: &'static str,
    /// Nothing stands in it and nothing reaches into it.
    pub calm: bool,
    pub gaps: Vec<GapDto>,
}

#[derive(Serialize)]
pub struct GapDto {
    /// The index in `agenda` it stands before; `null` after the last one.
    pub before: Option<usize>,
    /// Minutes since midnight, past 1440 after midnight.
    pub from: u32,
    pub until: u32,
}

impl PhaseDto {
    fn of(phase: Phase, free: PhaseFree) -> Self {
        Self {
            kind: phase_name(phase),
            calm: free.calm,
            gaps: free
                .gaps
                .into_iter()
                .map(|g| GapDto {
                    before: g.before,
                    from: g.from,
                    until: g.until,
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
pub struct OutlookDto {
    /// Monday to Sunday each.
    pub weeks: Vec<Vec<WeekDayDto>>,
    /// Titles that occur so often here that they are nothing special.
    pub routine: Vec<String>,
    pub windows: Vec<WindowDto>,
}

#[derive(Serialize)]
pub struct WindowDto {
    /// `morning`, `afternoon`, `evening` or `wholeDay`, as in [`FitsDto`].
    pub kind: &'static str,
    pub from: String,
    pub until: String,
    /// Where *Termin hier* lays a new appointment.
    pub suggest: String,
}

impl WindowDto {
    fn of(w: Window) -> Self {
        Self {
            kind: window_name(w),
            from: hhmm(w.span().start),
            until: hhmm(w.span().end),
            suggest: hhmm(w.suggest()),
        }
    }
}

fn window_name(w: Window) -> &'static str {
    match w {
        Window::Morning => "morning",
        Window::Afternoon => "afternoon",
        Window::Evening => "evening",
        Window::WholeDay => "wholeDay",
    }
}

fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Morning => "morning",
        Phase::Afternoon => "afternoon",
        Phase::Evening => "evening",
    }
}

/// One line of a day in the week list.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SheetDto {
    Event {
        uid: String,
        /// The day it begins.
        date: String,
        title: String,
        slot: Option<SlotDto>,
        /// Its times on the day it begins: they name the occurrence.
        own: Option<SlotDto>,
        /// Address of its calendar; `null` for a birthday from the contacts.
        calendar: Option<String>,
        /// The colour of its calendar as `#rrggbb`, if known.
        color: Option<String>,
        birthday: bool,
        open: usize,
        past: bool,
        /// Its calendar rests because the user is free.
        paused: bool,
    },
    /// `HH:MM` to `HH:MM`.
    Free {
        from: String,
        until: String,
    },
    Now {
        time: String,
    },
}

impl SheetDto {
    fn of(entry: SheetEntry, day: NaiveDate, calendars: &[SourceCalendar]) -> Self {
        match entry {
            SheetEntry::Event {
                key,
                title,
                when,
                own,
                origin,
                open,
                past,
                paused,
            } => Self::Event {
                date: key.day.to_string(),
                uid: key.uid,
                title,
                slot: SlotDto::on(day, key.day, when),
                own: SlotDto::of(own),
                calendar: match &origin {
                    Origin::Calendar(address) => Some(address.clone()),
                    Origin::Contacts => None,
                },
                color: match &origin {
                    Origin::Calendar(address) => calendars
                        .iter()
                        .find(|c| &c.address == address)
                        .and_then(|c| c.color)
                        .map(|argb| format!("#{:06x}", argb & 0xff_ffff)),
                    Origin::Contacts => None,
                },
                birthday: origin == Origin::Contacts,
                open,
                past,
                paused,
            },
            SheetEntry::Free { from, until } => Self::Free {
                from: hhmm(from),
                until: hhmm(until),
            },
            SheetEntry::Now(at) => Self::Now { time: hhmm(at) },
        }
    }
}

/// `null` for all day, else start and end as `HH:MM`.
#[derive(Debug, Serialize)]
pub struct SlotDto {
    pub start: String,
    pub end: String,
}

impl SlotDto {
    fn of(when: When) -> Option<Self> {
        match when {
            When::AllDay => None,
            When::Timed { start, end } => Some(Self {
                start: hhmm(start),
                end: hhmm(end),
            }),
        }
    }

    /// The part on `day` of an event that begins on `first`; a whole day in its middle is all day.
    fn on(day: NaiveDate, first: NaiveDate, part: When) -> Option<Self> {
        Self::of(part).filter(|s| day == first || s.start != "00:00" || s.end != "23:59")
    }
}

#[derive(Serialize)]
pub struct AgendaDto {
    pub uid: String,
    /// The day it begins, and its times there: they name the occurrence.
    pub date: String,
    pub own: Option<SlotDto>,
    /// Its calendar rests because the user is free.
    pub paused: bool,
    /// Address of its calendar; `null` for a birthday from the contacts.
    pub calendar: Option<String>,
    pub title: String,
    pub slot: Option<SlotDto>,
    /// May be empty.
    pub place: String,
    /// When it ends, if that is on a later day; the slot then stops at midnight.
    pub later: Option<LaterDto>,
    pub past: bool,
    /// `morning`, `afternoon` or `evening`.
    pub phase: &'static str,
    /// What Daylet asks about it or offers for it.
    pub chip: Option<ChipDto>,
}

#[derive(Serialize)]
pub struct LaterDto {
    pub date: String,
    pub time: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DueDto {
    pub id: String,
    pub title: String,
    pub done: bool,
    /// UID of the event; with `event_date` the line it stands under on its day.
    pub uid: String,
    pub event: String,
    pub event_date: String,
    pub intended: bool,
}

#[derive(Serialize)]
pub struct AheadDto {
    pub uid: String,
    /// As in [`AgendaDto`].
    pub calendar: Option<String>,
    /// Ask in passing whether to remember this event as a type.
    pub learn: bool,
    /// The user is away then.
    pub away: bool,
    /// As in [`AgendaDto`]; a question also brings an event here that has no preparations.
    pub chip: Option<ChipDto>,
    pub title: String,
    pub date: String,
    pub slot: Option<SlotDto>,
    pub open: usize,
    pub preparations: Vec<AheadPrepDto>,
}

#[derive(Serialize)]
pub struct AheadPrepDto {
    pub id: String,
    pub title: String,
    pub done: bool,
    pub hint: HintDto,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HintDto {
    None,
    Intended { date: String },
    Possible,
    Lead { lead: &'static str },
}

impl HintDto {
    fn of(hint: AheadHint) -> Self {
        match hint {
            AheadHint::None => Self::None,
            AheadHint::Intended(d) => Self::Intended {
                date: d.to_string(),
            },
            AheadHint::Possible => Self::Possible,
            AheadHint::Lead(lead) => Self::Lead {
                lead: lead_name(lead),
            },
        }
    }
}

/// The address of its calendar, none for a birthday from the contacts.
fn calendar_of(origin: &Origin) -> Option<String> {
    match origin {
        Origin::Calendar(address) => Some(address.clone()),
        Origin::Contacts => None,
    }
}

fn source_name(events: Events) -> &'static str {
    match events {
        Events::Example => "example",
        Events::Phone => "phone",
        Events::Server => "server",
    }
}

/// The calendars for *Kalender, die zählen*.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarsDto {
    pub source: &'static str,
    pub calendars: Vec<CalendarDto>,
    /// How many birthdays the contacts bring, and whether they are shown.
    pub birthdays: usize,
    pub show_birthdays: bool,
}

#[derive(Serialize)]
pub struct CalendarDto {
    #[serde(flatten)]
    pub calendar: SourceCalendar,
    pub chosen: bool,
    /// It rests while the user is free.
    pub paused: bool,
}

fn lead_name(lead: Lead) -> &'static str {
    match lead {
        Lead::SameDay => "sameDay",
        Lead::DayBefore => "dayBefore",
        Lead::ThreeDays => "threeDays",
        Lead::OneWeek => "oneWeek",
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SunDto {
    /// Minutes since midnight.
    pub frame_start: u32,
    pub frame_end: u32,
    pub busy: Vec<[u32; 2]>,
    pub free_percent: i64,
    pub phrase: PhraseDto,
}

impl SunDto {
    fn of(sun: &daylet_core::SunDay) -> Self {
        Self {
            frame_start: minutes(sun.frame.start),
            frame_end: minutes(sun.frame.end),
            busy: sun
                .busy
                .iter()
                .map(|s| [minutes(s.start), minutes(s.end)])
                .collect(),
            free_percent: sun.free_percent,
            phrase: PhraseDto::of(sun.phrase),
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PhraseDto {
    WholeDay,
    MostlyFree,
    FreeFrom {
        from: String,
        part: &'static str,
    },
    FreeUntil {
        until: String,
        part: &'static str,
    },
    FreeBetween {
        from: String,
        until: String,
        part: &'static str,
    },
    Busy,
    DayOver,
}

impl PhraseDto {
    fn of(phrase: Phrase) -> Self {
        let part = |p: PartOfDay| match p {
            PartOfDay::Morning => "morning",
            PartOfDay::Afternoon => "afternoon",
            PartOfDay::Evening => "evening",
        };
        match phrase {
            Phrase::WholeDay => Self::WholeDay,
            Phrase::MostlyFree => Self::MostlyFree,
            Phrase::FreeFrom { from, part: p } => Self::FreeFrom {
                from: hhmm(from),
                part: part(p),
            },
            Phrase::FreeUntil { until, part: p } => Self::FreeUntil {
                until: hhmm(until),
                part: part(p),
            },
            Phrase::FreeBetween {
                from,
                until,
                part: p,
            } => Self::FreeBetween {
                from: hhmm(from),
                until: hhmm(until),
                part: part(p),
            },
            Phrase::Busy => Self::Busy,
            Phrase::DayOver => Self::DayOver,
        }
    }
}

enum TypeBefore {
    Updated(EventType),
    Deleted(usize, EventType),
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TypeEdit {
    /// Next lead step of one preparation.
    CycleLead {
        id: String,
        index: usize,
    },
    Remove {
        id: String,
        index: usize,
    },
    Add {
        id: String,
        title: String,
    },
    /// Rename an own type and update its keyword cues.
    Update {
        id: String,
        name: String,
        cues: Vec<String>,
    },
    /// Remove an own type (reversible via `undo_type`).
    Delete {
        id: String,
    },
    /// Take a catalog type over into the own ones.
    Copy {
        id: String,
    },
}

#[derive(Serialize)]
pub struct TypesDto {
    pub own: Vec<TypeDto>,
    pub catalog: Vec<TypeDto>,
}

#[derive(Serialize)]
pub struct TypeDto {
    pub id: String,
    pub name: String,
    /// The cues as words: „Kontakte“, keywords, calendars.
    pub cues: Vec<String>,
    pub preparations: Vec<TypePrepDto>,
}

impl TypeDto {
    fn of(t: &EventType) -> Self {
        Self {
            id: t.id.clone(),
            name: t.name.clone(),
            cues: t
                .cues
                .iter()
                .map(|c| match c {
                    Cue::Birthday => "Kontakte".to_string(),
                    Cue::Keyword(k) => k.clone(),
                    Cue::Calendar(c) => format!("Kalender {c}"),
                })
                .collect(),
            preparations: t.preparations.iter().map(TypePrepDto::of).collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TypePrepDto {
    pub title: String,
    pub lead: &'static str,
}

impl TypePrepDto {
    fn of(p: &TypePreparation) -> Self {
        Self {
            title: p.title.clone(),
            lead: lead_name(p.lead),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chip::ChipAnswer;

    #[test]
    fn the_example_today_has_three_open_preparations() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let data = Data::example(today);
        let noon = today.and_hms_opt(12, 0, 0).unwrap();
        assert_eq!(data.open_today(noon), 3);
        let dto = data.day(today, noon);
        assert_eq!(dto.week.len(), 7);
        assert_eq!(dto.week_number, 51);
        assert_eq!(dto.agenda.len(), 2);
    }

    fn lea(today: NaiveDate) -> OccurrenceKey {
        OccurrenceKey::new("lea", today + Days::new(3))
    }

    fn all_of_it() -> ChipAnswer {
        ChipAnswer {
            fits: true,
            chosen: vec![0, 1],
            ..ChipAnswer::default()
        }
    }

    #[test]
    fn lea_is_asked_about_and_the_answer_brings_her_preparations() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let data = Data::example(today);
        let noon = today.and_hms_opt(12, 0, 0).unwrap();
        let asked = |day: NaiveDate| -> Vec<String> {
            let ahead = data.day(day, noon).ahead.into_iter();
            ahead
                .filter(|g| g.chip.as_ref().is_some_and(|c| c.open))
                .map(|g| g.title)
                .collect()
        };
        assert_eq!(asked(today), ["Leas Geburtstag"]);
        data.answer_chip(&lea(today), &all_of_it(), noon).unwrap();
        let dto = data.day(today, noon);
        let her = dto.ahead.iter().find(|g| g.uid == "lea").unwrap();
        assert_eq!(her.open, 2);
        assert!(asked(today).is_empty());
        // the car workshop needs the catalog type first, and it is for the day itself
        data.edit_type(TypeEdit::Copy { id: "c-car".into() })
            .unwrap();
        assert!(asked(today + Days::new(5)).is_empty());
        let there = data.day(today + Days::new(6), noon);
        assert!(there.agenda[0].chip.as_ref().is_some_and(|c| c.open));
    }

    #[test]
    fn adding_to_an_untyped_event_offers_to_learn_it() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let data = Data::example(today);
        let noon = today.and_hms_opt(12, 0, 0).unwrap();
        let dinner = |d: &DayDto| d.ahead.iter().find(|g| g.uid == "dinner").map(|g| g.learn);
        // its shadow (three days ahead) reaches the day after tomorrow
        assert_eq!(dinner(&data.day(today, noon)), None);
        let later = today + Days::new(2);
        assert_eq!(dinner(&data.day(later, noon)), Some(true));
        let k = OccurrenceKey::new("dinner", today + Days::new(5));
        data.add_preparation(&k, "Geschenkpapier kaufen").unwrap();
        data.learn_type(&k).unwrap();
        assert_eq!(dinner(&data.day(later, noon)), Some(false));
        assert_eq!(data.types().own.last().unwrap().preparations.len(), 3);
    }

    #[test]
    fn changes_survive_a_restart_and_wait_for_sync() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let noon = today.and_hms_opt(12, 0, 0).unwrap();
        let dir = std::env::temp_dir().join(format!("daylet-view-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = Data::open(&dir, today, Events::Example).unwrap();
        // the example was placed, but is nothing to sync
        assert_eq!(first.open_today(noon), 3);
        let id = first.day(today, noon).due[0].id.clone();
        first.preparation(&id, |p| p.done = true).unwrap();
        let no = ChipAnswer::default();
        first.answer_chip(&lea(today), &no, noon).unwrap();
        first
            .edit_type(TypeEdit::Copy { id: "c-car".into() })
            .unwrap();
        drop(first);

        let again = Data::open(&dir, today, Events::Example).unwrap();
        assert_eq!(again.open_today(noon), 2);
        assert!(again.chip(&lea(today), noon).is_none());
        assert_eq!(again.types().own.len(), 5);
        let queue = Store::open_in(&dir).unwrap().pending().unwrap();
        let kinds: Vec<Kind> = queue.iter().map(|p| p.kind).collect();
        assert_eq!(kinds, [Kind::Preparation, Kind::Dismissed, Kind::Type]);
        drop(again);

        // the next day the entries of the past day are gone, the example is not placed again
        let tomorrow = today.succ_opt().unwrap();
        let later = Data::open(&dir, tomorrow, Events::Example).unwrap();
        let st = later.state();
        assert!(st.preparations.iter().all(|p| p.occurrence.day >= tomorrow));
        assert!(!st.preparations.is_empty());
        drop(st);
        drop(later);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_phone_brings_its_calendars_and_the_choice_is_kept() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let noon = today.and_hms_opt(12, 0, 0).unwrap();
        let dir = std::env::temp_dir().join(format!("daylet-phone-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let phone = r#"{"from":"2026-12-14","to":"2027-01-31",
            "calendars":[{"address":"/dav/privat/","name":"Privat"},{"address":"android:7","name":"Arbeit"}],
            "events":[
              {"uid":"a1","calendar":"/dav/privat/","title":"Zahnarzt","date":"2026-12-18","start":"14:30","end":"15:30"},
              {"uid":"w1","calendar":"android:7","title":"Projekt-Sync","date":"2026-12-18","start":"10:00","end":"11:00"}],
            "birthdays":[{"uid":"lea","name":"Lea","date":"--12-19"}]}"#;

        let data = Data::open(&dir, today, Events::Phone).unwrap();
        // no example events and preparations, but the example's types
        assert!(data.day(today, noon).agenda.is_empty());
        assert_eq!(data.day(today, noon).source, "phone");
        assert_eq!(data.types().own.len(), 4);
        data.set_phone(phone).unwrap();
        assert_eq!(data.day(today, noon).agenda.len(), 2);
        // the dentist is recognised by its keyword, after it Lea as a birthday from the contacts
        let day = data.day(today, noon);
        let dentist = day.agenda[1].chip.as_ref().unwrap();
        assert_eq!(dentist.type_name.as_deref(), Some("Arzttermin"));
        let lea = &day.ahead[0];
        assert_eq!(lea.title, "Lea hat Geburtstag");
        let reason = &lea.chip.as_ref().unwrap().reason;
        assert!(matches!(reason, Some(chip::ReasonDto::Contacts)));

        data.choose_calendar("android:7", false).unwrap();
        assert_eq!(data.day(today, noon).agenda.len(), 1);
        assert!(data.choose_calendar("/dav/privat/", false).is_err());
        let cals = data.calendars().calendars;
        assert_eq!((cals[0].chosen, cals[1].chosen), (true, false));
        drop(data);

        let again = Data::open(&dir, today, Events::Phone).unwrap();
        again.set_phone(phone).unwrap();
        assert_eq!(again.day(today, noon).agenda[0].title, "Zahnarzt");
        again.choose_calendar("android:7", true).unwrap();
        // all chosen again: stored as "all", so new calendars count too
        assert_eq!(again.state().settings.calendars, Vec::<String>::new());
        assert!(Data::example(today).set_phone(phone).is_err());
        drop(again);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The shape both frontends read (`desktop/src/lib/types.ts`, the Kotlin classes of the app).
    #[test]
    fn connecting_an_account_replaces_the_example() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let now = today.and_hms_opt(8, 0, 0).unwrap();
        let store = Store::in_memory().unwrap();
        let data = Data::with_store(store, today, Events::Example).unwrap();
        assert!(data.open_today(now) > 0);
        let source = |address: &str| -> SourceData {
            serde_json::from_value(serde_json::json!({
                "from": "2026-12-01", "to": "2027-01-31",
                "calendars": [{"address": address, "name": "Privat"}, {"address": "/b/", "name": "B"}],
                "events": [{"uid": "u", "calendar": address, "title": "Friseur",
                            "date": "2026-12-16", "start": "10:00", "end": "11:00"}],
                "birthdays": [{"uid": "c", "name": "Lea", "date": "--12-16"}],
            }))
            .unwrap()
        };
        data.connect(source("/a/"), today).unwrap();
        let titles = || -> Vec<String> {
            let agenda = data.day(today, now).agenda;
            agenda.into_iter().map(|a| a.title).collect()
        };
        assert_eq!(titles().len(), 2, "{:?}", titles());
        assert_eq!(data.open_today(now), 0);
        data.choose_birthdays(false).unwrap();
        assert_eq!(titles(), ["Friseur"]);
        // only a calendar of the next account is chosen away: there all count again
        data.choose_calendar("/b/", false).unwrap();
        data.connect(source("/c/"), today).unwrap();
        assert!(data.calendars().calendars.iter().all(|c| c.chosen));
        assert_eq!(titles(), ["Friseur"]);
        data.disconnect(today);
        assert_eq!(data.day(today, now).source, "example");
        assert!(titles().contains(&"Zahnarzt".to_string()));
        assert_eq!(data.open_today(now), 0);
    }

    #[test]
    fn the_json_keeps_its_shape() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let data = Data::example(today);
        let noon = today.and_hms_opt(12, 0, 0).unwrap();
        let json = serde_json::to_value(data.day(today, noon)).unwrap();
        assert_eq!(json["weekNumber"], 51);
        assert_eq!(json["due"][0]["eventDate"], "2026-12-16");
        assert_eq!(json["agenda"][0]["slot"]["start"], "10:00");
        assert_eq!(json["agenda"][0]["uid"], "sync");
        assert_eq!(json["agenda"][0]["place"], "");
        assert!(json["agenda"][0]["later"].is_null());
        assert_eq!(json["due"][0]["uid"], "dentist");
        assert_eq!(json["sun"]["phrase"]["kind"], "freeFrom");
        assert!(json["agenda"][0]["chip"].is_null());
        // the bin is due today and stands there only
        assert_eq!(json["due"][1]["uid"], "trash");
        let lea = &json["ahead"][0]["chip"];
        assert_eq!(lea["reason"]["kind"], "contacts");
        assert_eq!(lea["typeName"], "Geburtstag");
        assert_eq!(lea["open"], true);
        assert_eq!(lea["preparations"][0]["lead"], "oneWeek");
        assert_eq!(lea["actions"][0], "celebrate");
        assert!(lea["span"].is_null() && lea["during"].is_array());
        let wed = &json["week"][2]["entries"];
        assert_eq!(wed[0]["kind"], "event");
        assert_eq!(wed[0]["title"], "Projekt-Sync");
        assert!(wed[0]["calendar"].is_string());
        assert_eq!(wed[1]["kind"], "now");
        assert_eq!(wed[1]["time"], "12:00");
        assert_eq!(wed[2]["kind"], "free");
        assert_eq!(wed[2]["until"], "14:30");
        let edit: TypeEdit =
            serde_json::from_str(r#"{"kind":"cycleLead","id":"t-doc","index":0}"#).unwrap();
        assert!(data.edit_type(edit).is_ok());
    }

    #[test]
    fn the_outlook_covers_whole_weeks() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let data = Data::example(today);
        let noon = today.and_hms_opt(12, 0, 0).unwrap();
        let json = serde_json::to_value(data.outlook(today, 3, noon)).unwrap();
        assert_eq!(json["weeks"].as_array().unwrap().len(), 3);
        assert_eq!(json["weeks"][0][0]["date"], "2026-12-14");
        // over, so nothing fits any more
        assert_eq!(json["weeks"][0][0]["fits"]["wholeDay"], false);
        // the appointment at ten takes the morning, not the evening
        assert_eq!(json["weeks"][0][2]["fits"]["morning"], false);
        assert_eq!(json["weeks"][0][2]["fits"]["evening"], true);
        // what is over today does not fit any more, free or not
        let fits = |day: u32, hour| {
            let now = today.and_hms_opt(hour, 30, 0).unwrap();
            let json = serde_json::to_value(data.outlook(today, 1, now)).unwrap();
            json["weeks"][0][day as usize - 14]["fits"].clone()
        };
        assert_eq!(fits(16, 21)["evening"], true);
        assert_eq!(fits(16, 22)["evening"], false);
        assert_eq!(fits(16, 22)["wholeDay"], false);
        assert_eq!(fits(20, 22)["wholeDay"], true);
        assert_eq!(json["windows"][2]["suggest"], "18:30");
        assert!(json["routine"].is_array());
        let day = serde_json::to_value(data.day(today, noon)).unwrap();
        assert_eq!(day["agenda"][0]["phase"], "morning");
    }

    #[test]
    fn type_edits() {
        let data = Data::example(NaiveDate::from_ymd_opt(2026, 12, 16).unwrap());
        data.edit_type(TypeEdit::CycleLead {
            id: "t-doc".into(),
            index: 0,
        })
        .unwrap();
        data.edit_type(TypeEdit::Add {
            id: "t-doc".into(),
            title: "Fragen notieren".into(),
        })
        .unwrap();
        let doc = data
            .types()
            .own
            .into_iter()
            .find(|t| t.id == "t-doc")
            .unwrap();
        assert_eq!(doc.preparations[0].lead, "dayBefore");
        assert_eq!(doc.preparations[1].title, "Fragen notieren");
        assert!(
            data.edit_type(TypeEdit::Copy { id: "nope".into() })
                .is_err()
        );
        assert_eq!(data.types().catalog.len(), 3);

        // T65: rename, update cues, delete, and undo.
        data.edit_type(TypeEdit::Update {
            id: "t-doc".into(),
            name: "Praxis".into(),
            cues: vec!["Zahnarzt".into(), "Hausarzt".into(), "zahnarzt".into()],
        })
        .unwrap();
        let renamed = data
            .types()
            .own
            .into_iter()
            .find(|t| t.id == "t-doc")
            .unwrap();
        assert_eq!(renamed.name, "Praxis");
        assert_eq!(renamed.cues, vec!["Zahnarzt", "Hausarzt"]);
        data.undo_type().unwrap();
        let restored = data
            .types()
            .own
            .into_iter()
            .find(|t| t.id == "t-doc")
            .unwrap();
        assert_eq!(restored.name, "Arzttermin");

        data.edit_type(TypeEdit::Delete { id: "t-doc".into() })
            .unwrap();
        assert!(data.types().own.iter().all(|t| t.id != "t-doc"));
        data.undo_type().unwrap();
        assert!(data.types().own.iter().any(|t| t.id == "t-doc"));
    }
}
