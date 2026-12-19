//! The popover window, after Tasqlet's (`../../Tasqlet/desktop/src-tauri/src/popover.rs`), without
//! its sidebar, elaboration and pinning: prepared hidden at startup, then only shown and hidden.
//! Showing emits `popover-shown`, so the webview can refresh.
//!
//! - X11: next to the tray icon, above it if the panel is at the bottom, below it otherwise.
//! - Wayland: compositors ignore positions; Daylet asks for the top right corner of the screen
//!   under the mouse and the compositor decides.
//! - Losing the focus hides it, except to a drop-down list of its own (X11). A click on the tray icon first takes the focus away, so a click
//!   right after hiding does not show it again.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow, WindowEvent};

pub const LABEL: &str = "popover";
/// Gap between the popover and the tray icon or the screen edge.
const MARGIN: i32 = 8;
/// Events within this time after showing or hiding belong to that same click.
const SAME_CLICK: Duration = Duration::from_millis(400);
/// How long after losing the focus the popover looks where it went.
const BLUR_SETTLE: Duration = Duration::from_millis(120);
/// Size of the popover: one column (app-beschreibung.md §7).
const WIDTH: f64 = 600.0;
const HEIGHT: f64 = 680.0;

#[derive(Default)]
pub struct PopoverState {
    /// Where the tray icon was last clicked (X11 only reports it).
    anchor: Mutex<Option<(i32, i32)>>,
    shown_at: Mutex<Option<Instant>>,
    hidden_on_blur: Mutex<Option<Instant>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn recent(at: &Mutex<Option<Instant>>) -> bool {
    lock(at).is_some_and(|t| t.elapsed() < SAME_CLICK)
}

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

/// Hide on focus loss, hide instead of close.
pub fn setup(app: &AppHandle) {
    app.manage(PopoverState::default());
    let Some(w) = window(app) else { return };
    let handle = app.clone();
    w.on_window_event(move |event| match event {
        WindowEvent::Focused(false) => {
            if recent(&handle.state::<PopoverState>().shown_at) {
                return;
            }
            // A drop-down list (`<select>`) takes the focus into a menu of its own: then the
            // popover stays. Asked off the main thread, after the window manager has settled.
            let handle = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(BLUR_SETTLE);
                if crate::platform::active_window_is_ours() == Some(true) {
                    return;
                }
                let app = handle.clone();
                let _ = handle.run_on_main_thread(move || {
                    let still_away = window(&app).is_some_and(|w| !w.is_focused().unwrap_or(false));
                    if still_away {
                        *lock(&app.state::<PopoverState>().hidden_on_blur) = Some(Instant::now());
                        hide(&app);
                    }
                });
            });
        }
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(&handle);
        }
        _ => {}
    });
}

/// Tray click: show, or hide if it is open.
pub fn toggle(app: &AppHandle, at: Option<(i32, i32)>) {
    let Some(w) = window(app) else { return };
    // Clicking the icon first takes the focus away, which already hid the popover.
    let just_hidden = recent(&app.state::<PopoverState>().hidden_on_blur);
    if w.is_visible().unwrap_or(false) {
        hide(app);
    } else if !just_hidden {
        show(app, at);
    }
}

/// `daylet --toggle` (a key of the desktop): hide it if it is open, else show it. Unlike the tray
/// click no focus is taken away first.
pub fn toggle_by_key(app: &AppHandle) {
    match window(app) {
        Some(w) if w.is_visible().unwrap_or(false) => hide(app),
        Some(_) => show(app, None),
        None => {}
    }
}

/// Show the popover, at the tray icon if its position is known.
pub fn show(app: &AppHandle, at: Option<(i32, i32)>) {
    let Some(w) = window(app) else { return };
    let state = app.state::<PopoverState>();
    if let Some(p) = at {
        *lock(&state.anchor) = Some(p);
    }
    *lock(&state.shown_at) = Some(Instant::now());
    // GTK ignores moves of hidden windows: place, show, place again, invisible until settled.
    set_opacity(app, &w, 0.0);
    apply(app, &w);
    let _ = w.show();
    apply(app, &w);
    settle(app, &w);
    let _ = w.set_always_on_top(true);
    let _ = w.set_focus();
    activate_x11(&w);
    let _ = app.emit_to(LABEL, "popover-shown", ());
}

pub fn hide(app: &AppHandle) {
    if let Some(w) = window(app) {
        let _ = w.hide();
        set_opacity(app, &w, 1.0);
        let _ = app.emit_to(LABEL, "popover-hidden", ());
    }
}

#[tauri::command]
pub fn hide_popover(app: AppHandle) {
    hide(&app);
}

