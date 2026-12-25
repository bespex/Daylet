//! The global key that shows or hides the popover, delegated to [`bespex_desktop::hotkey`].

use bespex_desktop::hotkey::HotkeyStatus;
use tauri::{AppHandle, Manager};

use crate::popover;
use daylet_view::Data;

/// Where the key is kept.
const KEY: &str = "toggle_key";

/// The plugin, with the handler: a press toggles the popover.
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    bespex_desktop::hotkey::plugin(popover::toggle_by_key)
}

/// At start: hold the configured key, or note why not.
pub fn start(app: &AppHandle, keys: &str) {
    bespex_desktop::hotkey::start(app, "daylet", keys);
}

/// The key kept on this machine; none at first.
pub fn configured(app: &AppHandle) -> String {
    app.state::<Data>()
        .device_value(KEY)
        .ok()
        .flatten()
        .unwrap_or_default()
}

#[tauri::command]
pub fn toggle_key(app: AppHandle) -> HotkeyStatus {
    bespex_desktop::hotkey::status(&app)
}

/// A new key (empty: none). If it cannot be held, the old one stays and nothing is saved.
#[tauri::command]
pub fn set_toggle_key(app: AppHandle, keys: String) -> Result<(), String> {
    bespex_desktop::hotkey::set_key(&app, &keys, |trimmed| {
        let kept = (!trimmed.is_empty()).then_some(trimmed);
        app.state::<Data>().set_device_value(KEY, kept)
    })
}

/// While the settings record a key, the global one must not fire: the popover would hide.
#[tauri::command]
pub fn suspend_toggle_key(app: AppHandle, suspended: bool) {
    bespex_desktop::hotkey::suspend(&app, suspended);
}
