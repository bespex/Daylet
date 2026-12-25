//! The Tauri commands: the webview asks, `daylet-view` answers (the same data the Android app
//! gets). Changes are told to every window (`events-changed`) and to the
//! tray dot.

use chrono::{Local, NaiveDateTime};
use daylet_view::absence::SpanDto;
use daylet_view::chip::{ChipAnswer, ChipDto, PersonDto, ReachDto};
use daylet_view::edit::DayChoiceDto;
use daylet_view::free::FreeTimeDto;
use daylet_view::preps::{PreparationChange, PreparationDto, parse_lead};
use daylet_view::rounds::RoundDto;
use daylet_view::{Absence, Data, DayDto, OutlookDto, TypeEdit, TypesDto, key, parse_date};
use tauri::{AppHandle, Manager};

fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

/// Non-empty if the local database could not be opened at startup and edits won't be saved.
#[tauri::command]
pub fn storage_error(app: AppHandle) -> Option<String> {
    app.state::<crate::StorageError>().0.clone()
}

/// The view of a day (`YYYY-MM-DD`), or of today.
#[tauri::command]
pub fn day(app: AppHandle, date: Option<String>) -> Result<DayDto, String> {
    let now = now();
    let day = match date {
        Some(d) => parse_date(&d)?,
        None => now.date(),
    };
    Ok(app.state::<Data>().day(day, now))
}

/// The days of the month a date lies in, with their free time: to choose any day.
#[tauri::command]
pub fn month(app: AppHandle, date: String) -> Result<Vec<DayChoiceDto>, String> {
    Ok(app.state::<Data>().month(parse_date(&date)?, now()))
}

/// `weeks` weeks from the one `start` lies in, for the planner.
#[tauri::command]
pub fn outlook(app: AppHandle, start: String, weeks: u32) -> Result<OutlookDto, String> {
    let start = parse_date(&start)?;
    Ok(app.state::<Data>().outlook(start, weeks.min(53), now()))
}

/// Tick or untick a preparation.
#[tauri::command]
pub fn toggle_preparation(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<Data>().preparation(&id, |p| p.done = !p.done)?;
    crate::account::tell(&app);
    Ok(())
}

/// Resolve a preparation for a day (*↑*), or take the resolution back (`date` empty).
#[tauri::command]
pub fn intend_preparation(app: AppHandle, id: String, date: Option<String>) -> Result<(), String> {
    let intended = match date {
        Some(d) => Some(parse_date(&d)?),
        None => None,
    };
    app.state::<Data>()
        .preparation(&id, |p| p.intended = intended)?;
    crate::account::tell(&app);
    Ok(())
}

/// The chip of an event, for its sheet; nothing if it has none.
#[tauri::command]
pub fn event_chip(app: AppHandle, uid: String, date: String) -> Result<Option<ChipDto>, String> {
    Ok(app.state::<Data>().chip(&key(uid, &date)?, now()))
}

/// Whom one can call or write to about an event, from the address books as read last.
#[tauri::command]
pub fn chip_people(app: AppHandle, uid: String, date: String) -> Result<ReachDto, String> {
    let people = crate::account::cards(&app)
        .contacts()
        .into_iter()
        .map(|c| PersonDto {
            // as `dav::birthdays` calls one without a UID
            uid: c.uid.unwrap_or_else(|| {
                let date = c.birthday.as_deref().unwrap_or_default();
                format!("{}@{date}", c.name)
            }),
            name: c.name,
            organization: c.organization,
            addresses: c.addresses,
            phones: c.phones,
            emails: c.emails,
        })
        .collect();
    Ok(app.state::<Data>().reach(&key(uid, &date)?, people))
}

/// Answer the chip of an event, all at once.
#[tauri::command]
pub fn answer_chip(
    app: AppHandle,
    uid: String,
    date: String,
    answer: ChipAnswer,
) -> Result<(), String> {
    app.state::<Data>()
        .answer_chip(&key(uid, &date)?, &answer, now())?;
    crate::account::tell(&app);
    Ok(())
}

/// Take the last answer to a chip back.
#[tauri::command]
pub fn undo_chip(app: AppHandle) -> Result<(), String> {
    app.state::<Data>().undo_chip()?;
    crate::account::tell(&app);
    Ok(())
}

