//! Daylet's own data on the server (`daylet_view::sync`): a thread of its own brings them together
//! with the account after each read of it (at the start, every quarter of an hour, *Jetzt laden*) and
//! shortly after a change here. Without the network the changes wait.

use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

use chrono::{Local, NaiveDate, Utc};
use daylet_view::Data;
use daylet_view::problem::Problem;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::account;

/// Changes in quick succession go together.
const SETTLE: Duration = Duration::from_secs(2);
/// How soon after a failure it tries again.
const RETRY: Duration = Duration::from_secs(2 * 60);

#[derive(Default)]
struct Inner {
    due: bool,
    /// The last sync that went through.
    at: Option<(NaiveDate, String)>,
    problem: Option<Problem>,
}

#[derive(Default)]
struct Shared {
    inner: Mutex<Inner>,
    wake: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn wake(&self) {
        self.lock().due = true;
        self.wake.notify_all();
    }

    /// Until something is to be done: asked for, or the time after a failure is up.
    fn wait(&self) {
        let mut st = self.lock();
        while !st.due {
            if st.problem.is_none() {
                st = self.wake.wait(st).unwrap_or_else(|e| e.into_inner());
                continue;
            }
            let (next, time) = self
                .wake
                .wait_timeout(st, RETRY)
                .unwrap_or_else(|e| e.into_inner());
            st = next;
            if time.timed_out() {
                break;
            }
        }
    }
}

#[derive(Default)]
pub struct SyncState(Arc<Shared>);

/// What *Verbindungen* shows.
#[derive(Serialize)]
pub struct SyncDto {
    /// The last sync that went through: day and time.
    on: Option<NaiveDate>,
    at: Option<String>,
    problem: Option<Problem>,
    /// Changes that are not on the server yet.
    waiting: usize,
}

pub fn status(app: &AppHandle) -> SyncDto {
    let waiting = app.state::<Data>().waiting();
    let st = app.state::<SyncState>();
    let st = st.0.lock();
    SyncDto {
        on: st.at.as_ref().map(|a| a.0),
        at: st.at.as_ref().map(|a| a.1.clone()),
        problem: st.problem.clone(),
        waiting,
    }
}

/// Sync soon.
pub fn wake(app: &AppHandle) {
    app.state::<SyncState>().0.wake();
}

/// The account changed: what was said about the one before no longer counts.
pub fn forget(app: &AppHandle) {
    *app.state::<SyncState>().0.lock() = Inner::default();
}

/// Keeps the data in sync as long as the app runs.
pub fn start(app: &AppHandle) {
    let shared = app.state::<SyncState>().0.clone();
    let note = shared.clone();
    app.state::<Data>().when_changed(move || note.wake());
    let app = app.clone();
    std::thread::spawn(move || {
        let mut opened = None;
        loop {
            shared.wait();
            std::thread::sleep(SETTLE);
            shared.lock().due = false;
            // none, or its password is not there yet: the account wakes us once it was read
            let Some(account) = account::access(&app) else {
                shared.lock().problem = None;
                continue;
            };
            let data = app.state::<Data>();
            let chosen = data.chosen_calendars();
            let now = Local::now();
            let result = data.sync_account(
                &account,
                &mut opened,
                now.date_naive(),
                now.with_timezone(&Utc),
            );
            if account::access(&app).as_ref() != Some(&account) {
                continue;
            }
            let changed = match result {
                Ok(done) => {
                    let now = Local::now();
                    let mut st = shared.lock();
                    st.at = Some((now.date_naive(), now.format("%H:%M").to_string()));
                    st.problem = None;
                    done.changed
                }
                Err(e) => {
                    eprintln!("daylet: syncing Daylet's own data failed: {e}");
                    shared.lock().problem = Some(e.into());
                    // part of it may have come through
                    true
                }
            };
            if changed {
                account::tell(&app);
                // a calendar that counts now was not read so far
                if data.chosen_calendars() != chosen {
                    account::read_again(app.clone());
                }
            } else {
                let _ = app.emit("synced", ());
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_left_before_waiting_is_not_missed() {
        let shared = Shared::default();
        shared.wake();
        shared.wait();
        assert!(shared.lock().due);
    }
}
