//! *Einstellungen*: the reminders (on this machine, and the general times shared by all devices)
//! and the start at login.

use daylet_view::Data;
use daylet_view::notify::NotifyDto;
use tauri::{AppHandle, Manager};

use crate::{autostart, reminders};

#[tauri::command]
pub fn notify_settings(app: AppHandle) -> Result<NotifyDto, String> {
    app.state::<Data>().notify_settings()
}

/// The general reminders, for all devices.
#[tauri::command]
pub fn set_notify_settings(app: AppHandle, settings: NotifyDto) -> Result<(), String> {
    app.state::<Data>().set_notify_settings(&settings)?;
    reminders::wake(&app);
    Ok(())
}

/// Reminders on this machine on or off; switched on, only what comes from now on is announced.
#[tauri::command]
pub fn notify_here(app: AppHandle, on: bool) -> Result<(), String> {
    app.state::<Data>().notify_on_device(on)?;
    reminders::wake(&app);
    Ok(())
}

/// Whether to ask once, with an account, if Daylet should remind and start at login.
#[tauri::command]
pub fn start_question(app: AppHandle) -> Result<bool, String> {
    app.state::<Data>().may_ask_to_remind()
}

/// The answer: only what was agreed to is switched on, and the question does not come again.
#[tauri::command]
pub fn answer_start(app: AppHandle, remind: bool, at_login: bool) -> Result<(), String> {
    if at_login {
        autostart::set(true)?;
    }
    if remind {
        app.state::<Data>().notify_on_device(true)?;
        reminders::wake(&app);
    }
    app.state::<Data>().asked_to_remind()
}

#[tauri::command]
pub async fn notify_test() -> Result<(), String> {
    reminders::test().await
}

#[tauri::command]
pub fn autostart() -> bool {
    autostart::enabled()
}

#[tauri::command]
pub fn set_autostart(on: bool) -> Result<(), String> {
    autostart::set(on)
}
