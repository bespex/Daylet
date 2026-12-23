//! The desktop's source against a real server: a Radicale with a calendar, a task list and an
//! address book; what `dav::read` makes of them.

use chrono::NaiveDate;
use daylet_dav::testing::{PASSWORD, USER, radicale};
use daylet_dav::{Client, Error, Kind, Precondition, Url};
use daylet_view::dav::{
    Account, Cards, Events, check, find, read, read_cards, read_events, read_places,
};

fn put(client: &Client, collection: &Url, name: &str, kind: Kind, body: &str) {
    let url = client.entry_url(collection, name).unwrap();
    client.put(&url, kind, body, &Precondition::Create).unwrap();
}

#[test]
fn reads_events_of_calendars_and_birthdays_of_contacts() {
    let Some(server) = radicale() else { return };
    let client = Client::new(&server.url, USER, PASSWORD).unwrap();
    let homes = client.discover().unwrap();
    let home = homes.calendars.clone().unwrap();
    let privat = client.make_calendar(&home, "Privat", &["VEVENT"]).unwrap();
    let tasks = client.make_calendar(&home, "Daylet", &["VTODO"]).unwrap();
    let book = client
        .make_address_book(homes.address_books.as_ref().unwrap_or(&home), "Kontakte")
        .unwrap();

    put(
        &client,
        &privat.url,
        "zahnarzt.ics",
        Kind::Calendar,
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:zahn-1\r\n\
         DTSTAMP:20261201T000000Z\r\nSUMMARY:Zahnarzt\r\nDTSTART:20261218T143000\r\n\
         DTEND:20261218T153000\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
    );
    put(
        &client,
        &privat.url,
        "frueher.ics",
        Kind::Calendar,
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:alt\r\n\
         DTSTAMP:20261201T000000Z\r\nSUMMARY:Längst vorbei\r\nDTSTART:20250101T100000\r\n\
         DTEND:20250101T110000\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
    );
    put(
        &client,
        &tasks.url,
        "t.ics",
        Kind::Calendar,
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VTODO\r\nUID:t\r\n\
         DTSTAMP:20261201T000000Z\r\nSUMMARY:Aufgabe\r\nEND:VTODO\r\nEND:VCALENDAR\r\n",
    );
    put(
        &client,
        &book.url,
        "lea.vcf",
        Kind::AddressBook,
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:lea\r\nFN:Lea Meier\r\nN:Meier;Lea;;;\r\n\
         BDAY:1990-12-20\r\nEND:VCARD\r\n",
    );

    let account = Account {
        address: server.url.clone(),
        contacts: None,
        user: USER.into(),
        password: PASSWORD.into(),
    };
    let from = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let to = NaiveDate::from_ymd_opt(2027, 1, 31).unwrap();
    let data = read(&account, from, to).unwrap();

    // the task list is no calendar here
    assert_eq!(data.calendars.len(), 1);
    assert_eq!(data.calendars[0].name, "Privat");
    assert_eq!(data.calendars[0].address, privat.url.to_string());
    let titles: Vec<_> = data.events.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(titles, ["Zahnarzt"]);
    assert_eq!(data.birthdays.len(), 1);
    assert_eq!(data.birthdays[0].name, "Lea Meier");

    // address books on a server of their own, as some providers have them
    let apart = Account {
        contacts: Some(format!("{}{USER}/", server.url)),
        ..account.clone()
    };
    assert_eq!(read(&apart, from, to).unwrap().birthdays.len(), 1);
    let gone = Account {
        contacts: Some("http://127.0.0.1:1/".into()),
        ..account.clone()
    };
    assert!(matches!(read(&gone, from, to), Err(Error::Network(_))));

    // through the same path as the phone's: the dentist on Friday, Lea's birthday on Sunday
    let sunday = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
    let seen: Vec<_> = data
        .occurrences(&[], false)
        .iter()
        .filter(|o| o.key.day <= sunday)
        .map(|o| format!("{} {}", o.key.day, o.title))
        .collect();
    assert_eq!(
        seen,
        ["2026-12-18 Zahnarzt", "2026-12-20 Lea Meier hat Geburtstag"]
    );
}

