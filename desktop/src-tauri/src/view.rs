//! The Tauri commands: the webview asks, `daylet-view` answers (the same data the Android app
//! gets). Changes that touch *Heute* refresh the tray dot.

use chrono::{Local, NaiveDateTime};
use daylet_view::edit::DayChoiceDto;
use daylet_view::{Data, DayDto, TypeEdit, TypesDto, key, parse_date};
use tauri::{AppHandle, Manager};

fn now() -> NaiveDateTime {
    Local::now().naive_local()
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
        Some(d) => Some(parse_date(&d)?),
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
    app.state::<Data>().dismiss(key(uid, &date)?, dismissed)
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
