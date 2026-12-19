//! A small CalDAV/CardDAV client (umsetzung.md §2, §3.3): discovery from an address, the
//! collections of an account, a new task list, entries read and written with their ETags, and the
//! changes of a collection through `sync-collection` (RFC 6578) with a fallback on the ctag.
//!
//! It knows nothing of Daylet: what an entry means is up to the caller. Everything is blocking;
//! the caller decides on which thread it runs. Requests carry nothing but what they need: no
//! cookies, no `User-Agent`.

#[cfg(feature = "testing")]
pub mod testing;
mod xml;

use std::fmt;
use std::time::Duration;

use reqwest::blocking::{Client as Http, Response};
use reqwest::header::{
    CONTENT_TYPE, ETAG, HeaderMap, HeaderValue, IF_MATCH, IF_NONE_MATCH, LOCATION, USER_AGENT,
};
use reqwest::{Method, StatusCode};

pub use reqwest::Url;
use xml::{APPLE, CALDAV, CARDDAV, CS, DAV, escape};

/// How many entries one multiget asks for.
const MULTIGET: usize = 100;

#[derive(Debug)]
pub enum Error {
    /// The address cannot be used.
    Address(String),
    /// No connection, a timeout, TLS.
    Network(String),
    /// User name or password not accepted.
    Unauthorized,
    /// The server answered something unexpected.
    Status {
        method: String,
        url: Url,
        status: u16,
    },
    /// The answer could not be read.
    Answer(String),
    /// The address leads to no calendars.
    NotFound(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Address(a) => write!(f, "unusable address: {a}"),
            Self::Network(e) => write!(f, "network: {e}"),
            Self::Unauthorized => write!(f, "user name or password not accepted"),
            Self::Status {
                method,
                url,
                status,
            } => write!(f, "{method} {url}: status {status}"),
            Self::Answer(e) => write!(f, "unreadable answer: {e}"),
            Self::NotFound(what) => write!(f, "not found: {what}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// What a collection holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Calendar,
    AddressBook,
}

/// Where an account keeps its collections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Homes {
    pub principal: Url,
    pub calendars: Option<Url>,
    pub address_books: Option<Url>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collection {
    pub url: Url,
    pub kind: Kind,
    pub name: Option<String>,
    /// Calendar components it accepts (`VEVENT`, `VTODO`); empty if the server does not say.
    pub components: Vec<String>,
    /// `#rrggbb` (the server may send `#rrggbbaa`; the alpha is dropped).
    pub color: Option<String>,
    pub ctag: Option<String>,
    pub sync_token: Option<String>,
    /// The user may write into it (`current-user-privilege-set`; a server that does not say: yes).
    pub writable: bool,
}

impl Collection {
    /// Whether it takes entries of this component (a server that does not say takes all).
    pub fn accepts(&self, component: &str) -> bool {
        self.components.is_empty() || self.components.iter().any(|c| c == component)
    }
}

/// An entry known by its address and ETag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ref {
    pub url: Url,
    pub etag: Option<String>,
}

/// An entry with its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub url: Url,
    pub etag: Option<String>,
    pub body: String,
}

