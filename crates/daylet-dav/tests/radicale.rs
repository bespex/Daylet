//! The client against a real server: a Radicale started for each test on a free port, with its own
//! storage and an account `anna`/`geheim` (decided 2026-12-18; mailbox.org is checked by hand).
//!
//! Radicale comes from `$DAYLET_RADICALE` (a command line), else `radicale` on the path, else
//! `pipx run --spec radicale radicale`. Without any of them the tests say so and pass, unless
//! `DAYLET_DAV_REQUIRED` is set.

use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use daylet_dav::{Changes, Client, Deleted, Error, Kind, Precondition, SyncState, Written};

struct Radicale {
    child: Child,
    url: String,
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
            vec![
                "pipx".into(),
                "run".into(),
                "--spec".into(),
                "radicale".into(),
                "radicale".into(),
            ],
        ],
    };
    candidates.into_iter().find(|c| !c.is_empty() && works(c))
}

fn radicale() -> Option<Radicale> {
    let Some(cmd) = command() else {
        assert!(
            std::env::var_os("DAYLET_DAV_REQUIRED").is_none(),
            "Radicale not found (DAYLET_RADICALE, radicale or pipx)"
        );
        eprintln!("skipped: Radicale not found (DAYLET_RADICALE, radicale or pipx)");
        return None;
    };
    let dir = tempfile::tempdir().unwrap();
    let users = dir.path().join("users");
    std::fs::write(&users, "anna:geheim\n").unwrap();
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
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

fn todo(uid: &str, summary: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//EN\r\nBEGIN:VTODO\r\nUID:{uid}\r\n\
         DTSTAMP:20261218T120000Z\r\nSUMMARY:{summary}\r\nEND:VTODO\r\nEND:VCALENDAR\r\n"
    )
}

/// Discovery from the bare address, a new task list, and the list found again.
#[test]
fn finds_the_account_and_makes_a_task_list() {
    let Some(server) = radicale() else { return };
    let client = Client::new(&server.url, "anna", "geheim").unwrap();
    let homes = client.discover().unwrap();
    let home = homes.calendars.expect("a calendar home");
    assert!(home.path().contains("anna"), "{home}");

    let list = client.make_calendar(&home, "Daylet", &["VTODO"]).unwrap();
    assert_eq!(list.name.as_deref(), Some("Daylet"));
    assert_eq!(list.kind, Kind::Calendar);
    assert!(list.accepts("VTODO"));
    assert!(!list.accepts("VEVENT"));
    client
        .make_calendar(&home, "Daylet · Typen", &["VTODO"])
        .unwrap();

    let all = client.collections(&home).unwrap();
    let mut names: Vec<_> = all.iter().filter_map(|c| c.name.clone()).collect();
    names.sort();
    assert_eq!(names, ["Daylet", "Daylet · Typen"]);
}

#[test]
fn a_wrong_password_is_named_as_such() {
    let Some(server) = radicale() else { return };
    let client = Client::new(&server.url, "anna", "falsch").unwrap();
    assert!(matches!(client.discover(), Err(Error::Unauthorized)));
}

/// Writes only under their condition: create once, replace only the state read, delete likewise.
#[test]
fn writes_and_deletes_keep_to_their_etags() {
    let Some(server) = radicale() else { return };
    let client = Client::new(&server.url, "anna", "geheim").unwrap();
    let home = client.discover().unwrap().calendars.unwrap();
    let list = client.make_calendar(&home, "Daylet", &["VTODO"]).unwrap();
    let url = client.entry_url(&list.url, "daylet-prep-1.ics").unwrap();

    let Written::Stored { etag: Some(first) } = client
        .put(
            &url,
            Kind::Calendar,
            &todo("daylet-prep-1", "Koffer packen"),
            &Precondition::Create,
        )
        .unwrap()
    else {
        panic!("stored with an ETag")
    };
    // someone else created it meanwhile
    assert_eq!(
        client
            .put(
                &url,
                Kind::Calendar,
                &todo("daylet-prep-1", "x"),
                &Precondition::Create
            )
            .unwrap(),
        Written::Conflict
    );
    // another app renames it; our ETag is stale now
    let Written::Stored { etag: Some(second) } = client
        .put(
            &url,
            Kind::Calendar,
            &todo("daylet-prep-1", "Koffer packen (umbenannt)"),
            &Precondition::Unchanged(first.clone()),
        )
        .unwrap()
    else {
        panic!("stored")
    };
    assert_eq!(
        client
            .put(
                &url,
                Kind::Calendar,
                &todo("daylet-prep-1", "alt"),
                &Precondition::Unchanged(first.clone())
            )
            .unwrap(),
        Written::Conflict
    );
    let read = client.get(&url).unwrap().unwrap();
    assert!(read.body.contains("Koffer packen (umbenannt)"));
    assert_eq!(read.etag.as_deref(), Some(second.as_str()));

    assert_eq!(
        client.delete(&url, Some(&first)).unwrap(),
        Deleted::Conflict
    );
    assert_eq!(client.delete(&url, Some(&second)).unwrap(), Deleted::Done);
    assert_eq!(client.delete(&url, None).unwrap(), Deleted::Gone);
    assert_eq!(client.get(&url).unwrap(), None);
}