#[test]
fn an_account_is_found_and_a_wrong_password_said() {
    let Some(server) = radicale() else { return };
    let client = Client::new(&server.url, USER, PASSWORD).unwrap();
    let home = client.discover().unwrap().calendars.unwrap();
    client.make_calendar(&home, "Privat", &["VEVENT"]).unwrap();
    let day = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();

    let (account, data) = find(&server.url, None, USER, PASSWORD, day, day).unwrap();
    assert_eq!(account.address, server.url);
    assert_eq!(data.calendars.len(), 1);
    assert!(!format!("{account:?}").contains(PASSWORD));

    // the quick sign-in of the setup: the calendars, no events yet
    let (checked, listed) = check(&server.url, None, USER, PASSWORD).unwrap();
    assert_eq!(checked.address, server.url);
    assert_eq!(listed.calendars.len(), 1);
    assert!(listed.events.is_empty());
    assert!(matches!(
        check(&server.url, None, USER, "falsch"),
        Err(Error::Unauthorized)
    ));

    let wrong = find(&server.url, None, USER, "falsch", day, day).unwrap_err();
    assert!(matches!(wrong, Error::Unauthorized), "{wrong}");
    let nobody = find("http://127.0.0.1:1/", None, USER, PASSWORD, day, day).unwrap_err();
    assert!(matches!(nobody, Error::Network(_)), "{nobody}");
    let plain = find("http://example.org/", None, USER, PASSWORD, day, day).unwrap_err();
    assert!(matches!(plain, Error::Address(_)), "{plain}");
}

/// What the desktop does on the sheet, over the wire: a new series, one of its days moved, one left
/// out, a stale write refused, and the series deleted.
#[test]
fn events_are_created_changed_and_deleted_on_the_server() {
    use chrono::{TimeZone, Utc};
    use daylet_dav::{Deleted, Written};
    use daylet_view::edit::{ChangeDto, DraftDto};
    use daylet_view::ics::{self, ContentDto};

    let Some(server) = radicale() else { return };
    let client = Client::new(&server.url, USER, PASSWORD).unwrap();
    let home = client.discover().unwrap().calendars.unwrap();
    let privat = client.make_calendar(&home, "Privat", &["VEVENT"]).unwrap();
    let account = Account {
        address: server.url.clone(),
        contacts: None,
        user: USER.into(),
        password: PASSWORD.into(),
    };
    let d = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
    let now = Utc.with_ymd_and_hms(2026, 12, 19, 10, 0, 0).unwrap();

    // a new weekly event
    let content = ContentDto {
        title: "Chor".into(),
        time: DraftDto {
            first: "2026-12-01".into(),
            last: "2026-12-01".into(),
            from: "19:00".into(),
            until: "20:30".into(),
            all_day: false,
            minutes: 90,
        },
        place: String::new(),
        notes: String::new(),
        reminders: vec![30],
    };
    let url = client.entry_url(&privat.url, "chor.ics").unwrap();
    let body = ics::create("chor-1", &content, Some("FREQ=WEEKLY"), now);
    assert!(matches!(
        client
            .put(&url, Kind::Calendar, &body, &Precondition::Create)
            .unwrap(),
        Written::Stored { .. }
    ));

    let data = read(&account, d(1), d(31)).unwrap();
    assert!(data.read_only.is_empty());
    let object = data
        .objects
        .iter()
        .find(|o| o.uid == "chor-1")
        .unwrap()
        .clone();
    assert_eq!(data.events.iter().filter(|e| e.uid == "chor-1").count(), 5);

    // the 15th an hour later
    let mut later = ics::event(&object.body, d(15), None, USER).unwrap().content;
    later.time = later
        .time
        .change(&ChangeDto::From {
            time: "20:00".into(),
        })
        .unwrap();
    let saved = ics::save(&object.body, d(15), None, &later, false, now).unwrap();
    let tag = object.etag.clone().unwrap();
    let Written::Stored { etag } = client
        .put(
            &url,
            Kind::Calendar,
            &saved,
            &Precondition::Unchanged(tag.clone()),
        )
        .unwrap()
    else {
        panic!("not stored")
    };
    // the old state cannot be written over the new one
    assert_eq!(
        client
            .put(
                &url,
                Kind::Calendar,
                &object.body,
                &Precondition::Unchanged(tag)
            )
            .unwrap(),
        Written::Conflict
    );

    // the 22nd left out
    let data = read(&account, d(1), d(31)).unwrap();
    let object = data
        .objects
        .iter()
        .find(|o| o.uid == "chor-1")
        .unwrap()
        .clone();
    let starts: Vec<_> = data
        .events
        .iter()
        .filter(|e| e.uid == "chor-1")
        .map(|e| format!("{} {}", e.date, e.start.as_deref().unwrap_or("")))
        .collect();
    assert!(
        starts.contains(&"2026-12-15 20:00".to_string()),
        "{starts:?}"
    );
    assert_eq!(starts.len(), 5);
    let without = ics::delete(&object.body, d(22), None, false, now)
        .unwrap()
        .unwrap();
    let current = etag.or(object.etag.clone()).unwrap();
    assert!(matches!(
        client
            .put(
                &url,
                Kind::Calendar,
                &without,
                &Precondition::Unchanged(current)
            )
            .unwrap(),
        Written::Stored { .. }
    ));
    let data = read(&account, d(1), d(31)).unwrap();
    assert_eq!(data.events.iter().filter(|e| e.uid == "chor-1").count(), 4);
    assert!(
        !data
            .events
            .iter()
            .any(|e| e.uid == "chor-1" && e.date == d(22))
    );

    // the whole series
    let object = data.objects.iter().find(|o| o.uid == "chor-1").unwrap();
    assert_eq!(
        ics::delete(&object.body, d(8), None, true, now).unwrap(),
        None
    );
    assert_eq!(
        client.delete(&url, object.etag.as_deref()).unwrap(),
        Deleted::Done
    );
    assert!(read(&account, d(1), d(31)).unwrap().events.is_empty());
}

