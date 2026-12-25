//! Why the account or the sync did not work, for both apps; the words are the frontends'.

use bespex_dav::Error;
use serde::Serialize;

use crate::sync::SyncError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Problem {
    /// The address cannot be used (or is not https).
    Address,
    Network,
    Unauthorized,
    /// No calendars at this address.
    NotFound,
    /// The server answered something unexpected.
    Server {
        detail: String,
    },
    /// The server lets Daylet make no task lists (only for the sync).
    NoLists,
    /// The keyring (on the phone the Keystore) does not give or take the password.
    Keyring,
    /// Daylet's own files.
    Storage {
        detail: String,
    },
}

impl From<Error> for Problem {
    fn from(e: Error) -> Self {
        match e {
            Error::Address(_) => Self::Address,
            Error::Network(_) => Self::Network,
            Error::Unauthorized => Self::Unauthorized,
            Error::NotFound(_) => Self::NotFound,
            e @ (Error::Status { .. } | Error::Answer(_)) => Self::Server {
                detail: e.to_string(),
            },
        }
    }
}

impl From<SyncError> for Problem {
    fn from(e: SyncError) -> Self {
        match e {
            SyncError::Server(e) => e.into(),
            SyncError::NoLists => Self::NoLists,
            SyncError::Store(detail) => Self::Storage { detail },
        }
    }
}
