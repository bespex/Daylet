//! Desktop shell of Daylet: tray, popover window and the bridge to the core. Domain logic belongs
//! in `daylet-core`.
//!
//! The events come from a CalDAV/CardDAV account ([`account`]: set up in the app, read in the
//! background), without one they are the example of the click dummy. Daylet's own data are kept in
//! `daylet-store` ([`data_dir`]). One instance per data folder ([`instance`]): a second start shows
//! the popover of the first, `daylet --toggle` shows or hides it.

mod account;
mod ai;
mod autostart;
mod diagnostics;
mod events;
mod hotkey;
mod instance;
mod moved;
mod places;
mod planner;
pub use bespex_desktop::platform;
mod popover;
mod providers;
mod reminders;
mod search;
mod settings;
mod spex;
mod sync;
mod tray;
mod updates;
mod view;

use std::path::PathBuf;
use std::sync::Mutex;

use chrono::Local;
use instance::{Claim, Places, Request};
use tauri::{Manager, RunEvent};

/// The argument a desktop binds to a key: show or hide the popover.
pub const TOGGLE: &str = "--toggle";

const USAGE: &str = "Usage: daylet [--toggle | --show | --planner]

  (none)     start Daylet in the tray, or show the popover of the running one
  --toggle   show or hide the popover (for a key of the desktop)
  --show     start with the popover open
  --planner  open the planner window
  --version  print the version
  mcp        let an AI assistant read the appointments (MCP over stdio)
";

/// Holds the single-instance lock until the app ends.
struct InstanceGuard(Mutex<Option<instance::Instance>>);

impl InstanceGuard {
    /// Gives the lock and the socket back, for the restart after an update.
    fn release(&self) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).take();
    }
}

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

/// Where the running Daylet of this data folder is reached.
fn places() -> Places {
    Places::new(&data_dir().unwrap_or_default(), own_data())
}

/// Whether it runs on a data folder of its own (tests, development), apart from the other apps.
fn own_data() -> bool {
    std::env::var_os(DATA_DIR_ENV).is_some_and(|d| !d.is_empty())
}

/// Error from opening the local database at startup, if Daylet had to fall back to in-memory data.
pub(crate) struct StorageError(pub(crate) Option<String>);

