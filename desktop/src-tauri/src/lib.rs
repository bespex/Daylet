//! Desktop shell of Daylet: tray, popover window and the bridge to the core. Domain logic belongs
//! in `daylet-core`.
//!
//! The events come from a CalDAV/CardDAV account ([`account`], read in the background by
//! [`follow_account`]), without one they are the example of the click dummy. Daylet's own data are
//! kept in `daylet-store` ([`data_dir`]). Setting up the account in the app (with the keyring),
//! single instance, `--toggle`, settings and i18n follow.

mod platform;
mod popover;
mod tray;
mod view;

use std::path::PathBuf;
use std::time::Duration;

use chrono::{Days, Local};
use daylet_view::dav::Account;
use tauri::{AppHandle, Emitter, Manager, RunEvent};

/// Environment variable that overrides the data folder (development, tests).
const DATA_DIR_ENV: &str = "DAYLET_DATA_DIR";

/// The data folder: `$DAYLET_DATA_DIR` if set, else `daylet` in the XDG data folder
/// (`~/.local/share/daylet`).
fn data_dir() -> Option<PathBuf> {
    match std::env::var_os(DATA_DIR_ENV) {
        Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
        _ => dirs::data_dir().map(|dir| dir.join("daylet")),
    }
}

/// How often the account is read again.
const REREAD: Duration = Duration::from_secs(15 * 60);

/// The CalDAV/CardDAV account, for now from `DAYLET_DAV_ADDRESS`, `DAYLET_DAV_USER` and
/// `DAYLET_DAV_PASSWORD` until the app sets it up itself (keyring).
fn account() -> Option<Account> {
    let var = |name| std::env::var(name).ok().filter(|v| !v.is_empty());
    Some(Account {
        address: var("DAYLET_DAV_ADDRESS")?,
        user: var("DAYLET_DAV_USER")?,
        password: var("DAYLET_DAV_PASSWORD")?,
    })
}

/// Reads the account now and every [`REREAD`] on a thread of its own: the days from two weeks back
/// to four months ahead, as on the phone. Each read replaces the events and tells the webview.
fn follow_account(app: AppHandle, account: Account) {
    std::thread::spawn(move || {
        loop {
            let today = Local::now().date_naive();
            let from = today - Days::new(14);
            let to = today + Days::new(120);
            match daylet_view::dav::read(&account, from, to) {
                Ok(source) => {
                    let data = app.state::<daylet_view::Data>();
                    if let Err(e) = data.set_source(source) {
                        eprintln!("daylet: events not taken: {e}");
                    }
                    let _ = app.emit("events-changed", ());
                }
                Err(e) => eprintln!("daylet: reading the calendars failed: {e}"),
            }
            std::thread::sleep(REREAD);
        }
    });
}

/// The stored data, or the example in memory if they cannot be opened (said on stderr).
fn open_data(today: chrono::NaiveDate, events: daylet_view::Events) -> daylet_view::Data {
    let opened = data_dir()
        .ok_or_else(|| "no data folder".to_string())
        .and_then(|dir| daylet_view::Data::open(&dir, today, events));
    opened.unwrap_or_else(|e| {
        eprintln!("daylet: own data not available, nothing will be kept: {e}");
        daylet_view::Data::example(today)
    })
}

pub fn run() {
    let today = Local::now().date_naive();
    let account = account();
    let events = match account {
        Some(_) => daylet_view::Events::Server,
        None => daylet_view::Events::Example,
    };
    let app = tauri::Builder::default()
        .manage(open_data(today, events))
        .invoke_handler(tauri::generate_handler![
            view::day,
            view::toggle_preparation,
            view::intend_preparation,
            view::accept_suggestion,
            view::dismiss_suggestion,
            view::add_preparation,
            view::learn_type,
            view::types,
            view::edit_type,
            popover::hide_popover
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            popover::setup(&handle);
            tray::start(&handle);
            if let Some(account) = account {
                follow_account(handle.clone(), account);
            }
            // `daylet --show` opens the popover at once (handy while developing).
            if std::env::args().any(|a| a == "--show") {
                popover::show(&handle, None);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Daylet");

    app.run(|_app, event| {
        // The popover only hides; the app lives on in the tray until "Beenden".
        if let RunEvent::ExitRequested {
            code: None, api, ..
        } = event
        {
            api.prevent_exit();
        }
    });
}
