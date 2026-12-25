//! Syncing Daylet's own data with the two lists on the CalDAV server (`umsetzung.md` §3.3). What
//! counts is decided in `daylet-store`; here the server is asked and written to, without holding the
//! data meanwhile, so the app stays usable.

use std::fmt;

use bespex_dav::{
    Changes, Client, Collection, Deleted, Kind, Precondition, SyncState, Url, Written,
};
use chrono::{DateTime, NaiveDate, Utc};
use daylet_store::{Incoming, List, Outgoing, Remote};

use crate::dav::Account;
use crate::{Data, Events};

/// How often a sync starts over because someone else wrote in between.
const ROUNDS: usize = 3;

/// The two lists on the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lists {
    /// „Daylet“
    pub preparations: Url,
    /// „Daylet · Typen“
    pub types: Url,
}

/// The names Daylet gives its lists, and finds them by on another device.
pub const PREPARATIONS: &str = "Daylet";
pub const TYPES: &str = "Daylet · Typen";

/// What a sync did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Synced {
    /// Something changed here: show it.
    pub changed: bool,
    /// Entries written to or deleted from the server.
    pub sent: usize,
    /// Changes still waiting to be sent.
    pub waiting: usize,
}

#[derive(Debug)]
pub enum SyncError {
    Server(bespex_dav::Error),
    /// The server lets nobody create task lists: the user has to, named [`PREPARATIONS`] and
    /// [`TYPES`].
    NoLists,
    /// Daylet's own data could not be read or written, or there are none.
    Store(String),
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Server(e) => e.fmt(f),
            Self::NoLists => write!(f, "the server creates no task lists"),
            Self::Store(e) => f.write_str(e),
        }
    }
}

impl std::error::Error for SyncError {}

impl From<bespex_dav::Error> for SyncError {
    fn from(e: bespex_dav::Error) -> Self {
        Self::Server(e)
    }
}

impl From<daylet_store::Error> for SyncError {
    fn from(e: daylet_store::Error) -> Self {
        Self::Store(e.into())
    }
}

/// Where a list was read to, as the store keeps it.
fn write_state(state: &SyncState) -> String {
    match state {
        SyncState::Never => String::new(),
        SyncState::Token(t) => format!("token {t}"),
        SyncState::Ctag(c) => format!("ctag {c}"),
    }
}

fn read_state(state: Option<&str>) -> SyncState {
    match state.and_then(|s| s.split_once(' ')) {
        Some(("token", t)) => SyncState::Token(t.into()),
        Some(("ctag", c)) => SyncState::Ctag(c.into()),
        _ => SyncState::Never,
    }
}

fn remote(entry: bespex_dav::Entry) -> Remote {
    Remote {
        url: entry.url.into(),
        etag: entry.etag,
        ics: entry.body,
    }
}

/// The account in use with its lists: they are looked for once, and again after a failure.
pub struct Session {
    account: Account,
    client: Client,
    lists: Lists,
}

impl Data {
    /// [`Data::sync`] with an account; `session` keeps what was opened for the next time.
    pub fn sync_account(
        &self,
        account: &Account,
        session: &mut Option<Session>,
        today: NaiveDate,
        now: DateTime<Utc>,
    ) -> Result<Synced, SyncError> {
        let s = match session.take().filter(|s| &s.account == account) {
            Some(s) => s,
            None => {
                let client = Client::new(&account.address, &account.user, &account.password)?;
                let lists = self.find_lists(&client)?;
                Session {
                    account: account.clone(),
                    client,
                    lists,
                }
            }
        };
        let done = self.sync(&s.client, &s.lists, today, now)?;
        *session = Some(s);
        Ok(done)
    }

