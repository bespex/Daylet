//! Events on the sheet (`benutzerfuehrung.md`): read from the calendar objects of the account and
//! written back over CalDAV, as the phone writes to its calendar. What the object becomes is
//! `daylet_view::ics`'s; here it is sent, and taken in at once so the popover shows it before the
//! account is read again. A write only goes through if the object is still as it was read (ETag);
//! otherwise the account is read again and nothing is overwritten.
//!
//! Every change can be taken back once: the object as it was is written again (a deleted one anew),
//! and the preparations move back.

use std::hash::{BuildHasher, Hasher};
use std::sync::Mutex;

use bespex_dav::{Client, Deleted, Kind, Precondition, Url, Written};
use chrono::{Local, NaiveDateTime, NaiveTime, Utc};
use daylet_view::edit::{ChangeDto, DraftDto, EventPrepDto, OfferDto, RoomDto};
use daylet_view::ics::{self, ContentDto, EventDto};
use daylet_view::server::TargetDto;
use daylet_view::source::CalendarObject;
use daylet_view::{Data, key, parse_date};
use tauri::{AppHandle, Manager};

use crate::account;

fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

fn time(start: Option<&str>) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(start?, "%H:%M").ok()
}

/// The last change, to take it back.
#[derive(Default)]
pub struct Undo(Mutex<Option<Step>>);

struct Step {
    calendar: String,
    uid: String,
    url: String,
    /// The object before; `None`: there was none (a new event).
    before: Option<String>,
    after: After,
    /// Preparations moved along: back from the second to the first.
    moved: Option<(String, String, String)>,
}

/// The object after a change.
enum After {
    Gone,
    /// There, with its ETag if the server gives one.
    At(Option<String>),
}

/// The occurrence on `date` (at `start`, `HH:MM`) of the event `uid` in `calendar`.
#[tauri::command]
pub fn event(
    app: AppHandle,
    calendar: String,
    uid: String,
    date: String,
    start: Option<String>,
) -> Result<Option<EventDto>, String> {
    let me = account::access(&app).map(|a| a.user).unwrap_or_default();
    Ok(app.state::<Data>().event(
        &calendar,
        &uid,
        parse_date(&date)?,
        time(start.as_deref()),
        &me,
    ))
}

/// The preparations of an event, open and done.
#[tauri::command]
pub fn event_preparations(
    app: AppHandle,
    uid: String,
    date: String,
) -> Result<Vec<EventPrepDto>, String> {
    Ok(app.state::<Data>().event_preparations(&key(uid, &date)?))
}

/// The time after one change; what follows from it, the core works out.
#[tauri::command]
pub fn change_draft(draft: DraftDto, change: ChangeDto) -> Result<DraftDto, String> {
    draft.change(&change)
}

/// The day an event is being placed on, without the event itself (`uid`, `date`).
#[tauri::command]
pub fn room(
    app: AppHandle,
    draft: DraftDto,
    uid: Option<String>,
    date: Option<String>,
) -> Result<RoomDto, String> {
    let itself = match (uid, date) {
        (Some(u), Some(d)) => Some(key(u, &d)?),
        _ => None,
    };
    app.state::<Data>().room(&draft, itself.as_ref(), now())
}

/// Where a new event on `date` is laid first.
#[tauri::command]
pub fn new_event(app: AppHandle, date: String) -> Result<DraftDto, String> {
    Ok(app.state::<Data>().new_event(parse_date(&date)?, now()))
}

/// The type that fits a title being typed.
#[tauri::command]
pub fn offer(app: AppHandle, title: String) -> Option<OfferDto> {
    if title.trim().is_empty() {
        return None;
    }
    app.state::<Data>().offer(&title)
}

/// The calendars a new event can go into.
#[tauri::command]
pub fn targets(app: AppHandle) -> Vec<TargetDto> {
    app.state::<Data>().targets()
}

/// Whether the whole series can take the time `new` instead of `old`.
#[tauri::command]
pub fn whole_series(old: DraftDto, new: DraftDto) -> bool {
    ics::whole_series_possible(&old, &new)
}

/// *Route* or *Öffnen*: a link in the place opens in the browser, any other place on the map.
#[tauri::command]
pub fn open_place(place: String) -> Result<(), String> {
    let target = place_target(&place).ok_or("Kein Ort.")?;
    std::process::Command::new("xdg-open")
        .arg(target.as_str())
        .spawn()
        .map(drop)
        .map_err(|e| e.to_string())
}

/// The place holds a web link (a video call): *Öffnen* instead of *Route*.
pub fn place_is_link(place: &str) -> bool {
    place.contains("https://") || place.contains("http://")
}