#[test]
fn places_come_from_earlier_events_and_the_addresses_of_contacts() {
    let Some(server) = radicale() else { return };
    let client = Client::new(&server.url, USER, PASSWORD).unwrap();
    let homes = client.discover().unwrap();
    let home = homes.calendars.clone().unwrap();
    let privat = client.make_calendar(&home, "Privat", &["VEVENT"]).unwrap();
    let book = client
        .make_address_book(homes.address_books.as_ref().unwrap_or(&home), "Kontakte")
        .unwrap();
    let event = |uid: &str, title: &str, start: &str, more: &str| {
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:{uid}\r\n\
             DTSTAMP:20261201T000000Z\r\nSUMMARY:{title}\r\nDTSTART:{start}\r\n\
             DURATION:PT1H\r\n{more}END:VEVENT\r\nEND:VCALENDAR\r\n"
        )
    };
    let body = event(
        "a",
        "Zahnarzt",
        "20260310T100000",
        "LOCATION:Marktplatz 1\\, Bremen\r\n",
    );
    put(&client, &privat.url, "a.ics", Kind::Calendar, &body);
    let body = event(
        "b",
        "Yoga",
        "20260105T180000",
        "LOCATION:Studio\r\nRRULE:FREQ=WEEKLY;COUNT=10\r\n",
    );
    put(&client, &privat.url, "b.ics", Kind::Calendar, &body);
    let body = event("c", "Ohne Ort", "20260401T100000", "");
    put(&client, &privat.url, "c.ics", Kind::Calendar, &body);
    put(
        &client,
        &book.url,
        "berg.vcf",
        Kind::AddressBook,
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:berg\r\nFN:Dr. Berg\r\nN:Berg;;;;\r\n\
         ADR;TYPE=WORK:;;Am Wall 2;Bremen;;28195;\r\nEND:VCARD\r\n",
    );

    let account = Account {
        address: server.url.clone(),
        contacts: None,
        user: USER.into(),
        password: PASSWORD.into(),
    };
    let from = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let to = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
    let mut cards = Cards::default();
    read_cards(&account, &mut cards).unwrap();
    let known = read_places(&account, from, to, &cards).unwrap();
    let past: Vec<_> = known
        .past
        .iter()
        .map(|p| format!("{} {} {}", p.date, p.title, p.place))
        .collect();
    // a series once, at its last day
    assert_eq!(
        past,
        [
            "2026-03-10 Zahnarzt Marktplatz 1, Bremen",
            "2026-03-09 Yoga Studio"
        ]
    );
    assert_eq!(known.contacts.len(), 1);
    assert_eq!(known.contacts[0].address, "Am Wall 2, 28195 Bremen");
    let offers = known.offers("Zahnarzt");
    assert_eq!(offers.offers[0].place, "Marktplatz 1, Bremen");

    // read again: what did not change is kept, a new card comes, a deleted one goes
    put(
        &client,
        &book.url,
        "lea.vcf",
        Kind::AddressBook,
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:lea\r\nFN:Lea\r\nN:;Lea;;;\r\nBDAY:1990-12-20\r\nEND:VCARD\r\n",
    );
    read_cards(&account, &mut cards).unwrap();
    assert_eq!((cards.len(), cards.birthdays().len()), (2, 1));
    let berg = client
        .list(&book.url)
        .unwrap()
        .into_iter()
        .find(|r| r.url.path().ends_with("berg.vcf"))
        .unwrap();
    client.delete(&berg.url, None).unwrap();
    read_cards(&account, &mut cards).unwrap();
    assert_eq!(cards.len(), 1);
    assert!(cards.addresses().is_empty());
}

