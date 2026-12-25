//! Two devices that sync Daylet's own data over a real server (a Radicale).

use bespex_dav::testing::{PASSWORD, Radicale, USER, radicale};
use bespex_dav::{Client, Kind, Precondition};
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use daylet_core::OccurrenceKey;
use daylet_store::Store;
use daylet_view::sync::{Lists, SyncError, Synced};
use daylet_view::{Absence, Data, Events};
use serde_json::Value;

fn d(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
}

fn noon(day: u32) -> NaiveDateTime {
    d(day).and_hms_opt(12, 0, 0).unwrap()
}

fn utc(day: u32) -> DateTime<Utc> {
    noon(day).and_utc()
}

const PHONE: &str = r#"{"from": "2026-12-01", "to": "2027-01-31",
    "calendars": [{"address": "p", "name": "Privat"}, {"address": "b", "name": "Büro"}],
    "events": [
      {"uid": "trip/1#ä", "calendar": "p", "title": "Ausflug", "date": "2026-12-19",
       "start": "09:00", "end": "10:00"},
      {"uid": "tirol", "calendar": "p", "title": "Urlaub Tirol", "date": "2026-12-21",
       "allDay": true, "endDate": "2026-12-29"}]}"#;

fn trip() -> OccurrenceKey {
    OccurrenceKey::new("trip/1#ä", d(19))
}

fn tirol() -> OccurrenceKey {
    OccurrenceKey::new("tirol", d(21))
}

/// A device with the events above and its own account connection.
struct Device {
    data: Data,
    client: Client,
    lists: Lists,
}

impl Device {
    fn new(client: Client, lists: &Lists) -> Self {
        let data = Data::with_store(Store::in_memory().unwrap(), d(16), Events::Phone).unwrap();
        data.set_phone(PHONE).unwrap();
        Self {
            data,
            client,
            lists: lists.clone(),
        }
    }

    fn try_sync(&self, day: u32) -> Result<Synced, SyncError> {
        self.data.sync(&self.client, &self.lists, d(day), utc(day))
    }

    fn sync(&self) -> Synced {
        self.try_sync(16).unwrap()
    }

    fn day(&self, day: u32) -> Value {
        serde_json::to_value(self.data.day(d(day), noon(16))).unwrap()
    }

    /// The preparations of the trip: id, title, done.
    fn preps(&self) -> Vec<(String, String, bool)> {
        self.day(19)["due"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                let text = |k: &str| p[k].as_str().unwrap().to_string();
                (text("id"), text("title"), p["done"].as_bool().unwrap())
            })
            .collect()
    }

    fn types(&self) -> Vec<String> {
        let all = serde_json::to_value(self.data.types()).unwrap();
        let mut names: Vec<String> = all["own"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect();
        names.sort();
        names
    }
}

fn client(server: &Radicale) -> Client {
    Client::new(&server.url, USER, PASSWORD).unwrap()
}

/// Two devices on two fresh lists.
fn two(server: &Radicale) -> (Device, Device) {
    let device = || {
        let data = Data::with_store(Store::in_memory().unwrap(), d(16), Events::Phone).unwrap();
        data.set_phone(PHONE).unwrap();
        let client = client(server);
        // the first one makes the lists, the second one finds them
        let lists = data.find_lists(&client).unwrap();
        Device {
            data,
            client,
            lists,
        }
    };
    (device(), device())
}

fn quiet() -> Synced {
    Synced::default()
}

#[test]
fn everything_reaches_the_other_device_and_then_it_is_quiet() {
    let Some(server) = radicale() else { return };
    let (desk, phone) = two(&server);
    desk.sync();
    phone.sync();
    // the types both had from the start are not doubled
    assert_eq!(desk.types(), phone.types());
    let before = desk.types().len();

    desk.data
        .add_preparation(&trip(), "Koffer / Süßes")
        .unwrap();
    let away = Absence {
        free: true,
        away: true,
    };
    desk.data.answer(&tirol(), Some(away), None).unwrap();
    desk.data.pause_calendar("b", true).unwrap();
    desk.data.choose_birthdays(false).unwrap();
    // both learn a type while apart
    desk.data.learn_type(&trip()).unwrap();
    phone.data.learn_type(&tirol()).unwrap();

    desk.sync();
    assert!(phone.sync().changed);
    assert!(desk.sync().changed);

    assert_eq!(phone.preps()[0].1, "Koffer / Süßes");
    assert_eq!(phone.day(22)["agenda"][0]["chip"]["span"]["away"], true);
    assert_eq!(phone.day(22)["week"][1]["free"], true);
    let calendars = serde_json::to_value(phone.data.calendars()).unwrap();
    assert_eq!(calendars["calendars"][1]["paused"], true);
    assert_eq!(calendars["showBirthdays"], false);
    assert_eq!(phone.types().len(), before + 2);
    assert_eq!(desk.types(), phone.types());

    // nobody has anything left to say
    for device in [&desk, &phone, &desk] {
        assert_eq!(device.sync(), quiet());
    }

    // taken back on the one, gone on the other
    phone.data.answer(&tirol(), None, None).unwrap();
    phone.sync();
    desk.sync();
    assert_eq!(desk.day(22)["agenda"][0]["chip"]["span"]["answered"], false);
}

