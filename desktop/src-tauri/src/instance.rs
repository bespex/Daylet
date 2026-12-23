//! One running Daylet per data folder, reachable over a Unix socket (as in Tasqlet).
//!
//! The first start takes a lock file and listens on a socket next to it, both in
//! `$XDG_RUNTIME_DIR/daylet/`, named after the data folder. A second start finds the lock taken
//! and hands its request to the first one instead: `daylet --toggle` shows or hides the popover,
//! plain `daylet` shows it. This is what a desktop binds to a key where programs cannot hold
//! global shortcuts (Wayland).

use std::fs::{self, File, OpenOptions, TryLockError};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// A request to the running instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", tag = "cmd")]
pub enum Request {
    /// Show the popover (plain second start).
    Show,
    /// Show the popover, or hide it if it is open (`--toggle`).
    Toggle,
    /// Open the planner window (`--planner`).
    Planner,
    /// A question of an AI assistant (`daylet mcp`).
    Ai { ask: daylet_view::assist::Ask },
    /// What the user has confirmed in Spex (`daylet mcp --spex`).
    Order { order: daylet_view::order::Order },
}

/// The answer on the socket.
#[derive(Debug, Serialize, Deserialize)]
struct Reply {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    out: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

/// Outcome of [`claim`].
pub enum Start {
    /// This is the only instance; keep the value alive as long as the app runs.
    First(Instance),
    /// Another instance runs already.
    Running,
}

/// The lock and socket of the running instance. Dropping it removes the socket.
pub struct Instance {
    _lock: File,
    socket: PathBuf,
}

/// Where lock and socket live: `$XDG_RUNTIME_DIR/daylet`, else a private folder in the temp dir.
pub fn runtime_dir() -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir).join("daylet"),
        _ => std::env::temp_dir().join(format!("daylet-{}", uid())),
    }
}

/// The owner of our own process folder is our user id; no libc needed for it.
fn uid() -> u32 {
    fs::metadata("/proc/self").map_or(0, |m| m.uid())
}

/// Lock and socket names for a data folder, so instances on different folders (tests,
/// development with `DAYLET_DATA_DIR`) do not get in each other's way.
pub fn key(data_dir: &Path) -> String {
    let mut h = DefaultHasher::new();
    data_dir.hash(&mut h);
    format!("{:016x}", h.finish())
}

/// The socket of the instance for `key`; it exists while that instance listens.
pub fn socket(dir: &Path, key: &str) -> PathBuf {
    dir.join(format!("{key}.sock"))
}

/// Try to become the instance for `key`.
pub fn claim(dir: &Path, key: &str) -> io::Result<Start> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(format!("{key}.lock")))?;
    match lock.try_lock() {
        Ok(()) => Ok(Start::First(Instance {
            _lock: lock,
            socket: socket(dir, key),
        })),
        Err(TryLockError::WouldBlock) => Ok(Start::Running),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

impl Instance {
    /// Answer requests from now on; `handle` runs on a background thread.
    pub fn listen(
        &self,
        handle: impl Fn(Request) -> Result<String, String> + Send + Sync + 'static,
    ) -> io::Result<()> {
        // Left over from a crash; the lock says it is ours now.
        let _ = fs::remove_file(&self.socket);
        let listener = UnixListener::bind(&self.socket)?;
        fs::set_permissions(&self.socket, fs::Permissions::from_mode(0o600))?;
        std::thread::Builder::new()
            .name("daylet-instance".into())
            .spawn(move || {
                for stream in listener.incoming().flatten() {
                    serve(stream, &handle);
                }
            })?;
        Ok(())
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.socket);
    }
}

fn serve(mut stream: UnixStream, handle: &impl Fn(Request) -> Result<String, String>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut text = String::new();
    if (&mut stream)
        .take(64 * 1024)
        .read_to_string(&mut text)
        .is_err()
    {
        return;
    }
    let reply = match serde_json::from_str::<Request>(&text) {
        Ok(request) => match handle(request) {
            Ok(out) => Reply {
                out: Some(out),
                error: None,
            },
            Err(e) => Reply {
                out: None,
                error: Some(e),
            },
        },
        Err(_) => Reply {
            out: None,
            error: Some("unknown request (is the running Daylet older?)".into()),
        },
    };
    let _ = stream.write_all(serde_json::to_string(&reply).unwrap_or_default().as_bytes());
}

/// Hand a request to the running instance and return its answer: the text to print, or what went
/// wrong (`Ok(Err(…))`). It may still be starting, so a missing socket is retried for a moment.
pub fn send(dir: &Path, key: &str, request: &Request) -> io::Result<Result<String, String>> {
    let socket = socket(dir, key);
    let mut last = None;
    for _ in 0..20 {
        match UnixStream::connect(&socket) {
            Ok(mut stream) => {
                stream.set_read_timeout(Some(Duration::from_secs(5)))?;
                stream.write_all(serde_json::to_string(request)?.as_bytes())?;
                stream.shutdown(std::net::Shutdown::Write)?;
                let mut answer = String::new();
                stream.read_to_string(&mut answer)?;
                let reply: Reply = serde_json::from_str(&answer).map_err(io::Error::other)?;
                return Ok(match reply.error {
                    Some(e) => Err(e),
                    None => Ok(reply.out.unwrap_or_default()),
                });
            }
            Err(e) => {
                last = Some(e);
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
    Err(last.unwrap_or_else(|| io::Error::other("no running instance")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn second_start_hands_its_request_to_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let key = key(Path::new("/some/data"));
        let Start::First(instance) = claim(dir.path(), &key).unwrap() else {
            panic!("first claim must succeed");
        };
        let (tx, rx) = mpsc::channel();
        let tx = std::sync::Mutex::new(tx);
        instance
            .listen(move |r| {
                tx.lock().unwrap().send(r).unwrap();
                Ok("fine".to_string())
            })
            .unwrap();

        assert!(matches!(claim(dir.path(), &key).unwrap(), Start::Running));
        assert_eq!(
            send(dir.path(), &key, &Request::Toggle).unwrap(),
            Ok("fine".into())
        );
        send(dir.path(), &key, &Request::Show).unwrap().unwrap();
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            Request::Toggle
        );
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            Request::Show
        );

        drop(instance);
        assert!(!dir.path().join(format!("{key}.sock")).exists());
        assert!(matches!(claim(dir.path(), &key).unwrap(), Start::First(_)));
    }

    #[test]
    fn different_data_folders_get_different_keys() {
        assert_ne!(key(Path::new("/a")), key(Path::new("/b")));
        assert_eq!(key(Path::new("/a")), key(Path::new("/a")));
    }

    #[test]
    fn requests_have_a_small_wire_format() {
        assert_eq!(
            serde_json::to_string(&Request::Toggle).unwrap(),
            r#"{"cmd":"toggle"}"#
        );
    }
}