/// `sync-collection` reports new, changed and removed entries; the ctag path lists them all.
#[test]
fn reports_what_changed() {
    let Some(server) = radicale() else { return };
    let client = Client::new(&server.url, "anna", "geheim").unwrap();
    let home = client.discover().unwrap().calendars.unwrap();
    let list = client.make_calendar(&home, "Daylet", &["VTODO"]).unwrap();

    let Changes::Delta {
        changed,
        removed,
        next,
    } = client.changes(&list.url, &SyncState::Never).unwrap()
    else {
        panic!("Radicale offers sync-collection")
    };
    assert!(changed.is_empty() && removed.is_empty());

    let a = client.entry_url(&list.url, "a.ics").unwrap();
    let b = client.entry_url(&list.url, "b.ics").unwrap();
    for (url, uid) in [(&a, "a"), (&b, "b")] {
        client
            .put(url, Kind::Calendar, &todo(uid, uid), &Precondition::Create)
            .unwrap();
    }
    let Changes::Delta {
        changed,
        removed,
        next,
    } = client.changes(&list.url, &next).unwrap()
    else {
        panic!("delta")
    };
    let mut urls: Vec<_> = changed.iter().map(|r| r.url.clone()).collect();
    urls.sort();
    assert_eq!(urls, [a.clone(), b.clone()]);
    assert!(removed.is_empty());
    assert!(changed.iter().all(|r| r.etag.is_some()));

    let entries = client.get_many(&list.url, Kind::Calendar, &urls).unwrap();
    assert_eq!(entries.len(), 2);
    assert!(
        entries
            .iter()
            .any(|e| e.url == a && e.body.contains("SUMMARY:a"))
    );

    client.delete(&a, None).unwrap();
    let etag_b = changed
        .iter()
        .find(|r| r.url == b)
        .unwrap()
        .etag
        .clone()
        .unwrap();
    client
        .put(
            &b,
            Kind::Calendar,
            &todo("b", "b2"),
            &Precondition::Unchanged(etag_b),
        )
        .unwrap();
    let Changes::Delta {
        changed, removed, ..
    } = client.changes(&list.url, &next).unwrap()
    else {
        panic!("delta")
    };
    assert_eq!(changed.iter().map(|r| &r.url).collect::<Vec<_>>(), [&b]);
    assert_eq!(removed, std::slice::from_ref(&a));

    // a server without sync-collection: by the ctag
    let Changes::Full { entries, next } = client
        .changes(&list.url, &SyncState::Ctag("old".into()))
        .unwrap()
    else {
        panic!("full listing")
    };
    assert_eq!(entries.iter().map(|r| &r.url).collect::<Vec<_>>(), [&b]);
    assert!(matches!(next, SyncState::Ctag(_)));
    assert_eq!(
        client.changes(&list.url, &next).unwrap(),
        Changes::Unchanged
    );
    // an unknown token: a full listing and a fresh start
    let changes = client.changes(
        &list.url,
        &SyncState::Token("http://radicale.org/ns/sync/bogus".into()),
    );
    assert!(matches!(changes, Ok(Changes::Full { .. })), "{changes:?}");
}