/// A new mail to `address` in the mail program; the user writes and sends it.
#[tauri::command]
pub fn write_mail(address: String) -> Result<(), String> {
    let target = mail_target(&address).ok_or("Keine E-Mail-Adresse.")?;
    std::process::Command::new("xdg-open")
        .arg(target.as_str())
        .spawn()
        .map(drop)
        .map_err(|e| e.to_string())
}

/// Only an address: what else a link could carry (a text, attachments) is taken as part of it.
fn mail_target(address: &str) -> Option<Url> {
    let address = address.trim();
    let (name, host) = address.rsplit_once('@')?;
    if name.is_empty() || host.is_empty() || address.contains(char::is_whitespace) {
        return None;
    }
    let mut target = String::from("mailto:");
    for b in address.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'@' | b'.' | b'_' | b'-' | b'+' => {
                target.push(b.into());
            }
            _ => target.push_str(&format!("%{b:02X}")),
        }
    }
    Url::parse(&target).ok()
}

/// The web page for a place: the link in it, else a search on OpenStreetMap.
fn place_target(place: &str) -> Option<Url> {
    let place = place.trim();
    if place.is_empty() {
        return None;
    }
    if let Some(link) = place
        .split_whitespace()
        .find(|w| w.starts_with("https://") || w.starts_with("http://"))
    {
        return Url::parse(link).ok();
    }
    Url::parse_with_params("https://www.openstreetmap.org/search", &[("query", place)]).ok()
}

fn client(app: &AppHandle) -> Result<Client, String> {
    let a = account::access(app).ok_or("Die Kalender sind noch nicht geladen.")?;
    Client::new(&a.address, &a.user, &a.password).map_err(|e| e.to_string())
}

fn url(s: &str) -> Result<Url, String> {
    Url::parse(s).map_err(|e| e.to_string())
}

const CONFLICT: &str = "Der Termin wurde inzwischen anderswo geändert. Daylet lädt ihn neu.";

/// The object at `place` as it is on the server now that `body` was written there. A server that
/// stores something else than it was sent leaves out the ETag; then it is asked for, else the next
/// change (also *Rückgängig*) would look like a conflict or go through unchecked.
fn stored(
    client: &Client,
    place: &Url,
    etag: Option<String>,
    body: String,
) -> (Option<String>, String) {
    if etag.is_some() {
        return (etag, body);
    }
    match client.get(place) {
        Ok(Some(entry)) => (entry.etag, entry.body),
        Ok(None) => (None, body),
        Err(e) => {
            eprintln!("daylet: the event was written, its ETag is unknown: {e}");
            (None, body)
        }
    }
}

fn condition(etag: &Option<String>) -> Precondition {
    Precondition::Unchanged(etag.clone().unwrap_or_else(|| "*".into()))
}

/// Writes `body` over `object`; the object as it is then.
fn put(client: &Client, object: &CalendarObject, body: String) -> Result<CalendarObject, String> {
    let place = url(&object.url)?;
    match client
        .put(&place, Kind::Calendar, &body, &condition(&object.etag))
        .map_err(|e| e.to_string())?
    {
        Written::Stored { etag } => {
            let (etag, body) = stored(client, &place, etag, body);
            Ok(CalendarObject {
                etag,
                body,
                ..object.clone()
            })
        }
        Written::Conflict => Err(CONFLICT.into()),
    }
}

/// Runs `work` off the main thread; a conflict reads the account again.
async fn writing<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&AppHandle) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let result = work(&app);
        account::wrote(&app);
        if matches!(&result, Err(e) if e == CONFLICT) {
            account::read_again(app.clone());
        }
        account::tell(&app);
        result
    })
    .await
    .map_err(|e| e.to_string())?
}

/// *Sichern*: `content` over the occurrence on `date` (at `start`), or over its `whole` series.
#[tauri::command]
pub async fn save_event(
    app: AppHandle,
    calendar: String,
    uid: String,
    date: String,
    start: Option<String>,
    content: ContentDto,
    whole: bool,
) -> Result<(), String> {
    writing(app, move |app| {
        let data = app.state::<Data>();
        let object = data
            .object(&calendar, &uid)
            .ok_or("Der Termin ist nicht mehr da.")?;
        let day = parse_date(&date)?;
        let body = ics::save(
            &object.body,
            day,
            time(start.as_deref()),
            &content,
            whole,
            Utc::now(),
        )?;
        let written = put(&client(app)?, &object, body)?;
        if !content.place.trim().is_empty() {
            crate::places::forget(app);
        }
        let after = After::At(written.etag.clone());
        data.take_object(&calendar, &uid, Some(written));
        // preparations go along with one occurrence; a series keeps its days
        let moved = (!whole && content.time.first != date)
            .then(|| (uid.clone(), date.clone(), content.time.first.clone()));
        if let Some((u, from, to)) = &moved {
            data.move_event(&key(u.clone(), from)?, &key(u.clone(), to)?)?;
        }
        *app.state::<Undo>()
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(Step {
            calendar,
            uid,
            url: object.url.clone(),
            before: Some(object.body),
            after,
            moved,
        });
        Ok(())
    })
    .await
}

