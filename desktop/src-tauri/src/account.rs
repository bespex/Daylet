//! The CalDAV/CardDAV account (app-beschreibung.md §8, *Verbindungen*): set up in the popover, its
//! password in the system's keyring, address and user name in `account.json` in the data folder.
//! A thread of its own reads the account at the start, every [`REREAD`] and when asked to; each read
//! replaces the events and tells the webview (`events-changed`).
//!
//! For development the account can come from `DAYLET_DAV_ADDRESS`, `DAYLET_DAV_USER` and
//! `DAYLET_DAV_PASSWORD`; then nothing is stored and the popover cannot change it.

use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use chrono::{Days, Local, NaiveDate};
use daylet_view::dav::{self, Account, Error};
use daylet_view::{CalendarsDto, Data};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

/// How often the account is read again, and how soon after a failure.
const REREAD: Duration = Duration::from_secs(15 * 60);
const RETRY: Duration = Duration::from_secs(2 * 60);
/// The service name of the password in the keyring.
const SERVICE: &str = "eu.spex.daylet";
const FILE: &str = "account.json";

/// What is kept in [`FILE`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Login {
    address: String,
    user: String,
    /// Where the address books are, if not at `address` (from the provider list).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    contacts: Option<String>,
    /// The name of the provider it was set up with, to show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    provider: Option<String>,
}

/// Why it did not work; the words are the frontend's (`words.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Problem {
    /// The address cannot be used (or is not https).
    Address,
    Network,
    Unauthorized,
    /// No calendars at this address.
    NotFound,
    /// The server answered something unexpected.
    Server {
        detail: String,
    },
    /// The server lets Daylet make no task lists (only for the sync).
    NoLists,
    /// The keyring does not give or take the password.
    Keyring,
    /// Daylet's own files.
    Storage {
        detail: String,
    },
}

impl From<Error> for Problem {
    fn from(e: Error) -> Self {
        match e {
            Error::Address(_) => Self::Address,
            Error::Network(_) => Self::Network,
            Error::Unauthorized => Self::Unauthorized,
            Error::NotFound(_) => Self::NotFound,
            e @ (Error::Status { .. } | Error::Answer(_)) => Self::Server {
                detail: e.to_string(),
            },
        }
    }
}

#[derive(Default)]
struct Inner {
    login: Option<Login>,
    /// With its password; missing while the keyring keeps it to itself.
    access: Option<Account>,
    from_env: bool,
    reading: bool,
    /// The events are read, the contacts still come.
    reading_contacts: bool,
    /// When it was read last, `HH:MM` and the day.
    read_at: Option<(NaiveDate, String)>,
    problem: Option<Problem>,
    /// Counts the changes of the account: a read begun before one no longer matters.
    version: u64,
    /// Read now.
    asked: bool,
    /// The contacts as read last: the next read fetches only what changed.
    cards: dav::Cards,
    events: dav::Events,
    /// Calendars and address books that did not answer at the last read.
    missed: Vec<String>,
    /// A day further away was viewed: read up to there, and a bit beyond.
    earliest: Option<NaiveDate>,
    latest: Option<NaiveDate>,
}

#[derive(Default)]
pub struct AccountState {
    inner: Mutex<Inner>,
    wake: Condvar,
}

impl AccountState {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whether there is an account, so the example is not shown.
    pub fn known(&self) -> bool {
        self.lock().login.is_some()
    }

    /// The account of the environment, else the one set up before (its password follows in
    /// [`follow`]).
    pub fn load() -> Self {
        let mut inner = Inner::default();
        if let Some(a) = from_env() {
            inner.login = Some(Login {
                address: a.address.clone(),
                user: a.user.clone(),
                contacts: None,
                provider: None,
            });
            inner.access = Some(a);
            inner.from_env = true;
        } else if let Some(dir) = crate::data_dir() {
            inner.login = read_login(&dir);
        }
        Self {
            inner: Mutex::new(inner),
            wake: Condvar::new(),
        }
    }
}

fn from_env() -> Option<Account> {
    let var = |name| std::env::var(name).ok().filter(|v| !v.is_empty());
    Some(Account {
        address: var("DAYLET_DAV_ADDRESS")?,
        contacts: None,
        user: var("DAYLET_DAV_USER")?,
        password: var("DAYLET_DAV_PASSWORD")?,
    })
}

fn read_login(dir: &Path) -> Option<Login> {
    let text = std::fs::read_to_string(dir.join(FILE)).ok()?;
    serde_json::from_str(&text)
        .map_err(|e| eprintln!("daylet: {FILE} is not readable: {e}"))
        .ok()
}

