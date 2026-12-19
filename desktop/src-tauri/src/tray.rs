//! The tray icon via StatusNotifierItem (ksni), as in Tasqlet and Maillet: a left click opens the
//! popover, the menu sits on the right click. A grey dot in the corner shows open shadow today
//! (app-beschreibung.md §7); there is no number, no badge.

use std::sync::Mutex;

use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, ToolTip, TrayMethods};
use tauri::{AppHandle, Manager};

use crate::popover;
use daylet_view::Data;

struct DayletTray {
    app: AppHandle,
    /// Open preparations under *Heute* today.
    open: usize,
    /// The app icon in two sizes, ARGB as the protocol wants.
    icons: Vec<(i32, Vec<u8>)>,
}

#[derive(Default)]
pub struct TrayState {
    handle: Mutex<Option<ksni::Handle<DayletTray>>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Put the icon into the tray. Without a tray host the popover is shown at once, so Daylet is not
/// invisible.
pub fn start(app: &AppHandle) {
    app.manage(TrayState::default());
    let icons = [
        &include_bytes!("../icons/32x32.png")[..],
        &include_bytes!("../icons/64x64.png")[..],
    ]
    .iter()
    .filter_map(|bytes| tauri::image::Image::from_bytes(bytes).ok())
    .map(|img| (img.width() as i32, rgba_to_argb(img.rgba())))
    .collect();
    let tray = DayletTray {
        app: app.clone(),
        open: open_today(app),
        icons,
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        // windows are shown on the main thread only, else GTK loses track of their state
        let show = |app: &AppHandle| {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || popover::show(&handle, None));
        };
        if !crate::platform::tray_host_available().await {
            eprintln!("daylet: no tray host found – on GNOME install the AppIndicator extension");
            show(&app);
        }
        match tray.assume_sni_available(true).spawn().await {
            Ok(handle) => *lock(&app.state::<TrayState>().handle) = Some(handle),
            Err(e) => {
                eprintln!("daylet: no tray icon ({e})");
                show(&app);
            }
        }
    });
}

fn open_today(app: &AppHandle) -> usize {
    app.state::<Data>()
        .open_today(chrono::Local::now().naive_local())
}

/// Show the current state.
pub fn refresh(app: &AppHandle) {
    let Some(handle) = app
        .try_state::<TrayState>()
        .and_then(|s| lock(&s.handle).clone())
    else {
        return;
    };
    let open = open_today(app);
    tauri::async_runtime::spawn(async move {
        handle.update(move |t: &mut DayletTray| t.open = open).await;
    });
}

impl ksni::Tray for DayletTray {
    fn id(&self) -> String {
        "daylet".into()
    }

    fn title(&self) -> String {
        "Daylet".into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        self.icons
            .iter()
            .map(|(size, data)| {
                let mut data = data.clone();
                if self.open > 0 {
                    draw_dot(&mut data, *size);
                }
                Icon {
                    width: *size,
                    height: *size,
                    data,
                }
            })
            .collect()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "Daylet".into(),
            description: match self.open {
                0 => "Heute schattenfrei".into(),
                1 => "Heute noch 1 Vorbereitung offen".into(),
                n => format!("Heute noch {n} Vorbereitungen offen"),
            },
            ..Default::default()
        }
    }

    fn watcher_offline(&self, _reason: ksni::OfflineReason) -> bool {
        // Keep waiting: the panel may start later or restart.
        true
    }

    fn activate(&mut self, x: i32, y: i32) {
        let at = (x != 0 || y != 0).then_some((x, y));
        popover::toggle(&self.app, at);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Öffnen".into(),
                activate: Box::new(|t: &mut Self| popover::show(&t.app, None)),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Beenden".into(),
                activate: Box::new(|t: &mut Self| t.app.exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// Pixels as ARGB32 in network byte order, as StatusNotifierItem expects.
fn rgba_to_argb(rgba: &[u8]) -> Vec<u8> {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[3], p[0], p[1], p[2]])
        .collect()
}

const WHITE: [u8; 4] = [255, 255, 255, 255];
/// The cool grey of shadow (app-beschreibung.md §7), ARGB.
const SHADOW: [u8; 4] = [255, 0x8a, 0x94, 0xa3];

/// A grey dot with a white ring in the bottom right corner. 32 px base, scaled for larger icons.
fn draw_dot(data: &mut [u8], size: i32) {
    let s = (size / 32).max(1);
    let (outer, inner) = (6 * s, 6 * s - (3 * s) / 2);
    let (cx, cy) = (size - outer - 1, size - outer - 1);
    for y in cy - outer..=cy + outer {
        for x in cx - outer..=cx + outer {
            let d = (x - cx).pow(2) + (y - cy).pow(2);
            if d <= outer * outer && (0..size).contains(&x) && (0..size).contains(&y) {
                let i = ((y * size + x) * 4) as usize;
                let px = if d <= inner * inner { SHADOW } else { WHITE };
                data[i..i + 4].copy_from_slice(&px);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgba_becomes_argb() {
        assert_eq!(rgba_to_argb(&[1, 2, 3, 4]), [4, 1, 2, 3]);
    }

    #[test]
    fn the_dot_sits_in_the_bottom_right_corner() {
        let size = 32;
        let mut data = vec![0u8; (size * size * 4) as usize];
        draw_dot(&mut data, size);
        let at = |x: i32, y: i32| {
            let i = ((y * size + x) * 4) as usize;
            [data[i], data[i + 1], data[i + 2], data[i + 3]]
        };
        assert_eq!(at(size - 7, size - 7), SHADOW);
        assert_eq!(at(0, 0), [0, 0, 0, 0]);
    }
}
