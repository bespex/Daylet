//! One running Daylet per data folder, reachable over its socket (`bespex-spexlet` of the kit, format
//! in its `docs/interop.md`). A second start hands its request to the first one: `daylet --toggle` shows
//! or hides the popover, plain `daylet` shows it. This is what a desktop binds to a key where programs
//! cannot hold global shortcuts (Wayland). Spex asks for the tools ([`crate::ai`]) the same way.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use bespex_spexlet::{Start, instance, place};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A request to the running instance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "cmd")]
pub enum Request {
    /// Show the popover (plain second start).
    Show,
    /// Show the popover, or hide it if it is open (`--toggle`).
    Toggle,
    /// Open the planner window (`--planner`).
    Planner,
    /// What Daylet offers its siblings.
    Tools,
    /// Call one of these tools.
    Call {
        name: String,
        #[serde(default)]
        arguments: Value,
    },
}

/// Where Daylet is reached, and where versions up to 0.9 were.
pub struct Places {
    pub socket: PathBuf,
    old: PathBuf,
}

/// Locks and socket of the running Daylet; dropping it gives them free.
pub struct Instance {
    now: instance::Instance,
    _old: Option<instance::Instance>,
}

/// Outcome of [`Places::claim`].
pub enum Claim {
    /// This is the only instance; keep the value alive as long as the app runs.
    First(Instance),
    /// Another instance runs already; the request is with it.
    HandedOver,
    /// Another instance runs already, but does not answer. Never start next to it.
    Silent(io::Error),
}

impl Places {
    /// `own`: the data folder, if it is not the usual one (tests, development).
    pub fn new(data: &Path, own: bool) -> Self {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty());
        let old = match runtime {
            Some(dir) => PathBuf::from(dir).join("daylet"),
            None => {
                let uid = std::fs::metadata("/proc/self").map_or(0, |m| m.uid());
                std::env::temp_dir().join(format!("daylet-{uid}"))
            }
        };
        let mut h = DefaultHasher::new();
        data.hash(&mut h);
        Self {
            socket: place::socket("daylet", own.then_some(data)),
            old: old.join(format!("{:016x}.sock", h.finish())),
        }
    }

    /// Be the running Daylet, or hand the request to the one that is.
    pub fn claim(&self, request: &Request) -> io::Result<Claim> {
        let Start::First(now) = instance::claim(&self.socket)? else {
            let wait = Duration::from_secs(2);
            let answer = instance::ask(&self.socket, request, wait, Duration::from_secs(5));
            return Ok(match answer {
                Ok(Ok(_)) => Claim::HandedOver,
                Ok(Err(failure)) => Claim::Silent(io::Error::other(failure.to_string())),
                Err(e) => Claim::Silent(e),
            });
        };
        // Right after an update the version from before may still run. Two on the same data would
        // overwrite each other, so that one stays until it is ended.
        let old = match instance::claim(&self.old) {
            Ok(Start::First(old)) => Some(old),
            Ok(Start::Running) => {
                return Ok(match hand_to_old(&self.old, request) {
                    Ok(()) => Claim::HandedOver,
                    Err(e) => Claim::Silent(e),
                });
            }
            Err(e) => {
                eprintln!("daylet: cannot check for an older running version: {e}");
                None
            }
        };
        Ok(Claim::First(Instance { now, _old: old }))
    }

    /// Whether a Daylet runs.
    pub fn runs(&self) -> io::Result<bool> {
        // Taken only to see that none runs; let go so that the one started can have it.
        Ok(matches!(instance::claim(&self.socket)?, Start::Running))
    }
}

/// Versions up to 0.9 read until the end of the request, and knew showing and hiding the same way.
fn hand_to_old(socket: &Path, request: &Request) -> io::Result<()> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.write_all(serde_json::to_string(request)?.as_bytes())?;
    stream.shutdown(std::net::Shutdown::Write)?;
    stream.read_to_string(&mut String::new()).map(drop)
}

impl std::ops::Deref for Instance {
    type Target = instance::Instance;
    fn deref(&self) -> &Self::Target {
        &self.now
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::os::unix::net::UnixListener;
    use std::sync::{Mutex, mpsc};

    const SOON: Duration = Duration::from_secs(3);

    fn places(dir: &Path) -> Places {
        Places {
            socket: dir.join("bespex/daylet.sock"),
            old: dir.join("daylet/0.sock"),
        }
    }

    #[test]
    fn a_second_start_hands_its_request_to_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let places = places(dir.path());
        assert!(!places.runs().unwrap());
        let Claim::First(first) = places.claim(&Request::Show).unwrap() else {
            panic!("nobody else runs");
        };
        assert!(places.runs().unwrap());
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        first
            .listen(move |r: Request, _| {
                tx.lock().unwrap().send(r).unwrap();
                Ok(Value::Null)
            })
            .unwrap();
        for request in [Request::Toggle, Request::Planner] {
            assert!(matches!(places.claim(&request).unwrap(), Claim::HandedOver));
            assert_eq!(rx.recv_timeout(SOON).unwrap(), request);
        }
        drop(first);
        assert!(matches!(
            places.claim(&Request::Show).unwrap(),
            Claim::First(_)
        ));
    }

    #[test]
    fn a_running_older_version_keeps_the_data_to_itself() {
        let dir = tempfile::tempdir().unwrap();
        let places = places(dir.path());
        let Start::First(old) = instance::claim(&places.old).unwrap() else {
            panic!("nobody else runs");
        };
        let listener = UnixListener::bind(&places.old).unwrap();
        let heard = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut text = String::new();
            stream.read_to_string(&mut text).unwrap();
            stream.write_all(br#"{"out":""}"#).unwrap();
            text
        });
        assert!(matches!(
            places.claim(&Request::Toggle).unwrap(),
            Claim::HandedOver
        ));
        assert_eq!(heard.join().unwrap(), r#"{"cmd":"toggle"}"#);
        // Without an answer nothing starts next to it either.
        assert!(matches!(
            places.claim(&Request::Show).unwrap(),
            Claim::Silent(_)
        ));
        // It has ended: the next start is the new version.
        drop(old);
        assert!(matches!(
            places.claim(&Request::Show).unwrap(),
            Claim::First(_)
        ));
    }

    #[test]
    fn requests_are_those_of_the_family() {
        use bespex_spexlet::tools::Request as Family;
        let call = Family::Call {
            name: "free_time".into(),
            arguments: json!({ "from": "2026-12-24" }),
        };
        for request in [Family::Tools, call] {
            let sent = serde_json::to_value(&request).unwrap();
            let ours: Request = serde_json::from_value(sent.clone()).unwrap();
            assert_eq!(serde_json::to_value(ours).unwrap(), sent);
        }
    }
}
