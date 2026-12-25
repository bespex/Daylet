//! The CalDAV/CardDAV account (app-beschreibung.md §8, *Verbindungen*): set up in the popover, its
//! password in the system's keyring, address and user name in `account.json` in the data folder.
//! A thread of its own reads the account at the start, every [`REREAD`] and when asked to; each read
//! replaces the events and tells the webview (`events-changed`). What was read is kept in
//! `account-cache.json` ([`Saved`]): the next start shows it at once and asks only for what changed.
//!
//! For development the account can come from `DAYLET_DAV_ADDRESS`, `DAYLET_DAV_USER` and
//! `DAYLET_DAV_PASSWORD`; then nothing is stored and the popover cannot change it.

use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use bespex_spexlet::accounts;
use chrono::{Days, Local, NaiveDate, NaiveDateTime};
use daylet_view::dav::{self, Account};
use daylet_view::pairing::Pairing;
use daylet_view::problem::Problem;
use daylet_view::saved::{self, Saved};
use daylet_view::{CalendarsDto, Data};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

/// How often the account is read again, and how soon after a failure.
const REREAD: Duration = Duration::from_secs(15 * 60);
const RETRY: Duration = Duration::from_secs(2 * 60);
/// The service name of the password in the keyring.
const SERVICE: &str = "run.bespex.daylet";
/// Its name before; a password found there is copied. It stays until the account is forgotten.
const OLD_SERVICE: &str = "eu.spex.daylet";
const FILE: &str = "account.json";
/// Appointments and contacts as read last; goes with the account.
const CACHE: &str = "account-cache.json";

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
    /// What is shown comes from the last run; the server was not read yet.
    saved: bool,
    /// Counts the events written from here: a read begun before one does not know it.
    writes: u64,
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

    /// It could not be read, and nobody is trying just now.
    pub fn failed(&self) -> bool {
        let st = self.lock();
        st.problem.is_some() && !st.reading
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
    entry(SERVICE, login)
}

fn entry(service: &str, login: &Login) -> Result<keyring::Entry, Problem> {
    keyring::Entry::new(service, &secret_user(login)).map_err(keyring_problem)
}

fn secret_user(login: &Login) -> String {
    format!("{} {}", login.user, login.address)
}

/// The password at its place, or taken over from the old one.
fn password(new: &keyring::Entry, old: &keyring::Entry) -> Result<String, keyring::Error> {
    match new.get_password() {
        Err(keyring::Error::NoEntry) => {
            let found = old.get_password()?;
            if let Err(e) = new.set_password(&found) {
                eprintln!("daylet: keyring: the password stays at its old place: {e}");
            }
            Ok(found)
        }
        other => other,
    }
}

fn keyring_problem(e: keyring::Error) -> Problem {
    eprintln!("daylet: keyring: {e}");
    Problem::Keyring
}

fn forget_secret(login: &Login) -> Result<(), Problem> {
    // the old place first: left alone, it would bring the password back
    for service in [OLD_SERVICE, SERVICE] {
        match entry(service, login)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => {}
            Err(e) => return Err(keyring_problem(e)),
        }
    }
    Ok(())
}

fn folder() -> Result<PathBuf, Problem> {
    crate::data_dir().ok_or_else(|| Problem::Storage {
        detail: "no data folder".into(),
    })
}

/// Writes down the account for the other apps (`accounts.json` of the kit, `docs/interop.md` there):
/// they may offer to use it, for example Maillet for the address book. Never the password, only
/// where it is; another app reads it after a click of the user.
pub fn publish(app: &AppHandle) {
    let login = {
        let st = app.state::<AccountState>();
        let st = st.lock();
        if st.from_env || crate::own_data() {
            return;
        }
        st.login.clone()
    };
    let list = app.state::<crate::providers::Providers>().current();
    let known = |name: &str| list.by_name().into_iter().find(|p| p.name == name);
    let shared = login.map(|l| {
        let provider = l.provider.as_deref().and_then(known);
        shared(&l, provider.map(|p| p.id.clone()))
    });
    let Some(dir) = bespex_spexlet::place::config_dir() else {
        return;
    };
    if let Err(e) = accounts::publish(&dir, "daylet", shared.as_slice()) {
        eprintln!("daylet: accounts.json not written: {e}");
    }
}

