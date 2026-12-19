//! Desktop shell of Daylet: tray, popover window and the bridge to the core. Domain logic belongs
//! in `daylet-core`.
//!
//! The events come from a CalDAV/CardDAV account ([`account`]: set up in the app, read in the
//! background), without one they are the example of the click dummy. Daylet's own data are kept in
//! `daylet-store` ([`data_dir`]). Single instance, `--toggle`, settings and i18n follow.

mod account;
mod autostart;
mod events;
mod places;
mod platform;
mod popover;
mod providers;
mod reminders;
mod settings;
mod tray;
mod view;

use std::path::PathBuf;

use chrono::Local;
use tauri::RunEvent;

/// Environment variable that overrides the data folder (development, tests).
pub(crate) const DATA_DIR_ENV: &str = "DAYLET_DATA_DIR";

/// The data folder: `$DAYLET_DATA_DIR` if set, else `daylet` in the XDG data folder
/// (`~/.local/share/daylet`).
fn data_dir() -> Option<PathBuf> {
    match std::env::var_os(DATA_DIR_ENV) {
        Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
        _ => dirs::data_dir().map(|dir| dir.join("daylet")),
    }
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
    let account = account::AccountState::load();
    let events = if account.known() {
        daylet_view::Events::Server
    } else {
        daylet_view::Events::Example
    };
    let app = tauri::Builder::default()
        .manage(open_data(today, events))
        .manage(account)
        .manage(providers::Providers::load())
        .manage(events::Undo::default())
        .manage(places::Places::default())
        .manage(reminders::Reminders::default())
        .invoke_handler(tauri::generate_handler![
            view::day,
            view::month,
            view::toggle_preparation,
            view::intend_preparation,
            view::accept_suggestion,
            view::dismiss_suggestion,
            view::add_preparation,
            view::learn_type,
            view::types,
            view::edit_type,
            account::connection,
            account::connect,
            account::disconnect,
            account::read_again,
            providers::providers,
            providers::find_provider,
            providers::open_provider_link,
            events::event,
            events::event_preparations,
            events::change_draft,
            events::room,
            events::new_event,
            events::offer,
            events::targets,
            events::save_event,
            events::create_event,
            events::delete_event,
            events::undo_event,
            events::whole_series,
            events::open_place,
            places::place_offers,
            settings::notify_settings,
            settings::set_notify_settings,
            settings::notify_here,
            settings::notify_test,
            settings::autostart,
            settings::set_autostart,
            account::reach,
            account::calendars,
            account::choose_calendar,
            account::choose_birthdays,
            popover::hide_popover
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            popover::setup(&handle);
            tray::start(&handle);
            account::follow(handle.clone());
            providers::refresh(&handle);
            reminders::start(&handle);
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
