//! The planner: an ordinary window (decorated, resizable, in the taskbar) with the outlook over the
//! next months, a time axis and the chosen day side by side. The popover stays the quick look; the
//! planner is made when it is first opened and gone when it is closed. Its size and place are kept
//! on this machine, like the form of the popover.

use daylet_view::{Data, parse_date};
use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};

const LABEL: &str = "planner";
const TITLE: &str = "Daylet Planer";
/// Where size and place are kept: on this machine only.
const FRAME: &str = "planner_frame";
const SIZE: (f64, f64) = (1240.0, 780.0);
const SMALLEST: (f64, f64) = (560.0, 480.0);

/// Size (logical) and place (physical) of the window when it is not maximized.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Frame {
    x: i32,
    y: i32,
    width: f64,
    height: f64,
    maximized: bool,
}

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

fn kept(app: &AppHandle) -> Option<Frame> {
    let text = app.state::<Data>().device_value(FRAME).ok().flatten()?;
    serde_json::from_str(&text).ok()
}

/// Keep size and place; a maximized window keeps those it had before.
pub fn keep(app: &AppHandle) {
    let Some(w) = window(app) else { return };
    let maximized = w.is_maximized().unwrap_or(false);
    let before = kept(app);
    let frame = match (maximized, before) {
        (true, Some(f)) => Frame { maximized, ..f },
        _ => {
            let (Ok(at), Ok(size)) = (w.outer_position(), w.inner_size()) else {
                return;
            };
            let size = size.to_logical::<f64>(w.scale_factor().unwrap_or(1.0));
            Frame {
                x: at.x,
                y: at.y,
                width: size.width,
                height: size.height,
                maximized,
            }
        }
    };
    if let Ok(text) = serde_json::to_string(&frame)
        && let Err(e) = app.state::<Data>().set_device_value(FRAME, Some(&text))
    {
        eprintln!("daylet: the planner's place is not kept: {e}");
    }
}

/// Whether the window has the focus: then a click left the popover, though it stayed in Daylet.
pub fn focused(app: &AppHandle) -> bool {
    window(app).is_some_and(|w| w.is_focused().unwrap_or(false))
}

/// Open the planner or bring it to the front, on `date` if one is given. Main thread only.
pub fn show(app: &AppHandle, date: Option<&str>) {
    if let Some(w) = window(app) {
        let _ = w.unminimize();
        let _ = w.set_focus();
        crate::popover::activate_x11(&w);
        if let Some(date) = date {
            let _ = app.emit_to(LABEL, "planner-day", date);
        }
        return;
    }
    if let Err(e) = open(app, date) {
        eprintln!("daylet: the planner cannot be opened: {e}");
    }
}

fn open(app: &AppHandle, date: Option<&str>) -> tauri::Result<()> {
    let page = match date {
        Some(date) => format!("index.html#planner/{date}"),
        None => "index.html#planner".into(),
    };
    let frame = kept(app);
    let (width, height) = frame.map_or(SIZE, |f| (f.width, f.height));
    let w = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(page.into()))
        .title(TITLE)
        .inner_size(width.max(SMALLEST.0), height.max(SMALLEST.1))
        .min_inner_size(SMALLEST.0, SMALLEST.1)
        .visible(false)
        .build()?;
    // back to its place, unless that screen is gone
    if let Some(f) = frame {
        let seen = w
            .monitor_from_point(f64::from(f.x) + 40.0, f64::from(f.y) + 10.0)
            .ok()
            .flatten()
            .is_some();
        if seen {
            let _ = w.set_position(PhysicalPosition::new(f.x, f.y));
        }
        if f.maximized {
            let _ = w.maximize();
        }
    }
    w.show()?;
    let _ = w.set_focus();
    crate::popover::activate_x11(&w);
    let handle = app.clone();
    w.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { .. } = event {
            keep(&handle);
        }
    });
    Ok(())
}

/// *Planer* in the popover, on the day seen there; an unpinned popover makes way.
#[tauri::command]
pub fn open_planner(app: AppHandle, date: Option<String>) -> Result<(), String> {
    if let Some(date) = &date {
        parse_date(date)?;
    }
    let handle = app.clone();
    app.run_on_main_thread(move || {
        crate::popover::make_way(&handle);
        show(&handle, date.as_deref());
    })
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_is_kept_as_text() {
        let frame = Frame {
            x: -1200,
            y: 40,
            width: 1000.0,
            height: 700.5,
            maximized: true,
        };
        let text = serde_json::to_string(&frame).unwrap();
        assert_eq!(serde_json::from_str::<Frame>(&text).unwrap(), frame);
    }
}
