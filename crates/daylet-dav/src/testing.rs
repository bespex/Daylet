//! A Radicale for tests (feature `testing`): started on a free port with its own storage and an
//! account `anna`/`geheim`, stopped when dropped.
//!
//! Radicale comes from `$DAYLET_RADICALE` (a command line), else `radicale` on the path, else
//! `pipx run --spec radicale radicale`. Without any of them [`radicale`] says so and gives `None`,
//! so the tests pass, unless `DAYLET_DAV_REQUIRED` is set.

use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub const USER: &str = "anna";
pub const PASSWORD: &str = "geheim";

pub struct Radicale {
    child: Child,
    /// `http://127.0.0.1:<port>/`
    pub url: String,
    _dir: tempfile::TempDir,
}

impl Drop for Radicale {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn command() -> Option<Vec<String>> {
    let works = |cmd: &[String]| {
        Command::new(&cmd[0])
            .args(&cmd[1..])
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    };
    let candidates: Vec<Vec<String>> = match std::env::var("DAYLET_RADICALE") {
        Ok(c) => vec![c.split_whitespace().map(String::from).collect()],
        Err(_) => vec![
            vec!["radicale".into()],
            ["pipx", "run", "--spec", "radicale", "radicale"]
                .map(String::from)
                .to_vec(),
        ],
    };
    candidates.into_iter().find(|c| !c.is_empty() && works(c))
}

/// A fresh Radicale, or `None` (with a note on stderr) where none can be had.
pub fn radicale() -> Option<Radicale> {
    let Some(cmd) = command() else {
        assert!(
            std::env::var_os("DAYLET_DAV_REQUIRED").is_none(),
            "Radicale not found (DAYLET_RADICALE, radicale or pipx)"
        );
        eprintln!("skipped: Radicale not found (DAYLET_RADICALE, radicale or pipx)");
        return None;
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    let users = dir.path().join("users");
    std::fs::write(&users, format!("{USER}:{PASSWORD}\n")).expect("the user file");
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .expect("a free port")
        .port();
    let child = Command::new(&cmd[0])
        .args(&cmd[1..])
        .args(["--config", ""])
        .args(["--server-hosts", &format!("127.0.0.1:{port}")])
        .arg("--storage-filesystem-folder")
        .arg(dir.path().join("collections"))
        .args([
            "--auth-type",
            "htpasswd",
            "--auth-htpasswd-encryption",
            "plain",
        ])
        .arg("--auth-htpasswd-filename")
        .arg(&users)
        .args(["--rights-type", "owner_only", "--logging-level", "warning"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start Radicale");
    let server = Radicale {
        child,
        url: format!("http://127.0.0.1:{port}/"),
        _dir: dir,
    };
    let start = Instant::now();
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "Radicale did not start"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    Some(server)
}
