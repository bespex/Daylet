//! The code the desktop shows and the phone reads to use the same account. It holds the password: it
//! is made only when asked for, shown for a short while, and neither kept nor logged.

use serde::{Deserialize, Serialize};

/// What the text begins with, so another QR code is told apart.
const MARK: &str = "daylet-account:";
const VERSION: u32 = 1;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pairing {
    v: u32,
    pub address: String,
    pub user: String,
    pub password: String,
    /// The name of the provider, to show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotPaired {
    /// Not a code of Daylet's.
    Foreign,
    /// From a newer Daylet.
    Newer,
}

impl Pairing {
    pub fn new(address: &str, user: &str, password: &str, provider: Option<String>) -> Self {
        Self {
            v: VERSION,
            address: address.into(),
            user: user.into(),
            password: password.into(),
            provider,
        }
    }

    pub fn text(&self) -> Result<String, String> {
        let json = serde_json::to_string(self).map_err(|e| e.to_string())?;
        Ok(format!("{MARK}{json}"))
    }

    pub fn read(text: &str) -> Result<Self, NotPaired> {
        #[derive(Deserialize)]
        struct Version {
            v: u32,
        }
        let json = text.trim().strip_prefix(MARK).ok_or(NotPaired::Foreign)?;
        let found: Version = serde_json::from_str(json).map_err(|_| NotPaired::Foreign)?;
        if found.v > VERSION {
            return Err(NotPaired::Newer);
        }
        serde_json::from_str(json).map_err(|_| NotPaired::Foreign)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_survives_and_others_are_refused() {
        let p = Pairing::new("https://dav.example.org/", "anna", "ge\"h:eim ä", None);
        assert!(Pairing::read(&p.text().unwrap()) == Ok(p));
        let refused = |t: &str| Pairing::read(t).err();
        assert_eq!(refused("https://example.org"), Some(NotPaired::Foreign));
        assert_eq!(refused("daylet-account:{}"), Some(NotPaired::Foreign));
        assert_eq!(
            refused(r#"daylet-account:{"v":2,"key":"x"}"#),
            Some(NotPaired::Newer)
        );
    }
}
