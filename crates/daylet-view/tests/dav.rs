//! The desktop's source against a real server: a Radicale with a calendar, a task list and an
//! address book; what `dav::read` makes of them.

use chrono::NaiveDate;
use daylet_dav::testing::{PASSWORD, USER, radicale};
use daylet_dav::{Client, Error, Kind, Precondition, Url};
use daylet_view::dav::{Account, find, read};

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

    let (account, data) = find(&server.url, USER, PASSWORD, day, day).unwrap();
    assert_eq!(account.address, server.url);
    assert_eq!(data.calendars.len(), 1);
    assert!(!format!("{account:?}").contains(PASSWORD));

    let wrong = find(&server.url, USER, "falsch", day, day).unwrap_err();
    assert!(matches!(wrong, Error::Unauthorized), "{wrong}");
    let nobody = find("http://127.0.0.1:1/", USER, PASSWORD, day, day).unwrap_err();
    assert!(matches!(nobody, Error::Network(_)), "{nobody}");
    let plain = find("http://example.org/", USER, PASSWORD, day, day).unwrap_err();
    assert!(matches!(plain, Error::Address(_)), "{plain}");
}