/// A new event in `calendar`, repeating by `rule` (`FREQ=WEEKLY`, …); with `offer` it gets the
/// preparations of the type that fits its title. Gives its UID.
#[tauri::command]
pub async fn create_event(
    app: AppHandle,
    calendar: String,
    content: ContentDto,
    rule: Option<String>,
    offer: bool,
) -> Result<String, String> {
    writing(app, move |app| {
        let uid = new_uid();
        let body = ics::create(&uid, &content, rule.as_deref(), Utc::now());
        let client = client(app)?;
        let address = url(&calendar)?;
        let place = client
            .entry_url(&address, &format!("{uid}.ics"))
            .map_err(|e| e.to_string())?;
        let (etag, body) = match client
            .put(&place, Kind::Calendar, &body, &Precondition::Create)
            .map_err(|e| e.to_string())?
        {
            Written::Stored { etag } => stored(&client, &place, etag, body),
            Written::Conflict => return Err(CONFLICT.into()),
        };
        let data = app.state::<Data>();
        data.take_object(
            &calendar,
            &uid,
            Some(CalendarObject {
                calendar: calendar.clone(),
                url: place.to_string(),
                etag: etag.clone(),
                body,
                uid: uid.clone(),
            }),
        );
        if !content.place.trim().is_empty() {
            crate::places::forget(app);
        }
        if offer {
            let _ = data.take_offer(&key(uid.clone(), &content.time.first)?, &content.title);
        }
        *app.state::<Undo>()
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(Step {
            calendar,
            uid: uid.clone(),
            url: place.to_string(),
            before: None,
            after: After::At(etag),
            moved: None,
        });
        Ok(uid)
    })
    .await
}

/// *Termin löschen*: the occurrence on `date` (at `start`), or its `whole` series.
#[tauri::command]
pub async fn delete_event(
    app: AppHandle,
    calendar: String,
    uid: String,
    date: String,
    start: Option<String>,
    whole: bool,
) -> Result<(), String> {
    writing(app, move |app| {
        let data = app.state::<Data>();
        let object = data
            .object(&calendar, &uid)
            .ok_or("Der Termin ist nicht mehr da.")?;
        let day = parse_date(&date)?;
        let client = client(app)?;
        let after = match ics::delete(&object.body, day, time(start.as_deref()), whole, Utc::now())?
        {
            Some(body) => {
                let written = put(&client, &object, body)?;
                let after = After::At(written.etag.clone());
                data.take_object(&calendar, &uid, Some(written));
                after
            }
            None => {
                match client
                    .delete(&url(&object.url)?, object.etag.as_deref())
                    .map_err(|e| e.to_string())?
                {
                    Deleted::Done | Deleted::Gone => {}
                    Deleted::Conflict => return Err(CONFLICT.into()),
                }
                data.take_object(&calendar, &uid, None);
                After::Gone
            }
        };
        *app.state::<Undo>()
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(Step {
            calendar,
            uid,
            url: object.url.clone(),
            before: Some(object.body),
            after,
            moved: None,
        });
        Ok(())
    })
    .await
}

/// The object as it was before `step`, on the server again; `None`: there was none. A conflict if
/// someone else changed it since.
fn take_back(client: &Client, step: &Step) -> Result<Option<CalendarObject>, String> {
    let place = url(&step.url)?;
    let Some(body) = &step.before else {
        // a new one goes again
        let etag = match &step.after {
            After::Gone => return Ok(None),
            After::At(etag) => etag.as_deref(),
        };
        return match client.delete(&place, etag).map_err(|e| e.to_string())? {
            Deleted::Done | Deleted::Gone => Ok(None),
            Deleted::Conflict => Err(CONFLICT.into()),
        };
    };
    let expected = match &step.after {
        After::Gone => Precondition::Create,
        After::At(etag) => condition(etag),
    };
    match client
        .put(&place, Kind::Calendar, body, &expected)
        .map_err(|e| e.to_string())?
    {
        Written::Stored { etag } => {
            let (etag, body) = stored(client, &place, etag, body.clone());
            Ok(Some(CalendarObject {
                calendar: step.calendar.clone(),
                url: step.url.clone(),
                etag,
                body,
                uid: step.uid.clone(),
            }))
        }
        Written::Conflict => Err(CONFLICT.into()),
    }
}

