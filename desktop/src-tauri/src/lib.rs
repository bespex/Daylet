//! Desktop shell of Daylet: tray, popover window and the bridge to the core. Domain logic belongs
//! in `daylet-core`.
//!
//! This is the first frame (umsetzung.md step 3): the data are the example of the click dummy,
//! held in memory. Calendar, single instance, `--toggle`, settings and i18n follow.

mod platform;
mod popover;
mod tray;
mod view;

use tauri::RunEvent;

pub fn run() {
    let today = chrono::Local::now().date_naive();
    let app = tauri::Builder::default()
        .manage(daylet_view::Data::example(today))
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