/// The calendars are asked again only when they changed or the days grew; what was read stays.
#[test]
fn unchanged_calendars_keep_their_events() {
    let Some(server) = radicale() else { return };
    let client = Client::new(&server.url, USER, PASSWORD).unwrap();
    let home = client.discover().unwrap().calendars.unwrap();
    let privat = client.make_calendar(&home, "Privat", &["VEVENT"]).unwrap();
    let event = |uid: &str, title: &str, start: &str| {
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:{uid}\r\n\
             DTSTAMP:20261201T000000Z\r\nSUMMARY:{title}\r\nDTSTART:{start}\r\n\
             DURATION:PT1H\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
        )
    };
    put(
        &client,
        &privat.url,
        "a.ics",
        Kind::Calendar,
        &event("a", "Zahnarzt", "20261218T100000"),
    );
    put(
        &client,
        &privat.url,
        "b.ics",
        Kind::Calendar,
        &event("b", "Später", "20270215T100000"),
    );
    let account = Account {
        address: server.url.clone(),
        contacts: None,
        user: USER.into(),
        password: PASSWORD.into(),
    };
    let day = |m, d| NaiveDate::from_ymd_opt(2026, m, d).unwrap();
    let titles = |data: &daylet_view::source::SourceData| {
        let mut t: Vec<_> = data.events.iter().map(|e| e.title.clone()).collect();
        t.sort();
        t
    };
    let mut held = Events::default();

    let (data, missed) = read_events(&account, day(12, 1), day(12, 31), &[], &mut held).unwrap();
    assert!(missed.is_empty());
    assert_eq!(titles(&data), ["Zahnarzt"]);
    // unchanged: the same again
    let (data, _) = read_events(&account, day(12, 1), day(12, 31), &[], &mut held).unwrap();
    assert_eq!(titles(&data), ["Zahnarzt"]);
    // more days: asked again
    let (data, _) = read_events(
        &account,
        day(12, 1),
        NaiveDate::from_ymd_opt(2027, 3, 1).unwrap(),
        &[],
        &mut held,
    )
    .unwrap();
    assert_eq!(titles(&data), ["Später", "Zahnarzt"]);
    // changed: asked again
    put(
        &client,
        &privat.url,
        "c.ics",
        Kind::Calendar,
        &event("c", "Yoga", "20261220T180000"),
    );
    let (data, _) = read_events(&account, day(12, 1), day(12, 31), &[], &mut held).unwrap();
    assert_eq!(titles(&data), ["Yoga", "Zahnarzt"]);

    // a calendar that does not count is listed, but not asked for its events
    let other = client.make_calendar(&home, "Arbeit", &["VEVENT"]).unwrap();
    put(
        &client,
        &other.url,
        "d.ics",
        Kind::Calendar,
        &event("d", "Meeting", "20261221T090000"),
    );
    let only = [privat.url.to_string()];
    let (data, _) = read_events(&account, day(12, 1), day(12, 31), &only, &mut held).unwrap();
    assert_eq!(data.calendars.len(), 2);
    assert_eq!(titles(&data), ["Yoga", "Zahnarzt"]);
    let (data, _) = read_events(&account, day(12, 1), day(12, 31), &[], &mut held).unwrap();
    assert_eq!(titles(&data), ["Meeting", "Yoga", "Zahnarzt"]);
}