/// The stored data, or the example in memory if they cannot be opened (said on stderr and kept for
/// the UI to warn the user).
fn open_data(
    today: chrono::NaiveDate,
    events: daylet_view::Events,
) -> (daylet_view::Data, StorageError) {
    let opened = data_dir()
        .ok_or_else(|| "no data folder".to_string())
        .and_then(|dir| daylet_view::Data::open(&dir, today, events));
    match opened {
        Ok(data) => (data, StorageError(None)),
        Err(e) => {
            eprintln!("daylet: own data not available, nothing will be kept: {e}");
            (daylet_view::Data::example(today), StorageError(Some(e)))
        }
    }
}

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let request = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] | ["--show"] => Request::Show,
        [TOGGLE] => Request::Toggle,
        ["--planner"] => Request::Planner,
        ["mcp", ref more @ ..] if more.is_empty() || more == ["--spex"] => {
            if let Err(e) = ai::serve(places(), !more.is_empty()) {
                eprintln!("daylet: {e}");
                std::process::exit(1);
            }
            return;
        }
        ["--version"] => {
            println!("daylet {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        ["--help" | "-h"] => {
            print!("{USAGE}");
            return;
        }
        _ => {
            eprint!("daylet: unknown arguments {args:?}\n\n{USAGE}");
            std::process::exit(2);
        }
    };
    let instance = match places().claim(&request) {
        Ok(Claim::First(instance)) => Some(instance),
        Ok(Claim::HandedOver) => return,
        Ok(Claim::Silent(e)) => {
            eprintln!("daylet: the running instance does not answer: {e}");
            std::process::exit(1);
        }
        Err(e) => {
            // without the lock two instances could write the same files; still better than none
            eprintln!("daylet: cannot check for a running instance: {e}");
            None
        }
    };
    // a plain start stays in the tray; `--show` and `--toggle` open the popover at once, `--planner`
    // its window
    let planner_at_start = request == Request::Planner;
    let show_at_start = !args.is_empty() && !planner_at_start;
    let today = Local::now().date_naive();
    let account = account::AccountState::load();
    let events = if account.known() {
        daylet_view::Events::Server
    } else {
        daylet_view::Events::Example
    };
    moved::take_over();
    let (data, storage_error) = open_data(today, events);
    let app = tauri::Builder::default()
        .plugin(hotkey::plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(data)
        .manage(storage_error)
        .manage(account)
        .manage(sync::SyncState::default())
        .manage(providers::load())
        .manage(events::Undo::default())
        .manage(places::Places::default())
        .manage(search::Search::default())
        .manage(reminders::Reminders::default())
        .invoke_handler(tauri::generate_handler![
            view::storage_error,
            view::day,
            view::month,
            view::outlook,
            view::toggle_preparation,
            view::intend_preparation,
            view::event_chip,
            view::chip_people,
            view::answer_chip,
            view::undo_chip,
            view::absence,
            view::answer_absence,
            view::pause_calendar,
            view::add_preparation,
            view::preparation,
            view::change_preparation,
            view::remove_preparation,
            view::restore_preparations,
            view::settle_lost,
            view::learn_type,
            view::types,
            view::edit_type,
            view::undo_type,
            view::free_times,
            view::rounds,
            view::put_round,
            view::answer_round,
            view::end_round,
            account::connection,
            account::connect,
            account::disconnect,
            account::read_again,
            account::pairing_code,
            providers::providers,
            hotkey::toggle_key,
            hotkey::set_toggle_key,
            hotkey::suspend_toggle_key,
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
            events::write_mail,
            places::place_offers,
            search::search,
            search::search_wide,
            settings::notify_settings,
            settings::set_notify_settings,
            settings::notify_here,
            settings::notify_test,
            settings::start_question,
            settings::answer_start,
            settings::autostart,
            settings::set_autostart,
            spex::spex_ready,
            spex::spex_about,
            account::reach,
            account::calendars,
            account::choose_calendar,
            account::choose_birthdays,
            planner::open_planner,
            popover::hide_popover,
            popover::set_pinned,
            popover::window_form,
            popover::set_window_form,
            diagnostics::diagnostics_info,
            diagnostics::diagnostics_report,
            diagnostics::open_data_dir,
            diagnostics::open_issue_tracker
        ])
        .setup(move |app| {
            let override_dir = own_data().then(data_dir).flatten();
            diagnostics::init(override_dir.as_deref());
            let handle = app.handle().clone();
            popover::setup(&handle);
            popover::load_form(&handle);
            tray::start(&handle);
            sync::start(&handle);
            account::follow(handle.clone());
            providers::refresh(&handle);
            account::publish(&handle);
            reminders::start(&handle);
            hotkey::start(&handle, &hotkey::configured(&handle));
            if let Some(instance) = &instance {
                let handle = handle.clone();
                instance.listen(move |request, gone| {
                    let app = handle.clone();
                    match request {
                        Request::Tools => return Ok(bespex_spexlet::tools::list(&ai::TOOLS)),
                        Request::Call { name, arguments } => {
                            return ai::answer(&app, &name, arguments, gone);
                        }
                        _ => {}
                    }
                    // showing a window waits for the main thread: not on the socket's thread
                    let _ = handle.run_on_main_thread(move || match request {
                        Request::Show => popover::show(&app, None),
                        Request::Toggle => popover::toggle_by_key(&app),
                        Request::Planner => planner::show(&app, None),
                        Request::Tools | Request::Call { .. } => {}
                    });
                    Ok(serde_json::Value::Null)
                })?;
            }
            if show_at_start {
                popover::show(&handle, None);
            }
            if planner_at_start {
                planner::show(&handle, None);
            }
            // keep the lock and the socket for the life of the app
            app.manage(InstanceGuard(Mutex::new(instance)));
            // the shell speaks German only
            updates::check_in_background(&handle, true);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Daylet");

    app.run(|app, event| match event {
        // The popover only hides; the app lives on in the tray until "Beenden".
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        RunEvent::ExitRequested { .. } => planner::keep(app),
        _ => {}
    });
}