    /// Daylet's lists in the account: the ones used last, else those with its names (made by
    /// another device or by the user), else new ones.
    pub fn find_lists(&self, client: &Client) -> Result<Lists, SyncError> {
        let home = client
            .discover()?
            .calendars
            .ok_or_else(|| bespex_dav::Error::NotFound("calendars".into()))?;
        let there: Vec<Collection> = client
            .collections(&home)?
            .into_iter()
            .filter(|c| c.kind == Kind::Calendar && c.accepts("VTODO") && c.writable)
            .collect();
        let find = |key: &str, name: &str| -> Result<Url, SyncError> {
            let last = self.with_open_store(|s| Ok(s.meta(key)?))?;
            let found = there
                .iter()
                .find(|c| Some(c.url.as_str()) == last.as_deref())
                .or_else(|| there.iter().find(|c| c.name.as_deref() == Some(name)));
            let url = match found {
                Some(c) => c.url.clone(),
                None => match client.make_calendar(&home, name, &["VTODO"]) {
                    Ok(made) => made.url,
                    Err(bespex_dav::Error::Status {
                        status: 403 | 405 | 501,
                        ..
                    }) => return Err(SyncError::NoLists),
                    Err(e) => return Err(e.into()),
                },
            };
            self.with_open_store(|s| Ok(s.set_meta(key, url.as_str())?))?;
            Ok(url)
        };
        Ok(Lists {
            preparations: find("list.preparations", PREPARATIONS)?,
            types: find("list.types", TYPES)?,
        })
    }

    /// Changes not on the server yet.
    pub fn waiting(&self) -> usize {
        self.with_open_store(|s| Ok(s.pending()?.len()))
            .unwrap_or_default()
    }

    /// Brings the data here and on the server together: takes what changed there, sends what waits
    /// here. Records of days before `today` go on both sides. Only one sync runs at a time, a
    /// second one waits. An entry the server refuses does not stop the others; its error is
    /// returned in the end, and the change keeps waiting, like everything after a lost connection.
    pub fn sync(
        &self,
        client: &Client,
        lists: &Lists,
        today: NaiveDate,
        now: DateTime<Utc>,
    ) -> Result<Synced, SyncError> {
        let _one = self.syncing.lock().unwrap_or_else(|e| e.into_inner());
        self.with_open_store(|s| {
            Ok(s.use_lists(lists.preparations.as_str(), lists.types.as_str())?)
        })?;
        let both = [
            (List::Preparations, &lists.preparations),
            (List::Types, &lists.types),
        ];
        let mut done = Synced::default();
        let mut refused = None;
        // entries someone else wrote first: read again even if the list does not name them
        let mut again: Vec<(List, Url)> = Vec::new();
        for _ in 0..ROUNDS {
            for (list, url) in both {
                let own: Vec<&Url> = again
                    .iter()
                    .filter(|(l, _)| *l == list)
                    .map(|(_, u)| u)
                    .collect();
                if let Some(incoming) = self.ask(client, list, url, &own)? {
                    done.changed |= self.with_open_store(|s| Ok(s.take(list, &incoming)?))?;
                }
            }
            if done.changed {
                self.reload().map_err(SyncError::Store)?;
                self.follow_events();
            }
            done.changed |= self.tidy(today).map_err(SyncError::Store)?;
            again.clear();
            refused = None;
            for out in self.with_open_store(|s| Ok(s.outgoing(now)?))? {
                let home = match out.list {
                    List::Preparations => &lists.preparations,
                    List::Types => &lists.types,
                };
                let url = match &out.url {
                    Some(u) => {
                        Url::parse(u).map_err(|e| bespex_dav::Error::Address(e.to_string()))?
                    }
                    None => client.entry_url(home, &out.file_name())?,
                };
                match send(client, &url, &out) {
                    Ok(Some(etag)) => {
                        self.with_open_store(|s| Ok(s.delivered(&out, url.as_str(), etag)?))?;
                        done.sent += 1;
                    }
                    Ok(None) => again.push((out.list, url)),
                    Err(e @ bespex_dav::Error::Status { .. }) => refused = Some(e),
                    Err(e) => return Err(e.into()),
                }
            }
            if again.is_empty() {
                break;
            }
        }
        done.waiting = self.with_open_store(|s| Ok(s.pending()?.len()))?;
        match refused {
            Some(e) => Err(e.into()),
            None => Ok(done),
        }
    }