fn write_login(dir: &Path, login: &Login) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(login).map_err(|e| e.to_string())?;
    // whole or not at all
    let new = dir.join(format!("{FILE}.new"));
    std::fs::write(&new, text).map_err(|e| e.to_string())?;
    std::fs::rename(&new, dir.join(FILE)).map_err(|e| e.to_string())
}

fn remove_login(dir: &Path) -> Result<(), String> {
    match std::fs::remove_file(dir.join(FILE)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

/// The password's place in the keyring: one per user and server.
fn secret(login: &Login) -> Result<keyring::Entry, Problem> {
    keyring::Entry::new(SERVICE, &format!("{} {}", login.user, login.address))
        .map_err(keyring_problem)
}

fn keyring_problem(e: keyring::Error) -> Problem {
    eprintln!("daylet: keyring: {e}");
    Problem::Keyring
}

fn forget_secret(login: &Login) -> Result<(), Problem> {
    match secret(login)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(keyring_problem(e)),
    }
}

fn folder() -> Result<PathBuf, Problem> {
    crate::data_dir().ok_or_else(|| Problem::Storage {
        detail: "no data folder".into(),
    })
}

fn storage(detail: String) -> Problem {
    Problem::Storage { detail }
}

/// The days read around one viewed further away, as on the phone.
const MARGIN: Days = Days::new(45);

/// The days that are read: from two weeks back to four months ahead, as on the phone, and further
/// where a day was viewed.
fn range(earliest: Option<NaiveDate>, latest: Option<NaiveDate>) -> (NaiveDate, NaiveDate) {
    let today = Local::now().date_naive();
    let from = today - Days::new(14);
    let to = today + Days::new(120);
    (
        earliest.map_or(from, |e| e.min(from)),
        latest.map_or(to, |l| l.max(to)),
    )
}

/// Let the reading reach `day` and the weeks around it; whether it did not so far.
fn widen(st: &mut Inner, day: NaiveDate) -> bool {
    let (from, to) = range(st.earliest, st.latest);
    let (a, b) = (day - MARGIN, day + MARGIN);
    let today = Local::now().date_naive();
    let further = a < from && day < today || b > to;
    if a < from {
        st.earliest = Some(a);
    }
    if b > to {
        st.latest = Some(b);
    }
    further
}

/// A day was viewed (or a month shown): if its events were not read, read them now.
#[tauri::command]
pub fn reach(app: AppHandle, date: String) -> Result<(), String> {
    let day = daylet_view::parse_date(&date)?;
    let state = app.state::<AccountState>();
    let mut st = state.lock();
    if st.login.is_some() && widen(&mut st, day) {
        st.asked = true;
        state.wake.notify_all();
    }
    Ok(())
}

fn read_now_stamp() -> Option<(NaiveDate, String)> {
    let now = Local::now();
    Some((now.date_naive(), now.format("%H:%M").to_string()))
}

fn changed(app: &AppHandle) {
    let _ = app.emit("events-changed", ());
    crate::tray::refresh(app);
    crate::reminders::wake(app);
}

/// Reads the account, again and again, as long as the app runs.
pub fn follow(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            let state = app.state::<AccountState>();
            let (login, access, version, days, mut held) = {
                let mut st = state.lock();
                while st.login.is_none() {
                    st = state.wake.wait(st).unwrap_or_else(|e| e.into_inner());
                }
                st.asked = false;
                st.reading = true;
                let days = range(st.earliest, st.latest);
                let held = st.events.clone();
                (st.login.clone(), st.access.clone(), st.version, days, held)
            };
            changed(&app);
            // first the events, so the day shows them; then the contacts, only what changed
            let events = access_for(login, access).and_then(|a| {
                let chosen = app.state::<Data>().chosen_calendars();
                let read = dav::read_events(&a, days.0, days.1, &chosen, &mut held)?;
                Ok((a, read))
            });
            let mut st = state.lock();
            let mut cards = None;
            if st.version == version {
                match events {
                    Ok((account, (mut source, missed))) => {
                        source.birthdays = st.cards.birthdays();
                        st.access = Some(account.clone());
                        st.events = held;
                        st.missed = names(missed);
                        match app.state::<Data>().set_source(source.clone()) {
                            Ok(()) => cards = Some((account, source, st.cards.clone())),
                            Err(e) => st.problem = Some(storage(e)),
                        }
                    }
                    Err(p) => {
                        eprintln!("daylet: reading the calendars failed: {p:?}");
                        st.problem = Some(p);
                    }
                }
            }
            drop(st);
            if let Some((account, mut source, mut known)) = cards {
                {
                    let mut st = state.lock();
                    st.reading = false;
                    st.reading_contacts = true;
                    if st.version == version {
                        st.read_at = read_now_stamp();
                    }
                }
                changed(&app);
                crate::sync::wake(&app);
                let read = dav::read_cards(&account, &mut known);
                let mut st = state.lock();
                if st.version == version {
                    match read {
                        Ok(missed) => {
                            st.missed.extend(names(missed));
                            source.birthdays = known.birthdays();
                            st.cards = known;
                            match app.state::<Data>().set_source(source) {
                                Ok(()) => {
                                    st.problem = None;
                                    st.read_at = read_now_stamp();
                                }
                                Err(e) => st.problem = Some(storage(e)),
                            }
                        }
                        Err(e) => {
                            eprintln!("daylet: reading the contacts failed: {e}");
                            st.problem = Some(e.into());
                        }
                    }
                }
            }
            let mut st = state.lock();
            st.reading = false;
            st.reading_contacts = false;
            let pause = match st.problem {
                None => REREAD,
                Some(_) => RETRY,
            };
            drop(st);
            changed(&app);
            // until the time is up, or someone asks for it or changes the account
            let st = state.lock();
            let _ = state
                .wake
                .wait_timeout_while(st, pause, |st| !st.asked && st.version == version);
        }
    });
}