#[test]
fn the_lists_are_made_once_and_found_again() {
    let Some(server) = radicale() else { return };
    let (desk, phone) = two(&server);
    assert_eq!(desk.lists, phone.lists);
    let home = desk.client.discover().unwrap().calendars.unwrap();
    let count = || desk.client.collections(&home).unwrap().len();
    assert_eq!(count(), 2);
    assert_eq!(desk.data.find_lists(&desk.client).unwrap(), desk.lists);
    assert_eq!(count(), 2);
    // a list deleted on the server is made anew and filled from here
    desk.data.add_preparation(&trip(), "Koffer").unwrap();
    desk.sync();
    desk.client.delete(&desk.lists.preparations, None).unwrap();
    assert!(desk.try_sync(16).is_err());
    let lists = desk.data.find_lists(&desk.client).unwrap();
    assert_ne!(lists, desk.lists);
    let desk = Device { lists, ..desk };
    assert_eq!(desk.sync().waiting, 0);
    assert_eq!(desk.preps().len(), 1);
    assert_eq!(desk.client.list(&desk.lists.preparations).unwrap().len(), 1);
}

#[test]
fn a_change_is_told_so_it_can_be_sent_soon() {
    let (tell, told) = std::sync::mpsc::channel();
    let data = Data::with_store(Store::in_memory().unwrap(), d(16), Events::Phone).unwrap();
    data.set_phone(PHONE).unwrap();
    data.when_changed(move || tell.send(()).unwrap());
    data.day(d(16), noon(16));
    assert!(told.try_recv().is_err());
    data.add_preparation(&trip(), "Koffer").unwrap();
    assert!(told.try_recv().is_ok());
    assert_eq!(data.waiting(), 1);
}

#[test]
fn changes_made_apart_come_together() {
    let Some(server) = radicale() else { return };
    let (desk, phone) = two(&server);
    desk.data.add_preparation(&trip(), "Koffer").unwrap();
    desk.sync();
    phone.sync();
    let id = desk.preps()[0].0.clone();

    // ticked on one, resolved for a day on the other, and both add the same thing
    phone.data.preparation(&id, |p| p.done = true).unwrap();
    desk.data
        .preparation(&id, |p| p.intended = Some(d(19)))
        .unwrap();
    phone.data.add_preparation(&trip(), "Karte").unwrap();
    desk.data.add_preparation(&trip(), "Karte").unwrap();
    phone.sync();
    desk.sync();
    phone.sync();
    assert_eq!(desk.preps(), phone.preps());
    assert_eq!(desk.preps().len(), 2);
    assert!(desk.preps().iter().any(|p| p.0 == id && p.2));
    assert_eq!(phone.day(19)["due"][0]["intended"], true);
    assert_eq!(desk.sync(), quiet());
}

#[test]
fn another_app_ticks_and_deletes() {
    let Some(server) = radicale() else { return };
    let (desk, _) = two(&server);
    desk.data.add_preparation(&trip(), "Koffer").unwrap();
    desk.sync();
    let c = &desk.client;
    let entry = &c.list(&desk.lists.preparations).unwrap()[0];
    let body = c.get(&entry.url).unwrap().unwrap().body;
    assert!(body.contains("SUMMARY:Koffer"));
    let ticked = body.replace("STATUS:NEEDS-ACTION", "STATUS:COMPLETED\r\nPRIORITY:3");
    let etag = entry.etag.clone().unwrap();
    c.put(
        &entry.url,
        Kind::Calendar,
        &ticked,
        &Precondition::Unchanged(etag),
    )
    .unwrap();
    // an entry of someone else in the list is none of ours
    let other = c.entry_url(&desk.lists.preparations, "x.ics").unwrap();
    let foreign = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VTODO\r\nUID:x\r\n\
        DTSTAMP:20261201T000000Z\r\nSUMMARY:Einkaufen\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    c.put(&other, Kind::Calendar, foreign, &Precondition::Create)
        .unwrap();
    desk.sync();
    assert_eq!(desk.preps().len(), 1);
    let (id, _, done) = desk.preps().remove(0);
    assert!(done);
    // what the other app wrote there stays when we write again
    desk.data.preparation(&id, |p| p.done = false).unwrap();
    desk.sync();
    let body = c.get(&entry.url).unwrap().unwrap().body;
    assert!(body.contains("PRIORITY:3") && body.contains("NEEDS-ACTION"));

    c.delete(&entry.url, None).unwrap();
    desk.sync();
    assert!(desk.preps().is_empty());
    assert_eq!(c.list(&desk.lists.preparations).unwrap().len(), 1);
}

