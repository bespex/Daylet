//! The popover window, after Tasqlet's (`../../Tasqlet/desktop/src-tauri/src/popover.rs`), without
//! its elaboration: prepared hidden at startup, then only shown and hidden. Showing emits
//! `popover-shown`, so the webview can refresh.
//!
//! - X11: next to the tray icon, above it if the panel is at the bottom, below it otherwise.
//! - Wayland: compositors ignore positions; Daylet asks for the top right corner of the screen
//!   under the mouse and the compositor decides.
//! - Losing the focus hides it, except to a drop-down list of its own (X11). A click on the tray icon first takes the focus away, so a click
//!   right after hiding does not show it again. Pinned, it stays.
//! - Form **sidebar** (a setting of this machine): the popover's width, the full height of the work
//!   area, at the edge of the screen half with the tray icon (or the edge chosen). It stays when it
//!   loses the focus, but is kept above other windows only when pinned; tray click, key or
//!   `--toggle` bring it back to the front.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use daylet_view::Data;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow, WindowEvent};

use crate::platform::active_window_is_ours;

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
    /// Pinned: stays when it loses the focus; the sidebar is then kept above other windows.
    pinned: AtomicBool,
    /// Form sidebar instead of popover.
    sidebar: AtomicBool,
    side: Mutex<Side>,
    /// Whether the tray icon was last seen in the left half of its screen.
    tray_left: Mutex<Option<bool>>,
    /// The sidebar went behind other windows when it lost the focus, at this moment.
    lowered: Mutex<Option<Instant>>,
}

/// How Daylet opens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    #[default]
    Popover,
    Sidebar,
}

/// The edge of the sidebar: the half of the screen with the tray icon, or a fixed one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    #[default]
    Auto,
    Left,
    Right,
}

/// Where the form and the edge are kept: on this machine only, like the key.
const FORM: &str = "window_form";
const SIDE: &str = "sidebar_side";

/// What *Einstellungen* show and set.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WindowForm {
    form: Form,
    side: Side,
}

fn kept<T: for<'de> Deserialize<'de> + Default>(app: &AppHandle, key: &str) -> T {
    app.state::<Data>()
        .device_value(key)
        .ok()
        .flatten()
        .and_then(|v| serde_json::from_value(serde_json::Value::String(v)).ok())
        .unwrap_or_default()
}

