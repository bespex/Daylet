//! Autostart at login, delegated to [`bespex_desktop::autostart`].

use bespex_desktop::autostart::AutostartConfig;

const CONFIG: AutostartConfig<'static> =
    AutostartConfig::new("daylet.desktop", "Daylet", "Your day in the tray", "daylet")
        .with_override_env(crate::DATA_DIR_ENV);

/// Whether Daylet starts at login.
pub fn enabled() -> bool {
    CONFIG.enabled()
}

/// Switch autostart on or off.
pub fn set(on: bool) -> Result<(), String> {
    CONFIG.set(on).map_err(|e| e.to_string())
}