/// The condition a write depends on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Precondition {
    /// Only if the entry does not exist yet (`If-None-Match: *`).
    Create,
    /// Only if the entry is still at this ETag (`If-Match`).
    Unchanged(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Written {
    /// Stored; the new ETag, if the server says it.
    Stored { etag: Option<String> },
    /// The precondition failed: someone else changed (or created) the entry. Read it again.
    Conflict,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deleted {
    Done,
    /// The entry changed since that ETag.
    Conflict,
    /// It was gone already.
    Gone,
}

/// How far a collection was read last time.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SyncState {
    #[default]
    Never,
    /// The server's `sync-token`.
    Token(String),
    /// The ctag, for servers without `sync-collection`.
    Ctag(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Changes {
    /// Only what changed since the state given.
    Delta {
        changed: Vec<Ref>,
        removed: Vec<Url>,
        next: SyncState,
    },
    /// All entries of the collection: what is not among them was removed.
    Full { entries: Vec<Ref>, next: SyncState },
    /// Nothing changed (ctag the same).
    Unchanged,
}

/// How long one answer may take. Some servers (Open-Xchange at mailbox.org) need well over a minute
/// for the events of a large calendar when their cache is cold.
const ANSWER: Duration = Duration::from_secs(180);
/// Answers slower than this are written to the log.
const SLOW: Duration = Duration::from_secs(5);

/// A plain https client with the built-in roots, as the DAV client has it.
fn http(timeout: Duration) -> Result<Http> {
    let roots = webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .filter_map(|c| reqwest::Certificate::from_der(c.as_ref()).ok());
    Http::builder()
        .tls_certs_only(roots)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(15))
        .timeout(timeout)
        .build()
        .map_err(|e| Error::Network(e.to_string()))
}

/// One client per user and server for all reads: it keeps its connections open and the session
/// cookies the server sets, so the server sees one session instead of a new sign-in per read
/// (Open-Xchange lists each one under the account's devices). Separate per user and password, so a
/// session never serves another account or outlives a changed password.
fn shared(user: &str, password: &str, base: &Url) -> Result<Http> {
    use std::collections::HashMap;
    use std::hash::{DefaultHasher, Hash, Hasher};
    use std::sync::{Mutex, OnceLock};
    /// user, server origin and a hash of the password
    type Key = (String, String, u64);
    static CLIENTS: OnceLock<Mutex<HashMap<Key, Http>>> = OnceLock::new();
    let mut h = DefaultHasher::new();
    password.hash(&mut h);
    let key = (
        user.to_string(),
        base.origin().ascii_serialization(),
        h.finish(),
    );
    let mut all = CLIENTS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(h) = all.get(&key) {
        return Ok(h.clone());
    }
    let roots = webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .filter_map(|c| reqwest::Certificate::from_der(c.as_ref()).ok());
    let built = Http::builder()
        .tls_certs_only(roots)
        .redirect(reqwest::redirect::Policy::none())
        .cookie_store(true)
        .connect_timeout(Duration::from_secs(15))
        .timeout(ANSWER)
        .build()
        .map_err(|e| Error::Network(e.to_string()))?;
    all.insert(key, built.clone());
    Ok(built)
}

/// A small text file over https without sign-in (a shared data file), refused above `max` bytes.
pub fn fetch_text(address: &str, max: usize) -> Result<String> {
    let url = Url::parse(address).map_err(|e| Error::Address(format!("{address}: {e}")))?;
    if url.scheme() != "https" {
        return Err(Error::Address(format!("{address}: only https")));
    }
    let answer = http(Duration::from_secs(10))?
        .get(url.clone())
        .header(USER_AGENT, concat!("Daylet/", env!("CARGO_PKG_VERSION")))
        .send()
        .map_err(|e| Error::Network(e.to_string()))?;
    let status = answer.status();
    if !status.is_success() {
        return Err(Error::Status {
            method: "GET".into(),
            url,
            status: status.as_u16(),
        });
    }
    if answer.content_length().is_some_and(|n| n as usize > max) {
        return Err(Error::Answer(format!("larger than {max} bytes")));
    }
    let text = answer.text().map_err(|e| Error::Answer(e.to_string()))?;
    if text.len() > max {
        return Err(Error::Answer(format!("larger than {max} bytes")));
    }
    Ok(text)
}

/// An account on a CalDAV/CardDAV server.
pub struct Client {
    http: Http,
    base: Url,
    user: String,
    password: String,
}

impl Client {
    /// An account at `address` (`https://dav.example.org/` or a deeper path). Plain `http` is
    /// accepted only for `localhost` and `127.0.0.1`, for tests.
    pub fn new(address: &str, user: &str, password: &str) -> Result<Self> {
        let base = Url::parse(address).map_err(|e| Error::Address(format!("{address}: {e}")))?;
        let local = matches!(base.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if base.scheme() != "https" && !(base.scheme() == "http" && local) {
            return Err(Error::Address(format!("{address}: only https")));
        }
        let http = shared(user, password, &base)?;
        Ok(Self {
            http,
            base,
            user: user.into(),
            password: password.into(),
        })
    }

    /// Finds the principal and its homes: first through `/.well-known/caldav` (and `carddav`), then
    /// at the address itself.
    pub fn discover(&self) -> Result<Homes> {
        let mut starts = Vec::new();
        if matches!(self.base.path(), "" | "/") {
            starts.push(self.join("/.well-known/caldav")?);
        }
        starts.push(self.base.clone());
        let mut principal = None;
        for start in starts {
            match self.principal_at(&start) {
                Ok(Some(p)) => {
                    principal = Some(p);
                    break;
                }
                Ok(None) | Err(Error::Status { .. }) | Err(Error::Answer(_)) => continue,
                Err(e) => return Err(e),
            }
        }
        let principal =
            principal.ok_or_else(|| Error::NotFound(format!("principal at {}", self.base)))?;
        let (responses, _) = self.propfind(
            &principal,
            0,
            &[
                (CALDAV, "calendar-home-set"),
                (CARDDAV, "addressbook-home-set"),
            ],
        )?;
        let home = |ns, name| -> Result<Option<Url>> {
            responses
                .iter()
                .find_map(|r| r.prop(ns, name).and_then(|p| p.href().map(String::from)))
                .map(|h| self.resolve(&principal, &h))
                .transpose()
        };
        let calendars = home(CALDAV, "calendar-home-set")?;
        let mut address_books = home(CARDDAV, "addressbook-home-set")?;
        if address_books.is_none() && matches!(self.base.path(), "" | "/") {
            // some servers announce the address books only on their CardDAV entry
            let start = self.join("/.well-known/carddav")?;
            if let Ok(Some(p)) = self.principal_at(&start)
                && let Ok((rs, _)) = self.propfind(&p, 0, &[(CARDDAV, "addressbook-home-set")])
            {
                address_books = rs
                    .iter()
                    .find_map(|r| {
                        r.prop(CARDDAV, "addressbook-home-set")
                            .and_then(|p| p.href().map(String::from))
                    })
                    .map(|h| self.resolve(&p, &h))
                    .transpose()?;
            }
        }
        if calendars.is_none() && address_books.is_none() {
            return Err(Error::NotFound(format!("calendars of {principal}")));
        }
        Ok(Homes {
            principal,
            calendars,
            address_books,
        })
    }

    /// The calendars and address books directly below `home`.
    pub fn collections(&self, home: &Url) -> Result<Vec<Collection>> {
        let (responses, _) = self.propfind(
            home,
            1,
            &[
                (DAV, "resourcetype"),
                (DAV, "displayname"),
                (CALDAV, "supported-calendar-component-set"),
                (APPLE, "calendar-color"),
                (CS, "getctag"),
                (DAV, "sync-token"),
                (DAV, "current-user-privilege-set"),
            ],
        )?;
        let mut found = Vec::new();
        for r in &responses {
            let url = self.resolve(home, &r.href)?;
            if same(&url, home) {
                continue;
            }
            let Some(types) = r.prop(DAV, "resourcetype") else {
                continue;
            };
            let kind = if types.child(CALDAV, "calendar").is_some() {
                Kind::Calendar
            } else if types.child(CARDDAV, "addressbook").is_some() {
                Kind::AddressBook
            } else {
                continue;
            };
            found.push(Collection {
                url,
                kind,
                name: r.text(DAV, "displayname"),
                components: r
                    .prop(CALDAV, "supported-calendar-component-set")
                    .map(|set| {
                        set.all(CALDAV, "comp")
                            .filter_map(|c| c.attr_name.clone().or_else(|| Some(c.text.clone())))
                            .filter(|n| !n.is_empty())
                            .collect()
                    })
                    .unwrap_or_default(),
                color: r.text(APPLE, "calendar-color").map(|c| {
                    if c.len() == 9 && c.starts_with('#') {
                        c[..7].to_string()
                    } else {
                        c
                    }
                }),
                ctag: r.text(CS, "getctag"),
                sync_token: r.text(DAV, "sync-token"),
                writable: r.prop(DAV, "current-user-privilege-set").is_none_or(|set| {
                    set.all(DAV, "privilege").any(|p| {
                        ["write", "write-content", "all"]
                            .iter()
                            .any(|w| p.child(DAV, w).is_some())
                    })
                }),
            });
        }
        Ok(found)
    }

    /// Creates a calendar named `name` for these components below `home` and returns it as the
    /// server keeps it. Some servers choose the address themselves; then it is found by its name.
    pub fn make_calendar(&self, home: &Url, name: &str, components: &[&str]) -> Result<Collection> {
        let comps: String = components
            .iter()
            .map(|c| format!(r#"<c:comp name="{}"/>"#, escape(c)))
            .collect();
        let body = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<c:mkcalendar xmlns:d="DAV:" xmlns:c="{CALDAV}">
  <d:set><d:prop>
    <d:displayname>{}</d:displayname>
    <c:supported-calendar-component-set>{comps}</c:supported-calendar-component-set>
  </d:prop></d:set>
</c:mkcalendar>"#,
            escape(name)
        );
        self.make(home, "MKCALENDAR", &body, name)
    }

    /// Creates an address book named `name` below `home` (extended `MKCOL`, RFC 5689).
    pub fn make_address_book(&self, home: &Url, name: &str) -> Result<Collection> {
        let body = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<d:mkcol xmlns:d="DAV:" xmlns:a="{CARDDAV}">
  <d:set><d:prop>
    <d:resourcetype><d:collection/><a:addressbook/></d:resourcetype>
    <d:displayname>{}</d:displayname>
  </d:prop></d:set>
</d:mkcol>"#,
            escape(name)
        );
        self.make(home, "MKCOL", &body, name)
    }

    fn make(&self, home: &Url, verb: &str, body: &str, name: &str) -> Result<Collection> {
        let target = home
            .join(&format!("{}/", unique_slug()))
            .map_err(|e| Error::Address(e.to_string()))?;
        let response = self.send(
            method(verb),
            &target,
            None,
            Some(body.to_string()),
            xml_headers(),
        )?;
        let status = response.status();
        if !status.is_success() {
            return Err(self.status_error(verb, &target, status));
        }
        let all = self.collections(home)?;
        let made = all
            .iter()
            .find(|c| same(&c.url, &target))
            .or_else(|| all.iter().find(|c| c.name.as_deref() == Some(name)))
            .cloned();
        made.ok_or_else(|| Error::NotFound(format!("new collection {name}")))
    }

    /// The address of a new entry named `name` (e.g. `daylet-prep-1.ics`) in `collection`.
    pub fn entry_url(&self, collection: &Url, name: &str) -> Result<Url> {
        let encoded: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || "-_.@".contains(c) {
                    c.to_string()
                } else {
                    let mut buf = [0; 4];
                    c.encode_utf8(&mut buf)
                        .bytes()
                        .map(|b| format!("%{b:02X}"))
                        .collect()
                }
            })
            .collect();
        dir(collection)
            .join(&encoded)
            .map_err(|e| Error::Address(e.to_string()))
    }

    /// All entries of a collection with their ETags, without content.
    pub fn list(&self, collection: &Url) -> Result<Vec<Ref>> {
        let collection = dir(collection);
        let (responses, _) =
            self.propfind(&collection, 1, &[(DAV, "getetag"), (DAV, "resourcetype")])?;
        let mut refs = Vec::new();
        for r in responses {
            let url = self.resolve(&collection, &r.href)?;
            let is_collection = r
                .prop(DAV, "resourcetype")
                .is_some_and(|t| !t.children.is_empty());
            if same(&url, &collection) || is_collection {
                continue;
            }
            refs.push(Ref {
                url,
                etag: r.text(DAV, "getetag"),
            });
        }
        Ok(refs)
    }

    /// The content of these entries of `collection`, fetched in batches. Entries gone in the
    /// meantime are left out.
    pub fn get_many(&self, collection: &Url, kind: Kind, urls: &[Url]) -> Result<Vec<Entry>> {
        let collection = dir(collection);
        let (report, ns, data) = match kind {
            Kind::Calendar => ("calendar-multiget", CALDAV, "calendar-data"),
            Kind::AddressBook => ("addressbook-multiget", CARDDAV, "address-data"),
        };
        let mut entries = Vec::new();
        for batch in urls.chunks(MULTIGET) {
            let hrefs: String = batch
                .iter()
                .map(|u| format!("<d:href>{}</d:href>", escape(u.path())))
                .collect();
            let body = format!(
                r#"<?xml version="1.0" encoding="utf-8"?>
<x:{report} xmlns:d="DAV:" xmlns:x="{ns}">
  <d:prop><d:getetag/><x:{data}/></d:prop>
  {hrefs}
</x:{report}>"#
            );
            let (responses, _) = self.report(&collection, 1, body)?;
            for r in responses {
                if let Some(body) = r.prop(ns, data) {
                    entries.push(Entry {
                        url: self.resolve(&collection, &r.href)?,
                        etag: r.text(DAV, "getetag"),
                        body: body.text.clone(),
                    });
                }
            }
        }
        Ok(entries)
    }

    /// The events of a calendar with an occurrence between `start` and `end` (UTC as in iCalendar,
    /// `20261218T000000Z`), with their content. Recurring events come whole; expanding them is up
    /// to the caller.
    pub fn events_between(&self, collection: &Url, start: &str, end: &str) -> Result<Vec<Entry>> {
        let collection = dir(collection);
        let body = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<c:calendar-query xmlns:d="DAV:" xmlns:c="{CALDAV}">
  <d:prop><d:getetag/><c:calendar-data/></d:prop>
  <c:filter><c:comp-filter name="VCALENDAR"><c:comp-filter name="VEVENT">
    <c:time-range start="{}" end="{}"/>
  </c:comp-filter></c:comp-filter></c:filter>
</c:calendar-query>"#,
            escape(start),
            escape(end)
        );
        let (responses, _) = self.report(&collection, 1, body)?;
        let mut entries = Vec::new();
        for r in responses {
            if let Some(data) = r.prop(CALDAV, "calendar-data") {
                entries.push(Entry {
                    url: self.resolve(&collection, &r.href)?,
                    etag: r.text(DAV, "getetag"),
                    body: data.text.clone(),
                });
            }
        }
        Ok(entries)
    }

    /// One entry, or `None` if it does not exist.
    pub fn get(&self, url: &Url) -> Result<Option<Entry>> {
        let response = self.send(Method::GET, url, None, None, HeaderMap::new())?;
        match response.status() {
            StatusCode::NOT_FOUND | StatusCode::GONE => Ok(None),
            s if s.is_success() => {
                let etag = etag(&response);
                let body = response.text().map_err(|e| Error::Network(e.to_string()))?;
                Ok(Some(Entry {
                    url: url.clone(),
                    etag,
                    body,
                }))
            }
            s => Err(self.status_error("GET", url, s)),
        }
    }

    /// Writes an entry if `condition` holds. `kind` sets the content type.
    pub fn put(
        &self,
        url: &Url,
        kind: Kind,
        body: &str,
        condition: &Precondition,
    ) -> Result<Written> {
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static(match kind {
                Kind::Calendar => "text/calendar; charset=utf-8",
                Kind::AddressBook => "text/vcard; charset=utf-8",
            }),
        );
        match condition {
            Precondition::Create => {
                headers.insert(IF_NONE_MATCH, HeaderValue::from_static("*"));
            }
            Precondition::Unchanged(tag) => {
                headers.insert(IF_MATCH, header(tag)?);
            }
        }
        let response = self.send(Method::PUT, url, None, Some(body.to_string()), headers)?;
        match response.status() {
            StatusCode::PRECONDITION_FAILED => Ok(Written::Conflict),
            s if s.is_success() => Ok(Written::Stored {
                etag: etag(&response),
            }),
            s => Err(self.status_error("PUT", url, s)),
        }
    }

    /// Deletes an entry; with an ETag only if it is still at that state.
    pub fn delete(&self, url: &Url, etag: Option<&str>) -> Result<Deleted> {
        let mut headers = HeaderMap::new();
        if let Some(tag) = etag {
            headers.insert(IF_MATCH, header(tag)?);
        }
        let response = self.send(Method::DELETE, url, None, None, headers)?;
        match response.status() {
            StatusCode::PRECONDITION_FAILED => Ok(Deleted::Conflict),
            StatusCode::NOT_FOUND | StatusCode::GONE => Ok(Deleted::Gone),
            s if s.is_success() => Ok(Deleted::Done),
            s => Err(self.status_error("DELETE", url, s)),
        }
    }

    /// What changed in `collection` since `since`: through `sync-collection` where the server
    /// offers it, otherwise by the ctag and a full listing.
    pub fn changes(&self, collection: &Url, since: &SyncState) -> Result<Changes> {
        let collection = dir(collection);
        let token = match since {
            SyncState::Never => Some(""),
            SyncState::Token(t) => Some(t.as_str()),
            SyncState::Ctag(_) => None,
        };
        let mut token_expired = false;
        if let Some(token) = token {
            let body = format!(
                r#"<?xml version="1.0" encoding="utf-8"?>
<d:sync-collection xmlns:d="DAV:">
  <d:sync-token>{}</d:sync-token>
  <d:sync-level>1</d:sync-level>
  <d:prop><d:getetag/></d:prop>
</d:sync-collection>"#,
                escape(token)
            );
            match self.report_raw(&collection, 0, body)? {
                Ok(text) => {
                    let (responses, next) = xml::multistatus(&text).map_err(Error::Answer)?;
                    let mut changed = Vec::new();
                    let mut removed = Vec::new();
                    for r in responses {
                        let url = self.resolve(&collection, &r.href)?;
                        if same(&url, &collection) {
                            continue;
                        }
                        if matches!(r.status, Some(404 | 410)) {
                            removed.push(url);
                        } else {
                            changed.push(Ref {
                                url,
                                etag: r.text(DAV, "getetag"),
                            });
                        }
                    }
                    let next = next.ok_or_else(|| Error::Answer("sync without token".into()))?;
                    return Ok(Changes::Delta {
                        changed,
                        removed,
                        next: SyncState::Token(next),
                    });
                }
                Err((status, text)) => {
                    // an expired token is worth a fresh one; anything else means no sync here
                    token_expired = !token.is_empty()
                        && matches!(status.as_u16(), 403 | 409)
                        && text.contains("valid-sync-token");
                }
            }
        }
        let (responses, _) =
            self.propfind(&collection, 0, &[(CS, "getctag"), (DAV, "sync-token")])?;
        let ctag = responses.iter().find_map(|r| r.text(CS, "getctag"));
        let fresh = responses.iter().find_map(|r| r.text(DAV, "sync-token"));
        if let (SyncState::Ctag(old), Some(now)) = (since, &ctag)
            && old == now
        {
            return Ok(Changes::Unchanged);
        }
        let next = match (token_expired, fresh, ctag) {
            (true, Some(t), _) => SyncState::Token(t),
            (_, _, Some(c)) => SyncState::Ctag(c),
            _ => SyncState::Never,
        };
        Ok(Changes::Full {
            entries: self.list(&collection)?,
            next,
        })
    }

    // ---- requests ----

    fn principal_at(&self, start: &Url) -> Result<Option<Url>> {
        let (responses, _) = self.propfind(start, 0, &[(DAV, "current-user-principal")])?;
        responses
            .iter()
            .find_map(|r| {
                r.prop(DAV, "current-user-principal")
                    .and_then(|p| p.href().map(String::from))
            })
            .map(|h| self.resolve(start, &h))
            .transpose()
    }

    fn propfind(
        &self,
        url: &Url,
        depth: u8,
        props: &[(&str, &str)],
    ) -> Result<(Vec<xml::Response>, Option<String>)> {
        let names: String = props
            .iter()
            .map(|(ns, name)| format!(r#"<{name} xmlns="{ns}"/>"#))
            .collect();
        let body = format!(
            r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop>{names}</d:prop></d:propfind>"#
        );
        let response = self.send(
            method("PROPFIND"),
            url,
            Some(depth),
            Some(body),
            xml_headers(),
        )?;
        let status = response.status();
        if status != StatusCode::MULTI_STATUS {
            return Err(self.status_error("PROPFIND", url, status));
        }
        let text = response.text().map_err(|e| Error::Network(e.to_string()))?;
        xml::multistatus(&text).map_err(Error::Answer)
    }

    fn report(
        &self,
        url: &Url,
        depth: u8,
        body: String,
    ) -> Result<(Vec<xml::Response>, Option<String>)> {
        match self.report_raw(url, depth, body)? {
            Ok(text) => xml::multistatus(&text).map_err(Error::Answer),
            Err((status, _)) => Err(self.status_error("REPORT", url, status)),
        }
    }

    /// A REPORT: the multistatus text, or the status and body of a refusal.
    fn report_raw(
        &self,
        url: &Url,
        depth: u8,
        body: String,
    ) -> Result<std::result::Result<String, (StatusCode, String)>> {
        let response = self.send(
            method("REPORT"),
            url,
            Some(depth),
            Some(body),
            xml_headers(),
        )?;
        let status = response.status();
        let text = response.text().map_err(|e| Error::Network(e.to_string()))?;
        Ok(if status == StatusCode::MULTI_STATUS {
            Ok(text)
        } else {
            Err((status, text))
        })
    }

    /// Sends a request and follows redirects itself, keeping the method (WebDAV servers redirect
    /// `PROPFIND` on `.well-known`). Credentials go along only over https or to the same host.
    fn send(
        &self,
        method: Method,
        url: &Url,
        depth: Option<u8>,
        body: Option<String>,
        headers: HeaderMap,
    ) -> Result<Response> {
        let mut url = url.clone();
        for _ in 0..6 {
            let mut request = self
                .http
                .request(method.clone(), url.clone())
                .headers(headers.clone());
            if url.scheme() == "https" || url.host_str() == self.base.host_str() {
                request = request.basic_auth(&self.user, Some(&self.password));
            }
            if let Some(depth) = depth {
                request = request.header("Depth", depth.to_string());
            }
            if let Some(body) = &body {
                request = request.body(body.clone());
            }
            let asked = std::time::Instant::now();
            let response = request.send().map_err(|e| {
                if e.is_timeout() {
                    eprintln!(
                        "daylet-dav: {method} {} took longer than allowed",
                        url.path()
                    );
                }
                Error::Network(e.to_string())
            })?;
            if asked.elapsed() > SLOW {
                // which answers keep the user waiting, for whoever looks at the log
                eprintln!(
                    "daylet-dav: {method} {} answered after {:.1} s",
                    url.path(),
                    asked.elapsed().as_secs_f32()
                );
            }
            let status = response.status();
            if status == StatusCode::UNAUTHORIZED {
                return Err(Error::Unauthorized);
            }
            if status.is_redirection()
                && let Some(location) = response
                    .headers()
                    .get(LOCATION)
                    .and_then(|l| l.to_str().ok())
            {
                url = url
                    .join(location)
                    .map_err(|e| Error::Answer(format!("redirect to {location}: {e}")))?;
                continue;
            }
            return Ok(response);
        }
        Err(Error::Answer(format!("too many redirects from {url}")))
    }

    fn join(&self, path: &str) -> Result<Url> {
        self.base
            .join(path)
            .map_err(|e| Error::Address(e.to_string()))
    }

    fn resolve(&self, against: &Url, href: &str) -> Result<Url> {
        against
            .join(href)
            .map_err(|e| Error::Answer(format!("href {href}: {e}")))
    }

    fn status_error(&self, method: &str, url: &Url, status: StatusCode) -> Error {
        Error::Status {
            method: method.into(),
            url: url.clone(),
            status: status.as_u16(),
        }
    }
}

fn method(name: &str) -> Method {
    Method::from_bytes(name.as_bytes()).expect("a valid method name")
}

fn xml_headers() -> HeaderMap {
    let mut h = HeaderMap::new();
    h.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/xml; charset=utf-8"),
    );
    h
}

