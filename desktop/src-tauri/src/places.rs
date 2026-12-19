//! Places to offer on the sheet (`benutzerfuehrung.md` §3, *Ort vorschlagen*), as on the phone: where
//! events of the last two years were and the addresses of the contacts. Reading two years of the
//! account takes a moment, so it is done when a sheet first asks and kept for a few hours.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::{Days, Local};
use daylet_view::dav;
use daylet_view::place::{KnownPlaces, PlacesDto};
use tauri::{AppHandle, Manager};

use crate::account;

/// How far back earlier events count, as on the phone.
const BACK: Days = Days::new(730);
/// How long what was read is used.
const KEEP: Duration = Duration::from_secs(6 * 3600);

#[derive(Default)]
pub struct Places {
    known: Mutex<Option<(Instant, KnownPlaces)>>,
    /// Held while the account is read, so it is read once even if several ask.
    reading: Mutex<()>,
}

/// Where an event called `title` could be; `None` without an account or an idea.
#[tauri::command]
pub async fn place_offers(app: AppHandle, title: String) -> Result<Option<PlacesDto>, String> {
    if title.trim().is_empty() {
        return Ok(None);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let known = known(&app)?;
        Ok(known
            .map(|k| k.offers(&title))
            .filter(|o| !o.offers.is_empty()))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Forget what was read: after the account changed or an event got a new place.
pub fn forget(app: &AppHandle) {
    *lock(&app.state::<Places>().known) = None;
}

fn known(app: &AppHandle) -> Result<Option<KnownPlaces>, String> {
    let places = app.state::<Places>();
    let fresh = |p: &Places| {
        lock(&p.known)
            .as_ref()
            .filter(|(at, _)| at.elapsed() < KEEP)
            .map(|(_, k)| k.clone())
    };
    if let Some(k) = fresh(&places) {
        return Ok(Some(k));
    }
    let _reading = lock(&places.reading);
    if let Some(k) = fresh(&places) {
        return Ok(Some(k));
    }
    let Some(account) = account::access(app) else {
        return Ok(None);
    };
    let today = Local::now().date_naive();
    let cards = account::cards(app);
    let read =
        dav::read_places(&account, today - BACK, today, &cards).map_err(|e| e.to_string())?;
    *lock(&places.known) = Some((Instant::now(), read.clone()));
    Ok(Some(read))
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