fn word<T: Serialize>(value: T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

#[tauri::command]
pub fn window_form(app: AppHandle) -> WindowForm {
    WindowForm {
        form: kept(&app, FORM),
        side: kept(&app, SIDE),
    }
}

/// Keep popover or sidebar and the edge; an open window takes the new form at once.
#[tauri::command]
pub fn set_window_form(app: AppHandle, form: Form, side: Side) -> Result<(), String> {
    let data = app.state::<Data>();
    data.set_device_value(FORM, Some(&word(form)))?;
    data.set_device_value(SIDE, Some(&word(side)))?;
    set_form(&app, form, side);
    Ok(())
}

/// Takes the form kept on this machine (at the start) or a new one.
pub fn set_form(app: &AppHandle, form: Form, side: Side) {
    let state = app.state::<PopoverState>();
    state
        .sidebar
        .store(form == Form::Sidebar, Ordering::Relaxed);
    *lock(&state.side) = side;
    if let Some(w) = window(app).filter(|w| w.is_visible().unwrap_or(false)) {
        let _ = w.set_always_on_top(form == Form::Popover || state.pinned.load(Ordering::Relaxed));
        apply(app, &w);
        settle(app, &w);
    }
}

/// Reads the kept form; called once at the start.
pub fn load_form(app: &AppHandle) {
    let WindowForm { form, side } = window_form(app.clone());
    set_form(app, form, side);
}

fn is_sidebar(app: &AppHandle) -> bool {
    app.state::<PopoverState>().sidebar.load(Ordering::Relaxed)
}

/// Pin or unpin: pinned, the popover stays open when another window gets the focus and the sidebar
/// is kept above other windows; unpinned, other windows may cover the sidebar. Hiding unpins.
#[tauri::command]
pub fn set_pinned(app: AppHandle, pinned: bool) {
    let state = app.state::<PopoverState>();
    state.pinned.store(pinned, Ordering::Relaxed);
    if is_sidebar(&app) {
        if pinned {
            *lock(&state.lowered) = None;
        }
        if let Some(w) = window(&app) {
            let _ = w.set_always_on_top(pinned);
        }
    }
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
            let state = handle.state::<PopoverState>();
            if recent(&state.shown_at) || state.pinned.load(Ordering::Relaxed) {
                return;
            }
            // The sidebar stays; the window that took the focus may now cover it.
            if state.sidebar.load(Ordering::Relaxed) {
                *lock(&state.lowered) = Some(Instant::now());
                return;
            }
            // A drop-down list (`<select>`) takes the focus into a menu of its own: then the
            // popover stays. Asked off the main thread, after the window manager has settled.
            let handle = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(BLUR_SETTLE);
                if active_window_is_ours() == Some(true) && !crate::planner::focused(&handle) {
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
        // A click into the sidebar brings it to the front again.
        WindowEvent::Focused(true) => {
            lock(&handle.state::<PopoverState>().lowered).take();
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
    let state = app.state::<PopoverState>();
    let just_hidden = recent(&state.hidden_on_blur);
    // A sidebar behind other windows comes to the front; one that was in front a moment ago (this
    // very click took its focus) hides.
    let behind = lock(&state.lowered).is_some_and(|t| t.elapsed() >= SAME_CLICK);
    let visible = w.is_visible().unwrap_or(false);
    if visible && is_sidebar(app) && behind {
        show(app, at);
    } else if visible {
        hide(app);
    } else if !just_hidden {
        show(app, at);
    }
}

/// The key and `daylet --toggle`: hide it if it is open, else show it. Unlike the tray click no
/// other window takes the focus first, but grabbing the key does for a moment (X11), so the window
/// manager is asked whether the sidebar is still the active window. A sidebar behind other windows
/// comes to the front instead; a pinned one is never hidden by them, only given the focus.
pub fn toggle_by_key(app: &AppHandle) {
    let Some(w) = window(app) else { return };
    let state = app.state::<PopoverState>();
    let visible = w.is_visible().unwrap_or(false);
    let lowered = *lock(&state.lowered);
    let behind = lowered.is_some_and(|at| went_behind(at.elapsed(), active_window_is_ours()));
    if visible && is_sidebar(app) && state.pinned.load(Ordering::Relaxed) {
        let _ = w.set_focus();
        activate_x11(&w);
    } else if visible && is_sidebar(app) && behind {
        show(app, None);
    } else if visible {
        hide(app);
    } else {
        show(app, None);
    }
}

/// Whether a sidebar that lost the focus this long ago really is behind another window, or only the
/// key being pressed took the focus. Where nobody knows the active window, the time decides.
fn went_behind(since: Duration, still_active: Option<bool>) -> bool {
    still_active.map_or(since >= SAME_CLICK, |active| !active)
}

/// Show the popover, at the tray icon if its position is known.
pub fn show(app: &AppHandle, at: Option<(i32, i32)>) {
    let Some(w) = window(app) else { return };
    let state = app.state::<PopoverState>();
    if let Some(p) = at {
        *lock(&state.anchor) = Some(p);
    }
    *lock(&state.shown_at) = Some(Instant::now());
    *lock(&state.lowered) = None;
    // A sidebar brought to the front keeps what it shows; only a window that was hidden starts anew.
    let fresh = !w.is_visible().unwrap_or(false);
    // GTK ignores moves of hidden windows: place, show, place again, invisible until settled.
    set_opacity(app, &w, 0.0);
    apply(app, &w);
    let _ = w.show();
    apply(app, &w);
    settle(app, &w);
    // Above other windows: the popover always, the sidebar only when pinned.
    let _ = w.set_always_on_top(!is_sidebar(app) || state.pinned.load(Ordering::Relaxed));
    let _ = w.set_focus();
    activate_x11(&w);
    if fresh {
        let _ = app.emit_to(LABEL, "popover-shown", ());
        // what the phone did meanwhile
        crate::sync::wake(app);
    }
}

pub fn hide(app: &AppHandle) {
    if let Some(w) = window(app) {
        // The next time it opens, it is not pinned.
        app.state::<PopoverState>()
            .pinned
            .store(false, Ordering::Relaxed);
        let _ = w.hide();
        set_opacity(app, &w, 1.0);
        let _ = app.emit_to(LABEL, "popover-hidden", ());
    }
}

/// Another window of Daylet opens: a popover goes, a pinned one and the sidebar stay.
pub fn make_way(app: &AppHandle) {
    if !is_sidebar(app) && !app.state::<PopoverState>().pinned.load(Ordering::Relaxed) {
        hide(app);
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
    let state = app.state::<PopoverState>();
    let (width, height, (x, y)) = if is_sidebar(app) {
        let work = (area.2 as f64 / scale, area.3 as f64 / scale);
        let width = WIDTH.min(work.0);
        // Seen from a tray click (X11): in which half of its screen the icon sits.
        if let (true, Some((cx, _))) = (crate::platform::is_x11(), anchor) {
            *lock(&state.tray_left) = Some(cx < area.0 + area.2 / 2);
        }
        let left = sidebar_left(*lock(&state.side), *lock(&state.tray_left));
        (width, work.1, sidebar_position(area, physical(width), left))
    } else {
        let anchor = if crate::platform::is_x11() {
            anchor
        } else {
            None
        };
        let at = position(anchor, area, (physical(WIDTH), physical(HEIGHT)));
        (WIDTH, HEIGHT, at)
    };
    let at = PhysicalPosition::new(x, y);
    let goal = (physical(width) as u32, physical(height) as u32);
    let now = w.outer_size().ok().map(|s| (s.width, s.height));
    let resize = now != Some(goal);
    let moved = w.outer_position().ok() != Some(at);
    // Growing, it moves first (else it would reach onto the next screen for a moment); shrinking,
    // it resizes first.
    let grows = now.is_some_and(|(cw, ch)| goal.0 > cw || goal.1 > ch);
    if moved && (grows || !resize) {
        let _ = w.set_position(at);
    }
    if resize {
        let _ = w.set_size(tauri::LogicalSize::new(width, height));
    }
    if moved && resize && !grows {
        let _ = w.set_position(at);
    }
}

/// Which edge the sidebar takes: the chosen one, or the half of the screen with the tray icon (last
/// seen), else the right.
pub fn sidebar_left(side: Side, tray_left: Option<bool>) -> bool {
    match side {
        Side::Left => true,
        Side::Right => false,
        Side::Auto => tray_left.unwrap_or(false),
    }
}

/// The sidebar's top left corner: at the left or right edge of the work area, from its top.
/// Physical pixels.
pub fn sidebar_position(area: (i32, i32, i32, i32), width: i32, left: bool) -> (i32, i32) {
    let (ax, ay, aw, _) = area;
    (if left { ax } else { ax + aw - width.min(aw) }, ay)
}

/// Window managers refuse the focus to windows of background programs, and a tray click does not
/// count as a user action. Without the focus the popover would not hide when clicking elsewhere;
/// activate it the way a pager does (Tasqlet's `activate_x11`).
pub fn activate_x11(w: &WebviewWindow) {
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
    fn pressing_the_key_does_not_put_the_sidebar_behind() {
        let (now, long) = (Duration::from_millis(5), Duration::from_secs(5));
        assert!(!went_behind(now, Some(true)));
        assert!(!went_behind(long, Some(true)));
        assert!(went_behind(now, Some(false)));
        assert!(!went_behind(now, None));
        assert!(went_behind(long, None));
    }

    #[test]
    fn the_sidebar_takes_the_chosen_edge_or_the_side_of_the_icon() {
        assert!(sidebar_left(Side::Left, Some(false)));
        assert!(!sidebar_left(Side::Right, Some(true)));
        assert!(sidebar_left(Side::Auto, Some(true)));
        assert!(!sidebar_left(Side::Auto, None));
        assert_eq!(sidebar_position((0, 30, 1920, 1050), 600, true), (0, 30));
        assert_eq!(
            sidebar_position((0, 30, 1920, 1050), 600, false),
            (1320, 30)
        );
        assert_eq!(
            sidebar_position((1920, 0, 500, 1024), 600, false),
            (1920, 0)
        );
    }

    #[test]
    fn the_form_is_kept_as_a_word() {
        assert_eq!(word(Form::Sidebar), "sidebar");
        assert_eq!(word(Side::Right), "right");
    }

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
