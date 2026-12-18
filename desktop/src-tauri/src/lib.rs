//! Desktop shell of Daylet: tray, popover window and the bridge to the core. Domain logic belongs
//! in `daylet-core`.
//!
//! This is the first frame (umsetzung.md step 3): the events are the example of the click dummy,
//! Daylet's own data are kept in `daylet-store` ([`data_dir`]). Calendar, single instance,
//! `--toggle`, settings and i18n follow.

mod platform;
mod popover;
mod tray;
mod view;

use std::path::PathBuf;

use tauri::RunEvent;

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

/// The stored data, or the example in memory if they cannot be opened (said on stderr).
fn open_data(today: chrono::NaiveDate) -> daylet_view::Data {
    let opened = data_dir()
        .ok_or_else(|| "no data folder".to_string())
        .and_then(|dir| daylet_view::Data::open(&dir, today, daylet_view::Events::Example));
    opened.unwrap_or_else(|e| {
        eprintln!("daylet: own data not available, nothing will be kept: {e}");
        daylet_view::Data::example(today)
    })
}

pub fn run() {
    let today = chrono::Local::now().date_naive();
    let app = tauri::Builder::default()
        .manage(open_data(today))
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