/// The account to read, with its password from the keyring the first time.
fn access_for(login: Option<Login>, access: Option<Account>) -> Result<Account, Problem> {
    Ok(match (access, login) {
        (Some(a), _) => a,
        (None, Some(login)) => Account {
            password: secret(&login)?.get_password().map_err(keyring_problem)?,
            address: login.address,
            contacts: login.contacts,
            user: login.user,
        },
        (None, None) => return Err(Problem::NotFound),
    })
}

/// What *Verbindungen* and the status bar show.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    /// The account; `null` shows the example.
    address: Option<String>,
    user: Option<String>,
    /// The provider it was set up with.
    provider: Option<String>,
    /// Set by the environment: nothing to change here.
    fixed: bool,
    reading: bool,
    /// The events are there, the contacts still come.
    reading_contacts: bool,
    /// The last successful read: day and time.
    read_on: Option<NaiveDate>,
    read_at: Option<String>,
    problem: Option<Problem>,
    /// Calendars and address books that did not answer at the last read: they show what they held.
    missed: Vec<String>,
    /// How the sync of Daylet's own data goes.
    sync: crate::sync::SyncDto,
}

#[tauri::command]
pub fn connection(app: AppHandle) -> Connection {
    let sync = crate::sync::status(&app);
    let state = app.state::<AccountState>();
    let st = state.lock();
    Connection {
        address: st.login.as_ref().map(|l| l.address.clone()),
        user: st.login.as_ref().map(|l| l.user.clone()),
        provider: st.login.as_ref().and_then(|l| l.provider.clone()),
        fixed: st.from_env,
        reading: st.reading,
        reading_contacts: st.reading_contacts,
        read_on: st.read_at.as_ref().map(|r| r.0),
        read_at: st.read_at.as_ref().map(|r| r.1.clone()),
        problem: st.problem.clone(),
        missed: st.missed.clone(),
        sync,
    }
}

/// The names of what did not answer, each written to the log.
fn names(missed: Vec<dav::Missed>) -> Vec<String> {
    missed
        .into_iter()
        .map(|m| {
            eprintln!("daylet: {} not read: {}", m.name, m.error);
            m.name
        })
        .collect()
}

/// Look for the account, sign in and list its calendars, and only if that works keep it (also a new password for the
/// one there is). `address` is an e-mail address, a domain or the server's address; `provider` the
/// one chosen in the form, else the one of the address's domain is used. Without a user name the
/// provider's rule makes one from the e-mail address.
#[tauri::command]
pub async fn connect(
    app: AppHandle,
    address: String,
    user: String,
    password: String,
    provider: Option<String>,
) -> Result<(), Problem> {
    let list = app.state::<crate::providers::Providers>().current();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AccountState>();
        if state.lock().from_env {
            return Err(storage("the account comes from the environment".into()));
        }
        let chosen = match provider.as_deref() {
            Some(id) => list.by_id(id),
            None => list.find(&address),
        };
        let user = match user.trim() {
            "" => chosen
                .and_then(|p| p.user_for(&address))
                .unwrap_or_else(|| address.trim().to_string()),
            u => u.to_string(),
        };
        // signing in and listing the calendars is quick; the events follow in the background
        let (account, source) = dav::check(&address, chosen, &user, &password)?;
        let login = Login {
            address: account.address.clone(),
            user: account.user.clone(),
            contacts: account.contacts.clone(),
            provider: chosen.map(|p| p.name.clone()),
        };
        let dir = folder()?;
        secret(&login)?
            .set_password(&account.password)
            .map_err(keyring_problem)?;
        write_login(&dir, &login).map_err(storage)?;
        let mut st = state.lock();
        app.state::<Data>()
            .connect(source, Local::now().date_naive())
            .map_err(storage)?;
        let before = st.login.replace(login.clone());
        st.access = Some(account);
        st.cards = dav::Cards::default();
        st.events = dav::Events::default();
        st.missed.clear();
        st.problem = None;
        st.read_at = None;
        st.version += 1;
        drop(st);
        if let Some(old) = before.filter(|l| *l != login) {
            let _ = forget_secret(&old);
        }
        crate::sync::forget(&app);
        state.wake.notify_all();
        crate::places::forget(&app);
        changed(&app);
        Ok(())
    })
    .await
    .map_err(|e| storage(e.to_string()))?
}