fn header(value: &str) -> Result<HeaderValue> {
    HeaderValue::from_str(value).map_err(|e| Error::Answer(format!("ETag {value}: {e}")))
}

fn etag(response: &Response) -> Option<String> {
    response
        .headers()
        .get(ETAG)
        .and_then(|e| e.to_str().ok())
        .map(String::from)
}

/// A collection address with its trailing slash, so entries join below it.
fn dir(url: &Url) -> Url {
    let mut url = url.clone();
    if !url.path().ends_with('/') {
        let path = format!("{}/", url.path());
        url.set_path(&path);
    }
    url
}

/// Two addresses of the same resource, with or without trailing slash.
fn same(a: &Url, b: &Url) -> bool {
    a.host_str() == b.host_str()
        && a.port_or_known_default() == b.port_or_known_default()
        && a.path().trim_end_matches('/') == b.path().trim_end_matches('/')
}

/// A name for a new collection that no other one has.
fn unique_slug() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    format!("daylet-{:x}{:x}", nanos, std::process::id())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_compare_without_trailing_slash_and_entries_join_below() {
        let c = Url::parse("https://dav.example.org/anna/daylet").unwrap();
        assert!(same(
            &c,
            &Url::parse("https://dav.example.org/anna/daylet/").unwrap()
        ));
        let client = Client::new("https://dav.example.org/", "anna", "x").unwrap();
        assert_eq!(
            client
                .entry_url(&c, "daylet-prep-ä 1.ics")
                .unwrap()
                .as_str(),
            "https://dav.example.org/anna/daylet/daylet-prep-%C3%A4%201.ics"
        );
    }

    #[test]
    fn plain_http_only_for_this_machine() {
        assert!(Client::new("http://127.0.0.1:5232/", "a", "b").is_ok());
        assert!(matches!(
            Client::new("http://dav.example.org/", "a", "b"),
            Err(Error::Address(_))
        ));
    }
}
