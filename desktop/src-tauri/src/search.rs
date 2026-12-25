//! The search (`app-beschreibung.md` §6): what the day knows is there at once, the years around are
//! read from the account when the search opens. What was read stays in memory only; the next time
//! just the calendars that changed are asked again.

use std::sync::{Mutex, MutexGuard};

use chrono::Local;
use daylet_view::Data;
use daylet_view::dav::{self, Events};
use daylet_view::search::{FoundDto, range};
use tauri::{AppHandle, Manager};

use crate::account;

#[derive(Default)]
pub struct Search {
    held: Mutex<Held>,
    /// Held while the account is read, so it is read once even if several ask.
    reading: Mutex<()>,
}

#[derive(Default)]
struct Held {
    events: Events,
    /// Counts the accounts: what was read for the one before does not count.
    account: u64,
}

/// Events, preparations and types that fit; nothing for less than two letters.
#[tauri::command]
pub fn search(app: AppHandle, query: String) -> Option<FoundDto> {
    app.state::<Data>()
        .search(&query, Local::now().naive_local())
}

/// Read the years around for the search; `false` if a calendar did not answer.
#[tauri::command]
pub async fn search_wide(app: AppHandle) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || read(&app))
        .await
        .map_err(|e| e.to_string())?
}

/// Another account, or none: forget what was read.
pub fn forget(app: &AppHandle) {
    let state = app.state::<Search>();
    let mut held = lock(&state.held);
    held.events = Events::default();
    held.account += 1;
    app.state::<Data>().set_wide(None);
}

fn read(app: &AppHandle) -> Result<bool, String> {
    let state = app.state::<Search>();
    let _reading = lock(&state.reading);
    let (mut events, started) = {
        let held = lock(&state.held);
        (held.events.clone(), held.account)
    };
    let Some(access) = account::access(app) else {
        return Ok(true);
    };
    let data = app.state::<Data>();
    let (from, to) = range(Local::now().date_naive());
    let (source, missed) =
        dav::read_events(&access, from, to, &data.chosen_calendars(), &mut events)
            .map_err(|e| e.to_string())?;
    let mut held = lock(&state.held);
    if held.account == started {
        held.events = events;
        data.set_wide(Some(source));
    }
    Ok(missed.is_empty())
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