fn shared(login: &Login, provider: Option<String>) -> accounts::Account {
    let service = |kind: &str, at: &String| accounts::Service {
        kind: kind.into(),
        at: at.clone(),
    };
    accounts::Account {
        app: "daylet".into(),
        id: "account".into(),
        provider,
        user: login.user.clone(),
        addresses: Some(login.user.clone())
            .filter(|u| u.contains('@'))
            .into_iter()
            .collect(),
        services: vec![
            service("caldav", &login.address),
            service("carddav", login.contacts.as_ref().unwrap_or(&login.address)),
        ],
        secret: accounts::Secret {
            service: SERVICE.into(),
            user: secret_user(login),
        },
        more: Default::default(),
    }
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

fn stamp(at: NaiveDateTime) -> Option<(NaiveDate, String)> {
    Some((at.date(), at.format("%H:%M").to_string()))
}

fn read_now_stamp() -> Option<(NaiveDate, String)> {
    stamp(Local::now().naive_local())
}

/// Shows what the last run read, until the server has answered.
fn show_saved(app: &AppHandle) {
    let state = app.state::<AccountState>();
    let login = {
        let st = state.lock();
        st.login.clone().filter(|_| !st.from_env)
    };
    let (Some(login), Some(dir)) = (login, crate::data_dir()) else {
        return;
    };
    let Some(saved) = Saved::load(&dir.join(CACHE), &login.address, &login.user) else {
        return;
    };
    let (from, to) = range(None, None);
    let source = saved.source(from, to);
    let mut st = state.lock();
    if st.login.as_ref() != Some(&login) || st.read_at.is_some() {
        return;
    }
    if let Err(e) = app.state::<Data>().set_kept(source) {
        eprintln!("daylet: the last state is not shown: {e}");
        return;
    }
    st.read_at = stamp(saved.read_at);
    st.events = saved.events;
    st.cards = saved.cards;
    st.saved = true;
    drop(st);
    eprintln!("daylet: showing the state of {}", saved.read_at);
    changed(app);
}

/// Keeps what was read for the next start. An account changed meanwhile takes its file along.
fn save(app: &AppHandle, version: u64, saved: &Saved) {
    let Some(file) = crate::data_dir().map(|d| d.join(CACHE)) else {
        return;
    };
    let state = app.state::<AccountState>();
    let current = || {
        let st = state.lock();
        st.version == version && !st.from_env
    };
    if !current() {
        return;
    }
    if let Err(e) = saved.write(&file) {
        eprintln!("daylet: {CACHE} not written: {e}");
    }
    if !current() {
        forget_saved();
    }
}

fn forget_saved() {
    if let Some(Err(e)) = crate::data_dir().map(|d| saved::remove(&d.join(CACHE))) {
        eprintln!("daylet: {CACHE} not removed: {e}");
    }
}

fn changed(app: &AppHandle) {
    let _ = app.emit("events-changed", ());
    crate::tray::refresh(app);
    crate::reminders::wake(app);
}

/// Reads the account, again and again, as long as the app runs.
pub fn follow(app: AppHandle) {
    std::thread::spawn(move || {
        show_saved(&app);
        loop {
            let state = app.state::<AccountState>();
            let (login, access, version, writes, days, mut held) = {
                let mut st = state.lock();
                while st.login.is_none() {
                    st = state.wake.wait(st).unwrap_or_else(|e| e.into_inner());
                }
                st.asked = false;
                st.reading = true;
                let days = range(st.earliest, st.latest);
                let held = st.events.clone();
                (
                    st.login.clone(),
                    st.access.clone(),
                    st.version,
                    st.writes,
                    days,
                    held,
                )
            };
            changed(&app);
            // first the events, so the day shows them; then the contacts, only what changed
            let begin = std::time::Instant::now();
            let events = access_for(login, access).and_then(|a| {
                {
                    // what was kept can be changed while the server is still being read
                    let mut st = state.lock();
                    if st.version == version {
                        st.access = Some(a.clone());
                    }
                }
                let chosen = app.state::<Data>().chosen_calendars();
                let read = dav::read_events(&a, days.0, days.1, &chosen, &mut held)?;
                Ok((a, read))
            });
            let read_at = Local::now().naive_local();
            eprintln!(
                "daylet: calendars done after {:.1} s",
                begin.elapsed().as_secs_f32()
            );
            let mut st = state.lock();
            let mut done = None;
            if st.version == version {
                match events {
                    Ok((account, (mut source, missed))) => {
                        source.birthdays = dav::birthdays(&st.cards);
                        st.events = held;
                        st.missed = names(missed);
                        // an event written meanwhile is shown already, but may be missing in what
                        // was read: keep the view and read again (its calendar changed)
                        let shown = if st.writes == writes {
                            let data = app.state::<Data>();
                            data.set_source(source.clone())
                                .and_then(|()| data.tidy(Local::now().date_naive()).map(|_| ()))
                        } else {
                            st.asked = true;
                            Ok(())
                        };
                        match shown {
                            Ok(()) => {
                                done = Some((account, source, st.events.clone(), st.cards.clone()))
                            }
                            Err(e) => st.problem = Some(storage(e)),
                        }
                    }
                    Err(p) => {
                        eprintln!("daylet: reading the calendars failed: {p:?}");
                        // a password changed in the keyring is asked for again
                        if p == Problem::Unauthorized && !st.from_env {
                            st.access = None;
                        }
                        st.problem = Some(p);
                    }
                }
            }
            drop(st);
            if let Some((account, source, held, mut known)) = done {
                {
                    let mut st = state.lock();
                    st.reading = false;
                    st.reading_contacts = true;
                    if st.version == version {
                        st.read_at = stamp(read_at);
                        st.saved = false;
                    }
                }
                changed(&app);
                crate::sync::wake(&app);
                let mut keep = Saved::new(&account, &source, held, known.clone(), read_at);
                save(&app, version, &keep);
                let read = known.refresh(&account);
                let fresh = {
                    let mut st = state.lock();
                    match read {
                        _ if st.version != version => false,
                        Ok(missed) => {
                            st.missed.extend(names(missed));
                            app.state::<Data>().set_birthdays(dav::birthdays(&known));
                            st.cards = known.clone();
                            st.problem = None;
                            st.read_at = read_now_stamp();
                            true
                        }
                        Err(e) => {
                            eprintln!("daylet: reading the contacts failed: {e}");
                            st.problem = Some(e.into());
                            false
                        }
                    }
                };
                if fresh {
                    keep.cards = known;
                    save(&app, version, &keep);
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
            password: password(&secret(&login)?, &entry(OLD_SERVICE, &login)?)
                .map_err(keyring_problem)?,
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
    /// What is shown was read by the last run; the server has not answered yet.
    saved: bool,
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
        saved: st.saved,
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
        st.saved = false;
        st.version += 1;
        drop(st);
        forget_saved();
        if let Some(old) = before.filter(|l| *l != login) {
            let _ = forget_secret(&old);
        }
        crate::sync::forget(&app);
        state.wake.notify_all();
        crate::places::forget(&app);
        crate::search::forget(&app);
        changed(&app);
        publish(&app);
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
        crate::search::forget(&app);
        remove_login(&folder()?).map_err(storage)?;
        let mut st = state.lock();
        *st = Inner {
            version: st.version + 1,
            ..Inner::default()
        };
        app.state::<Data>().disconnect(Local::now().date_naive());
        drop(st);
        forget_saved();
        crate::sync::forget(&app);
        state.wake.notify_all();
        changed(&app);
        publish(&app);
        Ok(())
    })
    .await
    .map_err(|e| storage(e.to_string()))?
}

/// The code that sets up the phone with this account, as SVG. It holds the password: made only when
/// asked for, neither kept nor logged; the interface shows it for a short while.
#[tauri::command]
pub async fn pairing_code(app: AppHandle) -> Result<String, Problem> {
    tauri::async_runtime::spawn_blocking(move || {
        let (login, access) = {
            let state = app.state::<AccountState>();
            let st = state.lock();
            (st.login.clone(), st.access.clone())
        };
        let provider = login.as_ref().and_then(|l| l.provider.clone());
        let a = access_for(login, access)?;
        let text = Pairing::new(&a.address, &a.user, &a.password, provider)
            .text()
            .map_err(storage)?;
        pairing_svg(&text).map_err(storage)
    })
    .await
    .map_err(|e| storage(e.to_string()))?
}

/// Always black on white, whatever the theme, so a camera reads it.
fn pairing_svg(text: &str) -> Result<String, String> {
    use qrcode::render::svg::Color;
    let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M)
        .map_err(|e| e.to_string())?;
    Ok(code
        .render::<Color<'_>>()
        .min_dimensions(320, 320)
        .quiet_zone(true)
        .dark_color(Color("#000000"))
        .light_color(Color("#ffffff"))
        .build())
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

/// An event was written from here ([`follow`] must not show an older read over it).
pub(crate) fn wrote(app: &AppHandle) {
    app.state::<AccountState>().lock().writes += 1;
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
    use daylet_view::dav::Error;

    #[test]
    fn a_password_at_the_old_place_is_taken_over() {
        let place = || {
            let empty = keyring::mock::MockCredential::default();
            keyring::Entry::new_with_credential(Box::new(empty))
        };
        let (new, old) = (place(), place());
        assert!(matches!(password(&new, &old), Err(keyring::Error::NoEntry)));
        old.set_password("one").unwrap();
        assert_eq!(password(&new, &old).unwrap(), "one");
        assert_eq!(new.get_password().unwrap(), "one");
        assert_eq!(old.get_password().unwrap(), "one");
        // from then on only the new place counts
        new.set_password("two").unwrap();
        assert_eq!(password(&new, &old).unwrap(), "two");
    }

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
    fn the_other_apps_learn_where_the_account_is_but_not_the_password() {
        let login = Login {
            address: "https://dav.example.org/".into(),
            user: "ich@example.org".into(),
            contacts: Some("https://dav.example.org:8843/".into()),
            provider: Some("Example".into()),
        };
        let a = shared(&login, Some("example".into()));
        assert_eq!(a.provider.as_deref(), Some("example"));
        assert_eq!(a.addresses, ["ich@example.org"]);
        let at: Vec<_> = a.services.iter().map(|s| (&*s.kind, &*s.at)).collect();
        assert_eq!(
            at,
            [
                ("caldav", "https://dav.example.org/"),
                ("carddav", "https://dav.example.org:8843/")
            ]
        );
        assert_eq!(a.secret.service, SERVICE);
        assert_eq!(a.secret.user, "ich@example.org https://dav.example.org/");

        // one server for both, and a user name that is no address
        let login = Login {
            user: "ich".into(),
            contacts: None,
            ..login
        };
        let a = shared(&login, None);
        assert!(a.addresses.is_empty());
        assert_eq!(a.services[1].at, "https://dav.example.org/");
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
