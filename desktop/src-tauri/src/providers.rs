//! The list of calendar and contacts services (`bespex_dav::providers`) for *Verbindungen*: the
//! shipped copy or the last good download at the start, a fresh one from `bespex/Data` once per
//! start in the background. The address the user types is only searched here.

pub use bespex_dav::providers::Providers;
use bespex_dav::providers::{Provider, Username};
use serde::Serialize;
use tauri::{AppHandle, Manager};

/// The last good download, in the data folder.
const KEPT: &str = "dav-providers-v1.json";

/// Without network, for the start.
pub fn load() -> Providers {
    Providers::load(crate::data_dir().map(|d| d.join(KEPT)))
}

/// Fetches the list once; offline nothing changes.
pub fn refresh(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(e) = app.state::<Providers>().refresh() {
            eprintln!("daylet: provider list: {e}");
        }
    });
}

/// A provider as the connection form shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderDto {
    id: String,
    name: String,
    /// Its first domain, for a placeholder (`name@mailbox.org`).
    domain: String,
    /// It wants a password made for calendar and contacts, not the account's.
    app_password: bool,
    /// What to do on the provider's side first (German).
    note: Option<String>,
    app_password_link: Option<String>,
    docs_link: Option<String>,
    /// The login name for the typed e-mail address.
    user: Option<String>,
    /// The login name is the whole e-mail address (else the part before `@`).
    by_address: bool,
    /// Someone signed in and read and wrote with it.
    tested: bool,
}

/// With the login name if `typed` is an e-mail address.
fn dto(p: &Provider, typed: Option<&str>) -> ProviderDto {
    ProviderDto {
        id: p.id.clone(),
        name: p.name.clone(),
        domain: p.domains.first().cloned().unwrap_or_default(),
        app_password: p.wants_app_password(),
        note: p.note.as_ref().map(|n| n.de.clone()),
        app_password_link: p.links.app_password.clone(),
        docs_link: p.links.docs.clone(),
        user: typed.and_then(|t| p.user_for(t)),
        by_address: p.auth.username == Username::Address,
        tested: p.tested,
    }
}

/// All known services, for the choice in the form.
#[tauri::command]
pub fn providers(app: AppHandle) -> Vec<ProviderDto> {
    let list = app.state::<Providers>().current();
    list.by_name().into_iter().map(|p| dto(p, None)).collect()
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
    .map(|p| dto(p, Some(&typed)))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_gets_the_login_name_for_the_typed_address() {
        let list = Providers::load(None).current();
        let mailbox = list.by_id("mailbox-org").unwrap();
        let shown = dto(mailbox, Some("anna@mailbox.org"));
        assert_eq!(shown.user.as_deref(), Some("anna@mailbox.org"));
        assert!(shown.app_password && shown.by_address);
        assert_eq!(dto(mailbox, None).user, None);
    }
}
