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