/// What was said about an entry; nothing if it is no whole day or longer.
#[tauri::command]
pub fn absence(app: AppHandle, uid: String, date: String) -> Result<Option<SpanDto>, String> {
    Ok(app.state::<Data>().absence(&key(uid, &date)?))
}

/// Say whether the user is free and away during an entry, or (`answered: false`) take that back.
#[tauri::command]
pub fn answer_absence(
    app: AppHandle,
    uid: String,
    date: String,
    answered: bool,
    free: bool,
    away: bool,
) -> Result<(), String> {
    let absence = answered.then_some(Absence { free, away });
    app.state::<Data>()
        .answer(&key(uid, &date)?, absence, None)?;
    crate::account::tell(&app);
    Ok(())
}

/// Let a calendar rest while the user is free, or not.
#[tauri::command]
pub fn pause_calendar(app: AppHandle, address: String, paused: bool) -> Result<(), String> {
    app.state::<Data>().pause_calendar(&address, paused)?;
    crate::account::tell(&app);
    Ok(())
}

/// A freely typed preparation for an event.
#[tauri::command]
pub fn add_preparation(
    app: AppHandle,
    uid: String,
    date: String,
    title: String,
    lead: String,
) -> Result<(), String> {
    app.state::<Data>()
        .add_preparation_with(&key(uid, &date)?, &title, parse_lead(&lead)?)?;
    crate::account::tell(&app);
    Ok(())
}

/// A preparation as its sheet shows it; nothing if it is gone.
#[tauri::command]
pub fn preparation(app: AppHandle, id: String) -> Option<PreparationDto> {
    app.state::<Data>().preparation_detail(&id, now())
}

/// Another name or lead for one preparation.
#[tauri::command]
pub fn change_preparation(
    app: AppHandle,
    id: String,
    change: PreparationChange,
) -> Result<(), String> {
    app.state::<Data>().change_preparation(&id, &change)?;
    crate::account::tell(&app);
    Ok(())
}

/// Remove a preparation; `restore_preparations` brings it back.
#[tauri::command]
pub fn remove_preparation(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<Data>().remove_preparation(&id)?;
    crate::account::tell(&app);
    Ok(())
}

/// What was removed last comes back.
#[tauri::command]
pub fn restore_preparations(app: AppHandle) -> Result<(), String> {
    app.state::<Data>().restore_removed()?;
    crate::account::tell(&app);
    Ok(())
}

/// Preparations whose event left its day: they go to the one on `to`, or away.
#[tauri::command]
pub fn settle_lost(
    app: AppHandle,
    uid: String,
    date: String,
    to: Option<String>,
) -> Result<(), String> {
    let to = to.as_deref().map(parse_date).transpose()?;
    app.state::<Data>().settle_lost(&key(uid, &date)?, to)?;
    crate::account::tell(&app);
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
    app.state::<Data>().edit_type(edit)?;
    crate::account::tell(&app);
    Ok(())
}

/// Take the last type rename, cue edit, or deletion back.
#[tauri::command]
pub fn undo_type(app: AppHandle) -> Result<(), String> {
    app.state::<Data>().undo_type()?;
    crate::account::tell(&app);
    Ok(())
}

/// Free stretches of at least `length` minutes in `window` over `days` days from `start`.
#[tauri::command]
pub fn free_times(
    app: AppHandle,
    start: String,
    days: u32,
    window: String,
    length: u32,
) -> Result<Vec<FreeTimeDto>, String> {
    let start = parse_date(&start)?;
    app.state::<Data>()
        .free_times(start, days.min(90), &window, length, now())
}

/// Open rounds (*Andere fragen*) kept on this device.
#[tauri::command]
pub fn rounds(app: AppHandle) -> Result<Vec<RoundDto>, String> {
    app.state::<Data>().rounds(now())
}

/// Save a new or updated round (*Andere fragen*).
#[tauri::command]
pub fn put_round(app: AppHandle, round: RoundDto) -> Result<RoundDto, String> {
    app.state::<Data>().put_round(&round, now())
}

/// Record who can make which offered times of a round.
#[tauri::command]
pub fn answer_round(
    app: AppHandle,
    id: String,
    name: String,
    suits: Vec<usize>,
) -> Result<(), String> {
    app.state::<Data>().answer_round(&id, &name, &suits, now())
}

/// Close a round (*Andere fragen*).
#[tauri::command]
pub fn end_round(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<Data>().end_round(&id, now())
}
