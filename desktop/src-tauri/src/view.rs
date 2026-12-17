//! The bridge to the core: what the webview gets for a day, as JSON. Until the calendar is
//! connected (umsetzung.md step 4) the data are the example of the click dummy, placed around
//! today, held in memory; ticking, accepting and editing types change them until the app ends.

use std::collections::HashSet;
use std::sync::Mutex;

use chrono::{Days, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use daylet_core::{
    AheadHint, Cue, DayFrame, EventType, Lead, Occurrence, OccurrenceKey, Origin, PartOfDay,
    Phrase, Preparation, Reason, TypePreparation, When, accept, day_view, offers_type, suggestions,
    sun_day, type_from_event, types::preparation_id,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

/// Occurrences and what Daylet keeps about them.
pub struct Data {
    occurrences: Vec<Occurrence>,
    state: Mutex<State>,
    frame: DayFrame,
}

/// What the user changes: preparations, own types, ignored suggestions. The catalog is read-only.
struct State {
    preparations: Vec<Preparation>,
    types: Vec<EventType>,
    catalog: Vec<EventType>,
    dismissed: HashSet<OccurrenceKey>,
    next_id: u32,
}

impl State {
    fn new_id(&mut self, prefix: &str) -> String {
        self.next_id += 1;
        format!("{prefix}-{}", self.next_id)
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
            occurrences,
            state: Mutex::new(State {
                preparations,
                types,
                catalog,
                dismissed: HashSet::new(),
                next_id: 0,
            }),
            frame: DayFrame::default(),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn occurrence(&self, key: &OccurrenceKey) -> Result<&Occurrence, String> {
        self.occurrences
            .iter()
            .find(|o| &o.key == key)
            .ok_or_else(|| format!("unknown event {}@{}", key.uid, key.day))
    }

    /// Open preparations under *Heute* today: the dot on the tray icon.
    pub fn open_today(&self, now: NaiveDateTime) -> usize {
        day_view(
            now.date(),
            now,
            &self.occurrences,
            &self.state().preparations,
        )
        .open_count()
    }

    fn preparation(&self, id: &str, change: impl FnOnce(&mut Preparation)) -> Result<(), String> {
        let mut st = self.state();
        let p = st
            .preparations
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("unknown preparation {id}"))?;
        change(p);
        Ok(())
    }

    fn suggestion(&self, today: NaiveDate) -> Option<daylet_core::Suggestion> {
        let st = self.state();
        suggestions(
            today,
            &self.occurrences,
            &st.preparations,
            &st.types,
            &st.dismissed,
        )
        .into_iter()
        .next()
    }

    fn accept(
        &self,
        key: &OccurrenceKey,
        chosen: &[usize],
        today: NaiveDate,
    ) -> Result<(), String> {
        let s = self
            .suggestion(today)
            .filter(|s| &s.occurrence == key)
            .ok_or("this suggestion is no longer there")?;
        let new = accept(&s, chosen);
        if new.is_empty() {
            return Err("nothing chosen".into());
        }
        self.state().preparations.extend(new);
        Ok(())
    }

    fn dismiss(&self, key: OccurrenceKey, dismissed: bool) {
        let mut st = self.state();
        if dismissed {
            st.dismissed.insert(key);
        } else {
            st.dismissed.remove(&key);
        }
    }

    /// A freely typed preparation for an event (*+* under *Voraus*); lead *am Tag*.
    fn add_preparation(&self, key: &OccurrenceKey, title: &str) -> Result<(), String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("empty title".into());
        }
        self.occurrence(key)?;
        let mut st = self.state();
        let mut id = preparation_id(key, title);
        if st.preparations.iter().any(|p| p.id == id) {
            id = st.new_id(&id);
        }
        st.preparations
            .push(Preparation::new(id, key.clone(), title, Lead::SameDay));
        Ok(())
    }

    /// *Als Typ merken*.
    fn learn_type(&self, key: &OccurrenceKey) -> Result<(), String> {
        let occ = self.occurrence(key)?.clone();
        let mut st = self.state();
        let id = st.new_id("t");
        let learned = type_from_event(id, &occ, &st.preparations);
        st.types.push(learned);
        Ok(())
    }

    fn types(&self) -> TypesDto {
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

    fn edit_type(&self, edit: TypeEdit) -> Result<(), String> {
        let mut st = self.state();
        if let TypeEdit::Copy { id } = &edit {
            let t = st
                .catalog
                .iter()
                .find(|t| &t.id == id)
                .cloned()
                .ok_or_else(|| format!("unknown catalog type {id}"))?;
            let new_id = st.new_id("t");
            st.types.push(EventType { id: new_id, ..t });
            return Ok(());
        }
        let id = match &edit {
            TypeEdit::CycleLead { id, .. }
            | TypeEdit::Remove { id, .. }
            | TypeEdit::Add { id, .. } => id.clone(),
            TypeEdit::Copy { .. } => unreachable!(),
        };
        let t = st
            .types
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| format!("unknown type {id}"))?;
        match edit {
            TypeEdit::CycleLead { index, .. } => {
                let p = t.preparations.get_mut(index).ok_or("no such preparation")?;
                p.lead = p.lead.next();
            }
            TypeEdit::Remove { index, .. } => {
                if index < t.preparations.len() {
                    t.preparations.remove(index);
                }
            }
            TypeEdit::Add { title, .. } => {
                let title = title.trim();
                if title.is_empty() {
                    return Err("empty title".into());
                }
                t.preparations
                    .push(TypePreparation::new(title, Lead::SameDay));
            }
            TypeEdit::Copy { .. } => {}
        }
        Ok(())
    }

    fn day(&self, day: NaiveDate, now: NaiveDateTime) -> DayDto {
        let suggestion = self.suggestion(now.date()).map(|s| SuggestionDto::of(&s));
        let st = self.state();
        let preps = &st.preparations;
        let view = day_view(day, now, &self.occurrences, preps);
        let sun = sun_day(day, self.frame, now, &self.occurrences);
        let week_start = day
            .checked_sub_days(Days::new(day.weekday_from_monday()))
            .unwrap_or(day);
        let week = (0..7)
            .filter_map(|i| week_start.checked_add_days(Days::new(i)))
            .map(|d| {
                let v = day_view(d, now, &self.occurrences, preps);
                WeekDayDto {
                    date: d.to_string(),
                    sun: SunDto::of(&sun_day(d, self.frame, now, &self.occurrences)),
                    open: v.open_count(),
                    agenda: v
                        .agenda
                        .iter()
                        .map(|a| match a.when {
                            When::AllDay => a.title.clone(),
                            When::Timed { start, .. } => format!("{} {}", hhmm(start), a.title),
                        })
                        .collect(),
                }
            })
            .collect();
        DayDto {
            date: day.to_string(),
            today: now.date().to_string(),
            week_number: chrono::Datelike::iso_week(&day).week(),
            week,
            agenda: view
                .agenda
                .iter()
                .map(|a| AgendaDto {
                    title: a.title.clone(),
                    slot: SlotDto::of(a.when),
                    past: a.past,
                })
                .collect(),
            due: view
                .due
                .iter()
                .map(|e| DueDto {
                    id: e.id.clone(),
                    title: e.title.clone(),
                    done: e.done,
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
                    learn: self
                        .occurrences
                        .iter()
                        .find(|o| o.key == g.occurrence)
                        .is_some_and(|o| offers_type(o, preps, &st.types)),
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
            suggestion,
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
    date: String,
    today: String,
    week_number: u32,
    week: Vec<WeekDayDto>,
    agenda: Vec<AgendaDto>,
    due: Vec<DueDto>,
    ahead: Vec<AheadDto>,
    /// Open preparations under *Heute*.
    open: usize,
    sun: SunDto,
    /// The one suggestion card, if any (from today on).
    suggestion: Option<SuggestionDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WeekDayDto {
    date: String,
    sun: SunDto,
    open: usize,
    /// The day's appointments as one line each (`10:00 Projekt-Sync`), for the tooltip.
    agenda: Vec<String>,
}

/// `null` for all day, else start and end as `HH:MM`.
#[derive(Serialize)]
struct SlotDto {
    start: String,
    end: String,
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
}

#[derive(Serialize)]
struct AgendaDto {
    title: String,
    slot: Option<SlotDto>,
    past: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DueDto {
    id: String,
    title: String,
    done: bool,
    event: String,
    event_date: String,
    intended: bool,
}

#[derive(Serialize)]
struct AheadDto {
    uid: String,
    /// Ask in passing whether to remember this event as a type.
    learn: bool,
    title: String,
    date: String,
    slot: Option<SlotDto>,
    open: usize,
    preparations: Vec<AheadPrepDto>,
}

#[derive(Serialize)]
struct AheadPrepDto {
    id: String,
    title: String,
    done: bool,
    hint: HintDto,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum HintDto {
    None,
    Intended { date: String },
    DueOnDay,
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
            AheadHint::DueOnDay => Self::DueOnDay,
            AheadHint::Possible => Self::Possible,
            AheadHint::Lead(lead) => Self::Lead {
                lead: lead_name(lead),
            },
        }
    }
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
struct SunDto {
    /// Minutes since midnight.
    frame_start: u32,
    frame_end: u32,
    busy: Vec<[u32; 2]>,
    free_percent: i64,
    phrase: PhraseDto,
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
enum PhraseDto {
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

fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

/// The view of a day (`YYYY-MM-DD`), or of today.
#[tauri::command]
pub fn day(app: AppHandle, date: Option<String>) -> Result<DayDto, String> {
    let now = now();
    let day = match date {
        Some(d) => d.parse().map_err(|e| format!("{d}: {e}"))?,
        None => now.date(),
    };
    Ok(app.state::<Data>().day(day, now))
}

fn key(uid: String, date: &str) -> Result<OccurrenceKey, String> {
    Ok(OccurrenceKey::new(
        uid,
        date.parse().map_err(|e| format!("{date}: {e}"))?,
    ))
}

/// Tick or untick a preparation.
#[tauri::command]
pub fn toggle_preparation(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<Data>().preparation(&id, |p| p.done = !p.done)?;
    crate::tray::refresh(&app);
    Ok(())
}

/// Resolve a preparation for a day (*↑*), or take the resolution back (`date` empty).
#[tauri::command]
pub fn intend_preparation(app: AppHandle, id: String, date: Option<String>) -> Result<(), String> {
    let intended = match date {
        Some(d) => Some(d.parse().map_err(|e| format!("{d}: {e}"))?),
        None => None,
    };
    app.state::<Data>()
        .preparation(&id, |p| p.intended = intended)?;
    crate::tray::refresh(&app);
    Ok(())
}

/// Accept the suggestion for an event with the chosen preparations (indices).
#[tauri::command]
pub fn accept_suggestion(
    app: AppHandle,
    uid: String,
    date: String,
    chosen: Vec<usize>,
) -> Result<(), String> {
    app.state::<Data>()
        .accept(&key(uid, &date)?, &chosen, now().date())?;
    crate::tray::refresh(&app);
    Ok(())
}

/// Ignore the suggestion for an event, or take that back (`dismissed: false`, the undo).
#[tauri::command]
pub fn dismiss_suggestion(
    app: AppHandle,
    uid: String,
    date: String,
    dismissed: bool,
) -> Result<(), String> {
    app.state::<Data>().dismiss(key(uid, &date)?, dismissed);
    Ok(())
}

/// A freely typed preparation for an event.
#[tauri::command]
pub fn add_preparation(
    app: AppHandle,
    uid: String,
    date: String,
    title: String,
) -> Result<(), String> {
    app.state::<Data>()
        .add_preparation(&key(uid, &date)?, &title)?;
    crate::tray::refresh(&app);
    Ok(())
}

/// Remember an event as a type, with its preparations.
#[tauri::command]
pub fn learn_type(app: AppHandle, uid: String, date: String) -> Result<(), String> {
    app.state::<Data>().learn_type(&key(uid, &date)?)
}

/// Own types and the catalog types not taken over yet.
#[tauri::command]
pub fn types(app: AppHandle) -> TypesDto {
    app.state::<Data>().types()
}

/// Change an own type or take a catalog type over.
#[tauri::command]
pub fn edit_type(app: AppHandle, edit: TypeEdit) -> Result<(), String> {
    app.state::<Data>().edit_type(edit)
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
    /// Take a catalog type over into the own ones.
    Copy {
        id: String,
    },
}

#[derive(Serialize)]
pub struct TypesDto {
    own: Vec<TypeDto>,
    catalog: Vec<TypeDto>,
}

#[derive(Serialize)]
struct TypeDto {
    id: String,
    name: String,
    /// The cues as words: „Kontakte“, keywords, calendars.
    cues: Vec<String>,
    preparations: Vec<TypePrepDto>,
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
            preparations: t
                .preparations
                .iter()
                .map(|p| TypePrepDto {
                    title: p.title.clone(),
                    lead: lead_name(p.lead),
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
struct TypePrepDto {
    title: String,
    lead: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SuggestionDto {
    uid: String,
    date: String,
    title: String,
    type_name: String,
    reason: ReasonDto,
    preparations: Vec<TypePrepDto>,
}

impl SuggestionDto {
    fn of(s: &daylet_core::Suggestion) -> Self {
        Self {
            uid: s.occurrence.uid.clone(),
            date: s.occurrence.day.to_string(),
            title: s.title.clone(),
            type_name: s.type_name.clone(),
            reason: match &s.reason {
                Reason::Contacts => ReasonDto::Contacts,
                Reason::Calendar(c) => ReasonDto::Calendar {
                    calendar: c.clone(),
                },
                Reason::Keyword(k) => ReasonDto::Keyword { word: k.clone() },
            },
            preparations: s
                .preparations
                .iter()
                .map(|p| TypePrepDto {
                    title: p.title.clone(),
                    lead: lead_name(p.lead),
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum ReasonDto {
    Contacts,
    Calendar { calendar: String },
    Keyword { word: String },
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn lea_is_suggested_and_accepting_moves_her_under_voraus() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let data = Data::example(today);
        let noon = today.and_hms_opt(12, 0, 0).unwrap();
        let s = data.suggestion(today).unwrap();
        assert_eq!(s.title, "Leas Geburtstag");
        assert_eq!(s.reason, Reason::Contacts);
        data.accept(&s.occurrence, &[0, 1], today).unwrap();
        let dto = data.day(today, noon);
        assert!(dto.ahead.iter().any(|g| g.uid == "lea"));
        // next: the car workshop needs the catalog type first, so nothing more for now
        assert!(dto.suggestion.is_none());
        data.edit_type(TypeEdit::Copy { id: "c-car".into() })
            .unwrap();
        assert_eq!(
            data.suggestion(today).unwrap().title,
            "Reifenwechsel Werkstatt"
        );
    }

    #[test]
    fn a_dismissed_suggestion_comes_back_with_undo() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let data = Data::example(today);
        let k = data.suggestion(today).unwrap().occurrence;
        data.dismiss(k.clone(), true);
        assert!(data.suggestion(today).is_none());
        data.dismiss(k, false);
        assert!(data.suggestion(today).is_some());
    }

    #[test]
    fn adding_to_an_untyped_event_offers_to_learn_it() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let data = Data::example(today);
        let noon = today.and_hms_opt(12, 0, 0).unwrap();
        let dinner = |d: &DayDto| d.ahead.iter().find(|g| g.uid == "dinner").map(|g| g.learn);
        assert_eq!(dinner(&data.day(today, noon)), Some(true));
        let k = OccurrenceKey::new("dinner", today + Days::new(5));
        data.add_preparation(&k, "Geschenkpapier kaufen").unwrap();
        data.learn_type(&k).unwrap();
        assert_eq!(dinner(&data.day(today, noon)), Some(false));
        assert_eq!(data.types().own.last().unwrap().preparations.len(), 3);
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
    }
}