/// *Rückgängig* of the last change: the object as it was.
#[tauri::command]
pub async fn undo_event(app: AppHandle) -> Result<(), String> {
    writing(app, move |app| {
        let step = app
            .state::<Undo>()
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
            .ok_or("Da ist nichts mehr rückgängig zu machen.")?;
        let client = client(app)?;
        let data = app.state::<Data>();
        let object = take_back(&client, &step)?;
        data.take_object(&step.calendar, &step.uid, object);
        if let Some((u, from, to)) = &step.moved {
            data.move_event(&key(u.clone(), to)?, &key(u.clone(), from)?)?;
        }
        Ok(())
    })
    .await
}

/// A UID no other event has: 128 random bits, like the phone's.
fn new_uid() -> String {
    let random = |salt: u64| {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(salt);
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default(),
        );
        h.finish()
    };
    let (a, b) = (random(1), random(2));
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        a >> 32,
        (a >> 16) & 0xffff,
        a & 0xfff,
        (b >> 48) & 0x3fff | 0x8000,
        b & 0xffff_ffff_ffff
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(title: &str) -> String {
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:u\r\n\
             DTSTAMP:20261201T000000Z\r\nSUMMARY:{title}\r\nDTSTART:20261218T143000\r\n\
             DTEND:20261218T153000\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
        )
    }

    /// The server did not name the ETag after a write: *Rückgängig* works all the same, and a
    /// change by someone else is still noticed.
    #[test]
    fn a_mail_goes_to_an_address_and_carries_nothing_else() {
        let to = |a: &str| mail_target(a).map(|u| u.to_string());
        assert_eq!(
            to(" lea+x@example.org ").as_deref(),
            Some("mailto:lea+x@example.org")
        );
        assert_eq!(
            to("lea@example.org?attach=/etc/passwd").as_deref(),
            Some("mailto:lea@example.org%3Fattach%3D%2Fetc%2Fpasswd")
        );
        for bad in ["", "lea", "@example.org", "lea@", "a b@example.org"] {
            assert_eq!(to(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_change_without_an_etag_can_be_taken_back() {
        use bespex_dav::testing::{PASSWORD, USER, radicale};
        let Some(server) = radicale() else { return };
        let client = Client::new(&server.url, USER, PASSWORD).unwrap();
        let home = client.discover().unwrap().calendars.unwrap();
        let calendar = client.make_calendar(&home, "Privat", &["VEVENT"]).unwrap();
        let place = client.entry_url(&calendar.url, "u.ics").unwrap();
        let put = |title: &str, on: &Precondition| {
            client
                .put(&place, Kind::Calendar, &event(title), on)
                .unwrap()
        };
        let title = || {
            client
                .get(&place)
                .unwrap()
                .map(|e| e.body)
                .unwrap_or_default()
        };
        let step = |before: Option<&str>, after| Step {
            calendar: calendar.url.to_string(),
            uid: "u".into(),
            url: place.to_string(),
            before: before.map(event),
            after,
            moved: None,
        };

        put("Alt", &Precondition::Create);
        put("Neu", &Precondition::Unchanged("*".into()));
        let (etag, body) = stored(&client, &place, None, event("Neu"));
        assert!(etag.is_some() && body.contains("SUMMARY:Neu"));
        let back = take_back(&client, &step(Some("Alt"), After::At(etag.clone())))
            .unwrap()
            .unwrap();
        assert!(title().contains("SUMMARY:Alt") && back.etag.is_some());

        // changed elsewhere since: said, nothing overwritten
        put("Fremd", &Precondition::Unchanged("*".into()));
        for before in [Some("Alt"), None] {
            let step = step(before, After::At(back.etag.clone()));
            assert_eq!(take_back(&client, &step).err().as_deref(), Some(CONFLICT));
        }
        assert!(title().contains("SUMMARY:Fremd"));

        // a deleted one comes back, a new one goes
        client.delete(&place, None).unwrap();
        let there = take_back(&client, &step(Some("Alt"), After::Gone)).unwrap();
        let etag = there.unwrap().etag;
        assert!(
            take_back(&client, &step(None, After::At(etag)))
                .unwrap()
                .is_none()
        );
        assert!(client.get(&place).unwrap().is_none());
    }

    #[test]
    fn a_place_opens_its_link_or_the_map() {
        assert_eq!(
            place_target("Call https://meet.example.org/abc")
                .unwrap()
                .as_str(),
            "https://meet.example.org/abc"
        );
        assert_eq!(
            place_target("Marktplatz 1, Bremen").unwrap().as_str(),
            "https://www.openstreetmap.org/search?query=Marktplatz+1%2C+Bremen"
        );
        assert!(place_target("  ").is_none());
    }

    #[test]
    fn new_uids_differ_and_look_like_uuids() {
        let (a, b) = (new_uid(), new_uid());
        assert_ne!(a, b);
        assert_eq!(a.len(), 36);
        assert_eq!(a.matches('-').count(), 4);
    }
}