/// The window manager applies a new size a moment later and keeps windows on screen: place again
/// once it has settled (as Maillet and Tasqlet do).
fn settle(app: &AppHandle, w: &WebviewWindow) {
    let (app, w) = (app.clone(), w.clone());
    std::thread::spawn(move || {
        for delay in [80, 200] {
            std::thread::sleep(Duration::from_millis(delay));
            if !w.is_visible().unwrap_or(false) {
                return;
            }
            let (app, w) = (app.clone(), w.clone());
            let _ = app.clone().run_on_main_thread(move || {
                apply(&app, &w);
                set_opacity(&app, &w, 1.0);
            });
        }
    });
}

#[cfg(target_os = "linux")]
fn set_opacity(app: &AppHandle, w: &WebviewWindow, value: f64) {
    use gtk::prelude::WidgetExt;
    let w = w.clone();
    let _ = app.run_on_main_thread(move || {
        if let Ok(g) = w.gtk_window() {
            g.set_opacity(value);
        }
    });
}

#[cfg(not(target_os = "linux"))]
fn set_opacity(_app: &AppHandle, _w: &WebviewWindow, _value: f64) {}

/// Where the popover goes: next to the anchor if known, else the top right of the work area.
/// All values in physical pixels.
pub fn position(
    anchor: Option<(i32, i32)>,
    area: (i32, i32, i32, i32),
    size: (i32, i32),
) -> (i32, i32) {
    let (ax, ay, aw, ah) = area;
    let (width, height) = size;
    let (x, y) = match anchor {
        Some((cx, cy)) => (
            cx - width / 2,
            if cy > ay + ah / 2 {
                cy - height - MARGIN
            } else {
                cy + MARGIN
            },
        ),
        None => (ax + aw - width - MARGIN, ay + MARGIN),
    };
    // Keep it on screen; a popover larger than the screen sticks to the top left.
    let fit = |v: i32, lo: i32, hi: i32| v.min(hi).max(lo);
    (
        fit(x, ax + MARGIN, ax + aw - width - MARGIN),
        fit(y, ay + MARGIN, ay + ah - height - MARGIN),
    )
}

/// Give the window its size and place: next to the icon (X11) or top right on the screen under the
/// mouse. Only what differs is sent, every move shows as a flicker.
fn apply(app: &AppHandle, w: &WebviewWindow) {
    let anchor = *lock(&app.state::<PopoverState>().anchor);
    let point = anchor.or_else(|| app.cursor_position().ok().map(|p| (p.x as i32, p.y as i32)));
    let Some(monitor) = point
        .and_then(|(x, y)| w.monitor_from_point(x as f64, y as f64).ok().flatten())
        .or_else(|| w.primary_monitor().ok().flatten())
    else {
        return;
    };
    let scale = monitor.scale_factor();
    let a = monitor.work_area();
    let area = (
        a.position.x,
        a.position.y,
        a.size.width as i32,
        a.size.height as i32,
    );
    let physical = |v: f64| (v * scale).round() as i32;
    let anchor = if crate::platform::is_x11() {
        anchor
    } else {
        None
    };
    let (x, y) = position(anchor, area, (physical(WIDTH), physical(HEIGHT)));
    let at = PhysicalPosition::new(x, y);
    let goal = (physical(WIDTH) as u32, physical(HEIGHT) as u32);
    if w.outer_size().ok().map(|s| (s.width, s.height)) != Some(goal) {
        let _ = w.set_size(tauri::LogicalSize::new(WIDTH, HEIGHT));
    }
    if w.outer_position().ok() != Some(at) {
        let _ = w.set_position(at);
    }
}

/// Window managers refuse the focus to windows of background programs, and a tray click does not
/// count as a user action. Without the focus the popover would not hide when clicking elsewhere;
/// activate it the way a pager does (Tasqlet's `activate_x11`).
fn activate_x11(w: &WebviewWindow) {
    if !crate::platform::is_x11() {
        return;
    }
    let title = w.title().unwrap_or_default();
    let w = w.clone();
    std::thread::spawn(move || {
        for delay in [0, 150, 250, 400, 700] {
            std::thread::sleep(Duration::from_millis(delay));
            if !w.is_visible().unwrap_or(false) || w.is_focused().unwrap_or(false) {
                return;
            }
            crate::platform::activate_window(&title);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: (i32, i32, i32, i32) = (0, 0, 1920, 1080);
    const SIZE: (i32, i32) = (600, 680);

    #[test]
    fn above_an_icon_in_a_bottom_panel() {
        assert_eq!(position(Some((1800, 1070)), AREA, SIZE), (1312, 382));
    }

    #[test]
    fn below_an_icon_in_a_top_panel() {
        assert_eq!(position(Some((1000, 10)), AREA, SIZE), (700, 18));
    }

    #[test]
    fn top_right_corner_without_anchor() {
        assert_eq!(position(None, AREA, SIZE), (1312, 8));
    }

    #[test]
    fn stays_on_a_small_screen() {
        assert_eq!(position(Some((5, 5)), (0, 0, 800, 600), SIZE), (8, 8));
    }
}