/// Forget the account and its password; Daylet's own data stay.
#[tauri::command]
pub async fn disconnect(app: AppHandle) -> Result<(), Problem> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AccountState>();
        let Some(login) = state.lock().login.clone() else {
            return Ok(());
        };
        // first the password: if it stays, the account stays as well and one can try again
        forget_secret(&login)?;
        crate::places::forget(&app);
        remove_login(&folder()?).map_err(storage)?;
        let mut st = state.lock();
        *st = Inner {
            version: st.version + 1,
            ..Inner::default()
        };
        app.state::<Data>().disconnect(Local::now().date_naive());
        drop(st);
        crate::sync::forget(&app);
        state.wake.notify_all();
        changed(&app);
        Ok(())
    })
    .await
    .map_err(|e| storage(e.to_string()))?
}

/// *Jetzt lesen*.
#[tauri::command]
pub fn read_again(app: AppHandle) {
    let state = app.state::<AccountState>();
    state.lock().asked = true;
    state.wake.notify_all();
}

/// The contacts as read last, for the place offers.
pub(crate) fn cards(app: &AppHandle) -> dav::Cards {
    app.state::<AccountState>().lock().cards.clone()
}

/// The account with its password, to write to it; `None` while it is not read yet.
pub(crate) fn access(app: &AppHandle) -> Option<Account> {
    app.state::<AccountState>().lock().access.clone()
}

/// Something changed on the server: let the webview and the tray know.
pub(crate) fn tell(app: &AppHandle) {
    changed(app);
}

/// The calendars with their choice (*Kalender, die zählen*).
#[tauri::command]
pub fn calendars(app: AppHandle) -> CalendarsDto {
    app.state::<Data>().calendars()
}

#[tauri::command]
pub fn choose_calendar(app: AppHandle, address: String, chosen: bool) -> Result<(), String> {
    app.state::<Data>().choose_calendar(&address, chosen)?;
    changed(&app);
    // a calendar that counts again needs its events: they are not read while it does not count
    if chosen {
        read_again(app);
    }
    Ok(())
}

#[tauri::command]
pub fn choose_birthdays(app: AppHandle, shown: bool) -> Result<(), String> {
    app.state::<Data>().choose_birthdays(shown)?;
    changed(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_far_away_widens_the_reading_once() {
        let mut st = Inner::default();
        let today = Local::now().date_naive();
        assert!(!widen(&mut st, today + Days::new(30)));
        assert!(widen(&mut st, today + Days::new(200)));
        assert_eq!(st.latest, Some(today + Days::new(245)));
        // read already, with its margin
        assert!(!widen(&mut st, today + Days::new(190)));
        assert!(widen(&mut st, today - Days::new(100)));
        assert_eq!(range(st.earliest, st.latest).0, today - Days::new(145));
    }

    #[test]
    fn the_login_is_kept_without_the_password() {
        let dir = tempfile::tempdir().unwrap();
        let login = Login {
            address: "https://dav.example.org/".into(),
            user: "ich".into(),
            contacts: Some("https://dav.example.org:8843/".into()),
            provider: Some("Beispiel".into()),
        };
        assert_eq!(read_login(dir.path()), None);
        write_login(dir.path(), &login).unwrap();
        assert_eq!(read_login(dir.path()), Some(login));
        let text = std::fs::read_to_string(dir.path().join(FILE)).unwrap();
        assert!(!text.contains("password"));
        remove_login(dir.path()).unwrap();
        remove_login(dir.path()).unwrap();
        assert_eq!(read_login(dir.path()), None);
    }

    #[test]
    fn problems_name_their_kind() {
        let json = |p| serde_json::to_value(p).unwrap()["kind"].clone();
        assert_eq!(json(Problem::from(Error::Unauthorized)), "unauthorized");
        assert_eq!(json(Problem::from(Error::Network("x".into()))), "network");
        assert_eq!(json(Problem::from(Error::Answer("x".into()))), "server");
    }
}