    /// What changed in a list, with the content of what is new here; `None`: nothing.
    fn ask(
        &self,
        client: &Client,
        list: List,
        collection: &Url,
        again: &[&Url],
    ) -> Result<Option<Incoming>, SyncError> {
        let kept = self.with_open_store(|s| Ok(s.sync_state(list)?))?;
        let mut incoming = Incoming::default();
        let refs = match client.changes(collection, &read_state(kept.as_deref()))? {
            Changes::Unchanged if again.is_empty() => return Ok(None),
            Changes::Unchanged => {
                incoming.next = kept.unwrap_or_default();
                Vec::new()
            }
            Changes::Delta {
                changed,
                removed,
                next,
            } => {
                incoming.removed = removed.into_iter().map(String::from).collect();
                incoming.next = write_state(&next);
                changed
            }
            Changes::Full { entries, next } => {
                incoming.listed = Some(entries.iter().map(|r| r.url.to_string()).collect());
                incoming.next = write_state(&next);
                entries
            }
        };
        // not what we wrote ourselves last time
        let new: Vec<Url> = self.with_open_store(|s| {
            let mut new = Vec::new();
            for r in refs {
                if !again.contains(&&r.url) && !s.has_seen(r.url.as_str(), r.etag.as_deref())? {
                    new.push(r.url);
                }
            }
            Ok(new)
        })?;
        if !new.is_empty() {
            let entries = client.get_many(collection, Kind::Calendar, &new)?;
            incoming.changed.extend(entries.into_iter().map(remote));
        }
        for url in again {
            match client.get(url)? {
                Some(entry) => incoming.changed.push(remote(entry)),
                None => incoming.removed.push(url.to_string()),
            }
        }
        Ok(Some(incoming))
    }
}

/// Writes or deletes one entry; its new ETag (if the server says one), or `None` if someone else
/// changed it since it was read.
fn send(
    client: &Client,
    url: &Url,
    out: &Outgoing,
) -> Result<Option<Option<String>>, bespex_dav::Error> {
    let Some(ics) = &out.ics else {
        let gone = client.delete(url, out.etag.as_deref())?;
        return Ok((gone != Deleted::Conflict).then_some(None));
    };
    let condition = match (&out.url, &out.etag) {
        (None, _) => Precondition::Create,
        (Some(_), Some(etag)) => Precondition::Unchanged(etag.clone()),
        // the server did not say the state after our last write: look first
        (Some(_), None) => return Ok(None),
    };
    Ok(match client.put(url, Kind::Calendar, ics, &condition)? {
        Written::Stored { etag } => Some(etag),
        Written::Conflict => None,
    })
}

impl Data {
    fn with_open_store<T>(
        &self,
        f: impl FnOnce(&daylet_store::Store) -> Result<T, SyncError>,
    ) -> Result<T, SyncError> {
        match &self.state().store {
            Some(store) => f(store),
            None => Err(SyncError::Store(
                "without stored data nothing is synced".into(),
            )),
        }
    }

    /// Takes over what the sync wrote into the store.
    fn reload(&self) -> Result<(), String> {
        let mut st = self.state();
        let Some(records) = st.store.as_ref().map(|s| s.load()).transpose()? else {
            return Ok(());
        };
        st.fill(records.records);
        if st.events == Events::Example {
            st.mark();
        } else {
            // the settings choose the calendars
            st.unfold();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_of_a_list_survives_the_store() {
        for state in [
            SyncState::Never,
            SyncState::Token("http://x/ns/sync/1 2".into()),
            SyncState::Ctag("\"a b\"".into()),
        ] {
            assert_eq!(read_state(Some(&write_state(&state))), state);
        }
        assert_eq!(read_state(None), SyncState::Never);
    }
}
