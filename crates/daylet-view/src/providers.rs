//! Calendar and contacts services Daylet can set up from an e-mail address alone: where discovery
//! starts, what the login name is and whether an app password is needed. The list lives in
//! `bespex/Data` (`dav-providers/v1/providers.json`); a copy ships with the app, the device keeps the
//! last good download and the newest valid one wins ([`newest`]). The address never leaves the
//! device: the list is fetched whole and searched here.
//!
//! Data only, never instructions: a broken known field rejects the whole file, unknown fields are
//! skipped, and a provider with a way to sign in this version does not know is left out.

use serde::{Deserialize, Serialize};

/// Where the list is, below the `main` branch of `bespex/Data`.
pub const PATH: &str = "dav-providers/v1/providers.json";
/// The copy shipped with the app (`tools/update-data.sh` refreshes it).
pub const BUNDLED: &str = include_str!("../data/dav-providers-v1.json");
/// The file is a few kilobytes; larger answers are refused.
pub const MAX_SIZE: usize = 512 * 1024;

#[derive(Debug, Clone, Deserialize)]
pub struct Text {
    pub de: String,
    pub en: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Service {
    pub url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Method {
    Password,
    AppPassword,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Username {
    Address,
    LocalPart,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Auth {
    pub method: Method,
    pub username: Username,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Links {
    pub app_password: Option<String>,
    pub docs: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub domains: Vec<String>,
    pub caldav: Service,
    pub carddav: Option<Service>,
    pub auth: Auth,
    pub note: Option<Text>,
    #[serde(default)]
    pub links: Links,
    pub tested: bool,
    pub checked: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProviderList {
    schema: u32,
    /// `YYYY-MM-DD`, compared as text.
    pub updated: String,
    pub providers: Vec<Provider>,
}

fn is_host(h: &str) -> bool {
    h.contains('.')
        && h.split('.').all(|p| {
            !p.is_empty()
                && p.len() <= 63
                && !p.starts_with('-')
                && !p.ends_with('-')
                && p.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
}

fn is_https(u: &str) -> bool {
    u.strip_prefix("https://")
        .is_some_and(|r| !r.is_empty() && !r.contains(char::is_whitespace))
}

/// Reads and checks a list.
pub fn parse(json: &str) -> Result<ProviderList, String> {
    let mut raw: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    if let Some(all) = raw.get_mut("providers").and_then(|p| p.as_array_mut()) {
        all.retain(|p| {
            let unknown = |key: &str, known: &[&str]| {
                p["auth"][key].as_str().is_some_and(|v| !known.contains(&v))
            };
            !unknown("method", &["password", "app-password"])
                && !unknown("username", &["address", "local-part"])
        });
    }
    let list: ProviderList = serde_json::from_value(raw).map_err(|e| e.to_string())?;
    if list.schema != 1 {
        return Err(format!("schema must be 1, is {}", list.schema));
    }
    let mut domains: Vec<&str> = vec![];
    for (i, p) in list.providers.iter().enumerate() {
        let id = &p.id;
        if id.is_empty() || p.name.is_empty() || list.providers[..i].iter().any(|o| o.id == *id) {
            return Err(format!("provider {id:?}: empty or duplicate id or name"));
        }
        if p.domains.is_empty() {
            return Err(format!("{id}: no domains"));
        }
        for d in &p.domains {
            if !is_host(d) || domains.contains(&d.as_str()) {
                return Err(format!("{id}: domain {d:?} is invalid or used twice"));
            }
            domains.push(d);
        }
        let urls = [Some(&p.caldav.url), p.carddav.as_ref().map(|c| &c.url)];
        let links = [&p.links.app_password, &p.links.docs];
        for u in urls
            .into_iter()
            .chain(links.into_iter().map(Option::as_ref))
        {
            if let Some(u) = u.filter(|u| !is_https(u)) {
                return Err(format!("{id}: {u:?} must be https"));
            }
        }
        if let Some(n) = &p.note
            && (n.de.is_empty() || n.en.is_empty())
        {
            return Err(format!("{id}: the note needs both languages"));
        }
        if p.auth.method == Method::AppPassword
            && p.links.app_password.is_none()
            && p.note.is_none()
        {
            return Err(format!("{id}: an app password needs a note or a link"));
        }
        if p.tested && p.checked.is_none() {
            return Err(format!("{id}: tested without a checked date"));
        }
    }
    Ok(list)
}

/// The shipped copy; a build with a broken one is a bug (tests check it).
pub fn bundled() -> ProviderList {
    parse(BUNDLED).expect("the shipped provider list is valid")
}

/// The newest valid list of a fresh download, the device's last good copy and the shipped one; on
/// equal dates the fresher source wins. Broken files are skipped.
pub fn newest(fetched: Option<&str>, cached: Option<&str>) -> ProviderList {
    let mut best: Option<ProviderList> = None;
    for json in [fetched, cached, Some(BUNDLED)].into_iter().flatten() {
        match parse(json) {
            Ok(list) if best.as_ref().is_none_or(|b| list.updated > b.updated) => {
                best = Some(list);
            }
            Ok(_) => {}
            Err(e) => eprintln!("daylet: {PATH}: ignored ({e})"),
        }
    }
    best.unwrap_or_else(bundled)
}

/// The domain in what the user typed: the part after `@` of an e-mail address, or a bare domain
/// (`mailbox.org`). Nothing for an address with a scheme or a path.
fn domain(typed: &str) -> Option<String> {
    let typed = typed.trim().to_lowercase();
    let domain = match typed.rsplit_once('@') {
        Some((_, d)) => d.trim().to_string(),
        None if typed.contains(['/', ':']) => return None,
        None => typed,
    };
    is_host(&domain).then_some(domain)
}

impl ProviderList {
    /// The provider serving what the user typed (an e-mail address or a domain).
    pub fn find(&self, typed: &str) -> Option<&Provider> {
        let domain = domain(typed)?;
        self.providers.iter().find(|p| p.domains.contains(&domain))
    }

    pub fn by_id(&self, id: &str) -> Option<&Provider> {
        self.providers.iter().find(|p| p.id == id)
    }

    /// All of them for the choice in the connection form, by name.
    pub fn offers(&self) -> Vec<ProviderDto> {
        let mut all: Vec<ProviderDto> = self.providers.iter().map(|p| p.dto(None)).collect();
        all.sort_by_key(|p| p.name.to_lowercase());
        all
    }
}

impl Provider {
    /// The login name for an e-mail address; `None` for something that is not one.
    pub fn user_for(&self, typed: &str) -> Option<String> {
        let typed = typed.trim();
        let (local, domain) = typed.rsplit_once('@')?;
        if local.is_empty() || domain.is_empty() {
            return None;
        }
        Some(match self.auth.username {
            Username::Address => typed.to_string(),
            Username::LocalPart => local.to_string(),
        })
    }

    /// Where its address books are, if not where its calendars are.
    pub fn contacts(&self) -> Option<&str> {
        self.carddav
            .as_ref()
            .map(|c| c.url.as_str())
            .filter(|u| u.trim_end_matches('/') != self.caldav.url.trim_end_matches('/'))
    }

    /// For the connection form; with the login name if `typed` is an e-mail address.
    pub fn dto(&self, typed: Option<&str>) -> ProviderDto {
        ProviderDto {
            id: self.id.clone(),
            name: self.name.clone(),
            domain: self.domains[0].clone(),
            app_password: self.auth.method == Method::AppPassword,
            note: self.note.as_ref().map(|n| n.de.clone()),
            app_password_link: self.links.app_password.clone(),
            docs_link: self.links.docs.clone(),
            user: typed.and_then(|t| self.user_for(t)),
            by_address: self.auth.username == Username::Address,
            tested: self.tested,
        }
    }
}

/// A provider as the connection form shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderDto {
    pub id: String,
    pub name: String,
    /// Its first domain, for a placeholder (`name@mailbox.org`).
    pub domain: String,
    /// It wants a password made for calendar and contacts, not the account's.
    pub app_password: bool,
    /// What to do on the provider's side first (German).
    pub note: Option<String>,
    pub app_password_link: Option<String>,
    pub docs_link: Option<String>,
    /// The login name for the typed e-mail address.
    pub user: Option<String>,
    /// The login name is the whole e-mail address (else the part before `@`).
    pub by_address: bool,
    /// Someone signed in and read and wrote with it.
    pub tested: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn two() -> Value {
        // mailbox.org of the shipped list and an invented second one
        let mut v: Value = serde_json::from_str(BUNDLED).unwrap();
        let list = v["providers"].as_array_mut().unwrap();
        list.retain(|p| p["id"] == "mailbox-org");
        let mut other = list[0].clone();
        other["id"] = json!("beispiel");
        other["name"] = json!("Beispiel");
        other["domains"] = json!(["beispiel.de", "beispiel.net"]);
        other["caldav"]["url"] = json!("https://beispiel.de:8443/");
        other["carddav"]["url"] = json!("https://beispiel.de:8843/");
        other["auth"] = json!({"method": "password", "username": "local-part"});
        other["tested"] = json!(false);
        v["providers"].as_array_mut().unwrap().push(other);
        v
    }

    #[test]
    fn the_shipped_list_is_valid_and_finds_by_address_or_domain() {
        let l = bundled();
        assert_eq!(l.find("Anna@Mailbox.org ").unwrap().id, "mailbox-org");
        assert_eq!(l.find("mailbox.org").unwrap().id, "mailbox-org");
        assert!(l.find("https://dav.mailbox.org/").is_none());
        assert!(l.find("x@example.org").is_none());
        assert!(l.find("").is_none());
    }

    #[test]
    fn the_login_name_follows_the_provider() {
        let l = parse(&two().to_string()).unwrap();
        let mailbox = l.by_id("mailbox-org").unwrap();
        assert_eq!(
            mailbox.user_for(" anna@mailbox.org").as_deref(),
            Some("anna@mailbox.org")
        );
        let other = l.find("anna@beispiel.net").unwrap();
        assert_eq!(other.user_for("anna@beispiel.net").as_deref(), Some("anna"));
        assert_eq!(other.user_for("beispiel.net"), None);
        assert_eq!(mailbox.contacts(), None);
        assert_eq!(other.contacts(), Some("https://beispiel.de:8843/"));
        let dto = other.dto(Some("anna@beispiel.net"));
        assert_eq!(
            (dto.user.as_deref(), dto.app_password),
            (Some("anna"), false)
        );
        assert_eq!(
            l.offers()
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            ["Beispiel", "mailbox.org"]
        );
    }

    #[test]
    fn unknown_fields_are_skipped_but_broken_known_ones_reject() {
        let v = two();
        let mut extra = v.clone();
        extra["providers"][0]["future"] = json!(true);
        extra["something"] = json!(1);
        assert!(parse(&extra.to_string()).is_ok());
        let mut newer = v.clone();
        newer["providers"][0]["auth"]["method"] = json!("passkey");
        assert_eq!(parse(&newer.to_string()).unwrap().providers.len(), 1);
        let mut dup = v.clone();
        dup["providers"][1]["domains"] = dup["providers"][0]["domains"].clone();
        assert!(parse(&dup.to_string()).is_err());
        let mut plain = v.clone();
        plain["providers"][1]["caldav"]["url"] = json!("http://beispiel.de/");
        assert!(parse(&plain.to_string()).is_err());
        let mut untested = v.clone();
        untested["providers"][0]
            .as_object_mut()
            .unwrap()
            .remove("checked");
        assert!(parse(&untested.to_string()).is_err());
        assert!(parse("{").is_err());
    }

    #[test]
    fn the_newest_valid_list_wins() {
        let mut later = two();
        later["updated"] = json!("2099-01-01");
        let later = later.to_string();
        assert_eq!(newest(None, None).updated, bundled().updated);
        assert_eq!(newest(Some(&later), None).updated, "2099-01-01");
        assert_eq!(newest(None, Some(&later)).updated, "2099-01-01");
        // an older download does not replace a newer copy, a broken one is skipped
        let mut older = two();
        older["updated"] = json!("2000-01-01");
        assert_eq!(
            newest(Some(&older.to_string()), Some(&later)).updated,
            "2099-01-01"
        );
        assert_eq!(
            newest(Some("garbage"), None).providers.len(),
            bundled().providers.len()
        );
    }
}
