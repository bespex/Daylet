//! The bridge to the core: what the webview gets for a day, as JSON. Until the calendar is
//! connected (umsetzung.md step 4) the data are the example of the click dummy, placed around
//! today, held in memory; ticking a preparation changes them until the app ends.

use std::sync::Mutex;

use chrono::{Days, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use daylet_core::{
    AheadHint, DayFrame, Lead, Occurrence, OccurrenceKey, Origin, PartOfDay, Phrase, Preparation,
    When, day_view, sun_day,
};
use serde::Serialize;
use tauri::{AppHandle, Manager};

/// Occurrences and preparations Daylet knows about.
pub struct Data {
    occurrences: Vec<Occurrence>,
    preparations: Mutex<Vec<Preparation>>,
    frame: DayFrame,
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
            prep("g1", key("lea", 3), "Geschenk besorgen", Lead::OneWeek),
            prep(
                "g2",
                key("lea", 3),
                "Glückwunsch vorbereiten",
                Lead::SameDay,
            ),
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
        Self {
            occurrences,
            preparations: Mutex::new(preparations),
            frame: DayFrame::default(),
        }
    }

    fn preparations(&self) -> std::sync::MutexGuard<'_, Vec<Preparation>> {
        self.preparations.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Open preparations under *Heute* today: the dot on the tray icon.
    pub fn open_today(&self, now: NaiveDateTime) -> usize {
        day_view(now.date(), now, &self.occurrences, &self.preparations()).open_count()
    }

    fn day(&self, day: NaiveDate, now: NaiveDateTime) -> DayDto {
        let preps = self.preparations();
        let view = day_view(day, now, &self.occurrences, &preps);
        let sun = sun_day(day, self.frame, now, &self.occurrences);
        let week_start = day
            .checked_sub_days(Days::new(day.weekday_from_monday()))
            .unwrap_or(day);
        let week = (0..7)
            .filter_map(|i| week_start.checked_add_days(Days::new(i)))
            .map(|d| {
                let v = day_view(d, now, &self.occurrences, &preps);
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

/// Tick or untick a preparation.
#[tauri::command]
pub fn toggle_preparation(app: AppHandle, id: String) -> Result<(), String> {
    {
        let data = app.state::<Data>();
        let mut preps = data.preparations();
        let p = preps
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("unknown preparation {id}"))?;
        p.done = !p.done;
    }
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
    {
        let data = app.state::<Data>();
        let mut preps = data.preparations();
        let p = preps
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("unknown preparation {id}"))?;
        p.intended = intended;
    }
    crate::tray::refresh(&app);
    Ok(())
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
}