#[test]
fn what_is_past_goes_everywhere_the_day_after() {
    let Some(server) = radicale() else { return };
    let (desk, phone) = two(&server);
    desk.data.add_preparation(&trip(), "Koffer").unwrap();
    desk.sync();
    phone.sync();
    desk.try_sync(20).unwrap();
    assert!(
        desk.client
            .list(&desk.lists.preparations)
            .unwrap()
            .is_empty()
    );
    phone.try_sync(20).unwrap();
    assert!(phone.preps().is_empty());
}

#[test]
fn offline_the_changes_wait() {
    let Some(server) = radicale() else { return };
    let (desk, phone) = two(&server);
    desk.sync();
    phone.sync();
    let offline = Device {
        client: Client::new("http://127.0.0.1:9/", USER, PASSWORD).unwrap(),
        lists: Lists {
            preparations: "http://127.0.0.1:9/a/".parse().unwrap(),
            types: "http://127.0.0.1:9/b/".parse().unwrap(),
        },
        ..Device::new(client(&server), &desk.lists)
    };
    offline.data.add_preparation(&trip(), "Koffer").unwrap();
    assert!(matches!(
        offline.try_sync(16),
        Err(SyncError::Server(bespex_dav::Error::Network(_)))
    ));
    assert_eq!(offline.preps().len(), 1);
    // back online
    let online = Device {
        client: client(&server),
        lists: desk.lists.clone(),
        data: offline.data,
    };
    assert_eq!(online.sync().waiting, 0);
    phone.sync();
    assert_eq!(phone.preps().len(), 1);
}

/// Both write at the same moment, so the server refuses the later one (412), which then reads again.
#[test]
fn writing_at_the_same_moment_loses_nothing() {
    let Some(server) = radicale() else { return };
    let (desk, phone) = two(&server);
    desk.sync();
    phone.sync();
    for i in 0..12 {
        let title = format!("Nr {i}");
        desk.data.add_preparation(&trip(), &title).unwrap();
        phone.data.add_preparation(&trip(), &title).unwrap();
        // each ticks every second one of them
        let mine = if i % 2 == 0 { &desk } else { &phone };
        let id = mine
            .preps()
            .iter()
            .find(|p| p.1 == title)
            .unwrap()
            .0
            .clone();
        mine.data.preparation(&id, |p| p.done = true).unwrap();
    }
    std::thread::scope(|s| {
        s.spawn(|| desk.sync());
        s.spawn(|| phone.sync());
    });
    desk.sync();
    phone.sync();
    desk.sync();
    let sorted = |device: &Device| {
        let mut all = device.preps();
        all.sort();
        all
    };
    assert_eq!(sorted(&desk), sorted(&phone));
    assert_eq!(desk.preps().len(), 12);
    assert!(desk.preps().iter().all(|p| p.2), "{:?}", desk.preps());
    assert_eq!((desk.sync(), phone.sync()), (quiet(), quiet()));
}

/// The trip on another day, as a device's calendar shows it once it knows of the move.
fn moved_to(day: u32) -> String {
    PHONE.replace(
        r#""title": "Ausflug", "date": "2026-12-19""#,
        &format!(r#""title": "Ausflug", "date": "2026-12-{day}""#),
    )
}

/// The sync is quicker than the calendar app: the other device still has the event on its old day.
/// It must not pull the preparations back, or the two would do so for ever.
#[test]
fn a_moved_event_does_not_send_preparations_in_circles() {
    let Some(server) = radicale() else { return };
    let (one, other) = two(&server);
    one.data.add_preparation(&trip(), "Brote").unwrap();
    one.sync();
    other.sync();
    let there = |device: &Device, day: u32| {
        device
            .data
            .event_preparations(&OccurrenceKey::new("trip/1#ä", d(day)))
            .len()
    };
    assert_eq!(there(&other, 19), 1);

    one.data.set_phone(&moved_to(22)).unwrap();
    assert_eq!(there(&one, 22), 1);
    assert!(one.sync().sent > 0);
    for _ in 0..3 {
        other.sync();
        // read again, still the old state
        other.data.set_phone(PHONE).unwrap();
        assert_eq!(other.sync(), quiet());
        assert_eq!(one.sync(), quiet());
    }
    assert!(other.day(16)["lost"].is_null());
    assert_eq!((there(&one, 22), there(&other, 22)), (1, 1));

    // back again: the device that had moved it already is not fooled by its own calendar
    other.data.set_phone(&moved_to(22)).unwrap();
    assert_eq!(other.sync(), quiet());
    one.data.set_phone(PHONE).unwrap();
    assert!(one.sync().sent > 0);
    other.sync();
    other.data.set_phone(&moved_to(22)).unwrap();
    assert_eq!(other.sync(), quiet());
    other.data.set_phone(PHONE).unwrap();
    assert_eq!((there(&one, 19), there(&other, 19)), (1, 1));
}