/// What was read is kept in a file: the next start shows it without the server, and the days moving
/// on do not make every calendar be read again.
#[test]
fn the_last_state_survives_a_restart() {
    use daylet_view::saved::Saved;

    let Some(server) = radicale() else { return };
    let client = Client::new(&server.url, USER, PASSWORD).unwrap();
    let homes = client.discover().unwrap();
    let home = homes.calendars.clone().unwrap();
    let privat = client.make_calendar(&home, "Privat", &["VEVENT"]).unwrap();
    let book = client
        .make_address_book(homes.address_books.as_ref().unwrap_or(&home), "Kontakte")
        .unwrap();
    put(
        &client,
        &privat.url,
        "a.ics",
        Kind::Calendar,
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:a\r\n\
         DTSTAMP:20261201T000000Z\r\nSUMMARY:Zahnarzt\r\nDTSTART:20261218T100000\r\n\
         DURATION:PT1H\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
    );
    put(
        &client,
        &book.url,
        "lea.vcf",
        Kind::AddressBook,
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:lea\r\nFN:Lea Meier\r\nN:Meier;Lea;;;\r\n\
         BDAY:1990-12-20\r\nEND:VCARD\r\n",
    );
    let account = Account {
        address: server.url.clone(),
        contacts: None,
        user: USER.into(),
        password: PASSWORD.into(),
    };
    let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
    let (mut held, mut cards) = (Events::default(), Cards::default());
    let (data, _) = read_events(&account, day(1), day(20), &[], &mut held).unwrap();
    read_cards(&account, &mut cards).unwrap();

    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("cache.json");
    let at = day(18).and_hms_opt(14, 5, 0).unwrap();
    Saved::new(&account, &data, held, cards, at)
        .write(&file)
        .unwrap();
    assert!(!std::fs::read_to_string(&file).unwrap().contains(PASSWORD));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    // another account's, or a broken one, is not shown
    assert!(Saved::load(&file, &server.url, "jemand").is_none());
    let broken = dir.path().join("broken.json");
    std::fs::write(&broken, "{").unwrap();
    assert!(Saved::load(&broken, &server.url, USER).is_none());

    let mut saved = Saved::load(&file, &server.url, USER).unwrap();
    assert_eq!(saved.read_at, at);
    let shown = saved.source(day(1), day(20));
    assert_eq!(shown.calendars, data.calendars);
    assert_eq!(shown.objects, data.objects);
    assert_eq!(shown.events.len(), 1);
    assert_eq!(shown.birthdays.len(), 1);

    // ten days later nothing changed: what was asked for then is still what is held
    let before = serde_json::to_value(&saved.events).unwrap();
    let (data, _) = read_events(&account, day(11), day(30), &[], &mut saved.events).unwrap();
    assert_eq!(data.events.len(), 1);
    assert_eq!(serde_json::to_value(&saved.events).unwrap(), before);
}
