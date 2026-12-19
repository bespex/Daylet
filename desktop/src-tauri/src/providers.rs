//! The list of calendar and contacts services ([`daylet_view::providers`]) for *Verbindungen*: the
//! shipped copy or the last good download at the start, a fresh one from `bespex/Data` once per
//! start in the background. The address the user types is only searched here.

use std::sync::{Arc, RwLock};

use daylet_view::providers::{self, MAX_SIZE, PATH, ProviderDto, ProviderList};
use tauri::{AppHandle, Manager};

const BASE: &str = "https://raw.githubusercontent.com/bespex/Data/main/";
/// The last good download, in the data folder.
const CACHE: &str = "dav-providers-v1.json";

pub struct Providers(RwLock<Arc<ProviderList>>);

fn cached() -> Option<String> {
    let text = std::fs::read_to_string(crate::data_dir()?.join(CACHE)).ok()?;
    (text.len() <= MAX_SIZE).then_some(text)
}

impl Providers {
    /// Without network, for the start.
    pub fn load() -> Self {
        Self(RwLock::new(Arc::new(providers::newest(
            None,
            cached().as_deref(),
        ))))
    }

    pub fn current(&self) -> Arc<ProviderList> {
        self.0.read().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// Fetches the list once; a valid download is kept for the next start. Offline nothing changes.
pub fn refresh(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let fetched = match daylet_dav::fetch_text(&format!("{BASE}{PATH}"), MAX_SIZE) {
            Ok(json) => match providers::parse(&json) {
                Ok(_) => {
                    if let Some(dir) = crate::data_dir()
                        && let Err(e) = std::fs::create_dir_all(&dir)
                            .and_then(|()| std::fs::write(dir.join(CACHE), &json))
                    {
                        eprintln!("daylet: {CACHE} not written: {e}");
                    }
                    Some(json)
                }
                Err(e) => {
                    eprintln!("daylet: {PATH}: download rejected ({e})");
                    None
                }
            },
            Err(e) => {
                eprintln!("daylet: {PATH}: not fetched ({e}), using the copy at hand");
                None
            }
        };
        let fresh = providers::newest(fetched.as_deref(), cached().as_deref());
        *app.state::<Providers>()
            .0
            .write()
            .unwrap_or_else(|e| e.into_inner()) = Arc::new(fresh);
    });
}

/// All known services, for the choice in the form.
#[tauri::command]
pub fn providers(app: AppHandle) -> Vec<ProviderDto> {
    app.state::<Providers>().current().offers()
}

/// The service of what is typed (an e-mail address or a domain), or the one chosen (`id`; also for
/// an address at a domain of one's own), with the login name for the typed address.
#[tauri::command]
pub fn find_provider(app: AppHandle, typed: String, id: Option<String>) -> Option<ProviderDto> {
    let list = app.state::<Providers>().current();
    match id {
        Some(id) => list.by_id(&id),
        None => list.find(&typed),
    }
    .map(|p| p.dto(Some(&typed)))
}

/// Opens a page of a provider in the browser: only the links of the list, nothing typed.
#[tauri::command]
pub fn open_provider_link(app: AppHandle, id: String, page: String) -> Result<(), String> {
    let list = app.state::<Providers>().current();
    let p = list.by_id(&id).ok_or("Unbekannter Anbieter.")?;
    let link = match page.as_str() {
        "appPassword" => p.links.app_password.as_deref(),
        "docs" => p.links.docs.as_deref(),
        _ => None,
    }
    .ok_or("Keine Seite.")?;
    std::process::Command::new("xdg-open")
        .arg(link)
        .spawn()
        .map(drop)
        .map_err(|e| e.to_string())
}
