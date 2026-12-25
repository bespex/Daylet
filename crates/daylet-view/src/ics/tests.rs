use super::*;
use chrono::TimeZone;

fn d(m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, day).unwrap()
}

fn t(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).unwrap()
}

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 19, 10, 0, 0).unwrap()
}

fn cal(body: &str) -> String {
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\n{body}END:VCALENDAR\r\n")
}

const DENTIST: &str = "BEGIN:VEVENT\r\nUID:dentist\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Zahnarzt\r\n\
    LOCATION:Praxis Dr. Berg\\, Marktplatz 1\r\nDESCRIPTION:Befund mitbringen\\nund Karte\r\n\
    DTSTART:20261216T143000\r\nDTEND:20261216T153000\r\n\
    BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\nEND:VEVENT\r\n";

const SYNC: &str = "BEGIN:VEVENT\r\nUID:sync\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Projekt-Sync\r\n\
    DTSTART:20261130T100000\r\nDTEND:20261130T110000\r\nRRULE:FREQ=WEEKLY\r\nEND:VEVENT\r\n";

fn content(e: &EventDto) -> ContentDto {
    e.content.clone()
}

#[test]
fn an_event_shows_what_it_is() {
    let e = event(&cal(DENTIST), d(12, 16), Some(t(14, 30)), "ich@example.org").unwrap();
    assert_eq!(e.uid, "dentist");
    assert_eq!(e.content.title, "Zahnarzt");
    assert_eq!(e.content.place, "Praxis Dr. Berg, Marktplatz 1");
    assert_eq!(e.content.notes, "Befund mitbringen\nund Karte");
    assert_eq!(e.content.reminders, [15]);
    let time = &e.content.time;
    assert_eq!(
        (time.first.as_str(), time.from.as_str(), time.until.as_str()),
        ("2026-12-16", "14:30", "15:30")
    );
    assert_eq!(time.minutes, 60);
    assert!(!e.series && e.repeat.is_none() && e.invited_by.is_none());
    assert!(event(&cal(DENTIST), d(12, 17), None, "").is_none());
}

#[test]
fn one_of_a_series_knows_its_series() {
    let e = event(&cal(SYNC), d(12, 14), None, "").unwrap();
    assert!(e.series && !e.exception && e.series_time_free);
    assert_eq!(e.repeat.as_deref(), Some("weekly"));
    assert_eq!(e.content.time.first, "2026-12-14");
    // an end makes the time of the series hang on it
    let ending = cal(&SYNC.replace("FREQ=WEEKLY", "FREQ=WEEKLY;COUNT=10"));
    assert!(
        !event(&ending, d(12, 14), None, "")
            .unwrap()
            .series_time_free
    );
}

#[test]
fn a_single_event_changes_in_place() {
    let ics = cal(DENTIST);
    let mut new = content(&event(&ics, d(12, 16), None, "").unwrap());
    new.title = "Zahnarzt, Kontrolle".into();
    new.time = new
        .time
        .change(&crate::edit::ChangeDto::Day {
            date: "2026-12-18".into(),
        })
        .unwrap();
    new.place = String::new();
    new.reminders = vec![60];
    let saved = save(&ics, d(12, 16), Some(t(14, 30)), &new, false, now()).unwrap();
    assert!(saved.contains("DTSTART:20261218T143000\r\n"), "{saved}");
    assert!(saved.contains("SUMMARY:Zahnarzt\\, Kontrolle\r\n"));
    assert!(saved.contains("SEQUENCE:1\r\n"));
    assert!(!saved.contains("LOCATION"));
    assert!(saved.contains("TRIGGER:-PT1H\r\n") && !saved.contains("-PT15M"));
    let again = event(&saved, d(12, 18), None, "").unwrap();
    assert_eq!(again.content.title, "Zahnarzt, Kontrolle");
    assert_eq!(again.content.notes, "Befund mitbringen\nund Karte");
    assert_eq!(again.content.reminders, [60]);
}

#[test]
fn one_occurrence_of_a_series_becomes_an_exception() {
    let ics = cal(SYNC);
    let mut new = content(&event(&ics, d(12, 14), None, "").unwrap());
    new.time = new
        .time
        .change(&crate::edit::ChangeDto::From {
            time: "15:00".into(),
        })
        .unwrap();
    new.title = "Projekt-Sync (später)".into();
    let saved = save(&ics, d(12, 14), Some(t(10, 0)), &new, false, now()).unwrap();
    assert!(
        saved.contains("RECURRENCE-ID:20261214T100000\r\n"),
        "{saved}"
    );
    let moved = event(&saved, d(12, 14), None, "").unwrap();
    assert_eq!(moved.content.time.from, "15:00", "{saved}");
    assert_eq!(moved.content.time.until, "16:00");
    assert_eq!(moved.content.title, "Projekt-Sync (später)");
    assert!(moved.exception && moved.series && !moved.series_time_free);
    // the others stay
    let next = event(&saved, d(12, 21), None, "").unwrap();
    assert_eq!(
        (next.content.time.from.as_str(), next.content.title.as_str()),
        ("10:00", "Projekt-Sync")
    );

    // changing it again changes the exception, there is no second one
    let mut again = content(&moved);
    again.time = again
        .time
        .change(&crate::edit::ChangeDto::From {
            time: "16:00".into(),
        })
        .unwrap();
    let twice = save(&saved, d(12, 14), Some(t(15, 0)), &again, false, now()).unwrap();
    assert_eq!(twice.matches("RECURRENCE-ID").count(), 1);
    assert_eq!(
        event(&twice, d(12, 14), None, "")
            .unwrap()
            .content
            .time
            .from,
        "16:00"
    );
}

#[test]
fn the_whole_series_takes_a_new_time_on_its_own_days() {
    let ics = cal(SYNC);
    let mut new = content(&event(&ics, d(12, 14), None, "").unwrap());
    new.time = new
        .time
        .change(&crate::edit::ChangeDto::From {
            time: "09:00".into(),
        })
        .unwrap();
    let saved = save(&ics, d(12, 14), Some(t(10, 0)), &new, true, now()).unwrap();
    // its first day stays the first day
    assert!(saved.contains("DTSTART:20261130T090000\r\n"), "{saved}");
    assert!(saved.contains("RRULE:FREQ=WEEKLY\r\n"));
    assert_eq!(
        event(&saved, d(12, 21), None, "")
            .unwrap()
            .content
            .time
            .from,
        "09:00"
    );

    // another day is not for the whole series
    let mut other = content(&event(&ics, d(12, 14), None, "").unwrap());
    other.time = other
        .time
        .change(&crate::edit::ChangeDto::Day {
            date: "2026-12-15".into(),
        })
        .unwrap();
    assert!(save(&ics, d(12, 14), None, &other, true, now()).is_err());
    // nor a new time once something hangs on the old one
    let left_out = cal(&SYNC.replace(
        "RRULE:FREQ=WEEKLY\r\n",
        "RRULE:FREQ=WEEKLY\r\nEXDATE:20261207T100000\r\n",
    ));
    assert!(save(&left_out, d(12, 14), None, &new, true, now()).is_err());
}

#[test]
fn deleting_leaves_out_one_or_drops_the_object() {
    let ics = cal(SYNC);
    let without = delete(&ics, d(12, 14), None, false, now())
        .unwrap()
        .unwrap();
    assert!(without.contains("EXDATE:20261214T100000\r\n"), "{without}");
    assert!(event(&without, d(12, 14), None, "").is_none());
    assert!(event(&without, d(12, 21), None, "").is_some());
    assert_eq!(delete(&ics, d(12, 14), None, true, now()).unwrap(), None);
    assert_eq!(
        delete(&cal(DENTIST), d(12, 16), None, false, now()).unwrap(),
        None
    );

    // an exception goes along with its occurrence
    let mut new = content(&event(&ics, d(12, 14), None, "").unwrap());
    new.title = "anders".into();
    let changed = save(&ics, d(12, 14), None, &new, false, now()).unwrap();
    let gone = delete(&changed, d(12, 14), None, false, now())
        .unwrap()
        .unwrap();
    assert!(!gone.contains("RECURRENCE-ID"), "{gone}");
    assert!(gone.contains("EXDATE:20261214T100000"));
    assert!(event(&gone, d(12, 14), None, "").is_none());
}

#[test]
fn a_new_event_is_written_whole() {
    let content = ContentDto {
        title: "Friseur; kurz".into(),
        time: DraftDto {
            first: "2026-12-22".into(),
            last: "2026-12-22".into(),
            from: "11:00".into(),
            until: "11:30".into(),
            all_day: false,
            minutes: 30,
        },
        place: "Hauptstraße 5".into(),
        notes: String::new(),
        reminders: vec![],
    };
    let ics = create("new-1@daylet", &content, None, now());
    assert!(ics.starts_with("BEGIN:VCALENDAR\r\n") && ics.ends_with("END:VCALENDAR\r\n"));
    assert!(ics.contains("UID:new-1@daylet\r\n") && !ics.contains("VALARM"));
    // a single event in UTC
    assert!(
        ics.lines()
            .any(|l| l.starts_with("DTSTART:") && l.ends_with('Z')),
        "{ics}"
    );
    let e = event(&ics, d(12, 22), None, "").unwrap();
    assert_eq!(e.content.title, "Friseur; kurz");
    assert_eq!(
        (e.content.time.from.as_str(), e.content.time.until.as_str()),
        ("11:00", "11:30")
    );
    assert_eq!(e.content.place, "Hauptstraße 5");

    // a series floats, so it keeps its hour over summer time
    let weekly = create("new-2@daylet", &content, Some("FREQ=WEEKLY"), now());
    assert!(weekly.contains("DTSTART:20261222T110000\r\n"), "{weekly}");
    assert_eq!(
        event(&weekly, d(12, 29), None, "")
            .unwrap()
            .repeat
            .as_deref(),
        Some("weekly")
    );

    // a whole day
    let mut day = content.clone();
    day.time.all_day = true;
    let all_day = create("new-3@daylet", &day, None, now());
    assert!(
        all_day.contains("DTSTART;VALUE=DATE:20261222\r\nDTEND;VALUE=DATE:20261223\r\n"),
        "{all_day}"
    );
    assert!(
        event(&all_day, d(12, 22), None, "")
            .unwrap()
            .content
            .time
            .all_day
    );
}

#[test]
fn an_invitation_names_who_invited() {
    let ics = cal(
        "BEGIN:VEVENT\r\nUID:inv\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Jour fixe\r\n\
         DTSTART:20261217T090000\r\nDTEND:20261217T093000\r\n\
         ORGANIZER;CN=\"Kim Berg\":mailto:kim@example.org\r\n\
         ATTENDEE;CN=Kim Berg;PARTSTAT=ACCEPTED:mailto:kim@example.org\r\n\
         ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:ich@example.org\r\n\
         ATTENDEE:mailto:jo@example.org\r\nEND:VEVENT\r\n",
    );
    let e = event(&ics, d(12, 17), None, "ich@example.org").unwrap();
    assert_eq!(e.invited_by.as_deref(), Some("Kim Berg"));
    assert_eq!(e.guests, 2);
    // organised by oneself: one's own
    let own = event(&ics, d(12, 17), None, "KIM@example.org").unwrap();
    assert_eq!((own.invited_by, own.guests), (None, 2));
}

#[test]
fn a_series_in_a_time_zone_keeps_it_and_its_alarms() {
    // the VTIMEZONE and the VALARM count when components are numbered
    let ics = cal("BEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\n\
         BEGIN:STANDARD\r\nDTSTART:19701025T030000\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\n\
         RRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\r\nEND:STANDARD\r\n\
         BEGIN:DAYLIGHT\r\nDTSTART:19700329T020000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\n\
         RRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\r\nEND:DAYLIGHT\r\nEND:VTIMEZONE\r\n\
         BEGIN:VEVENT\r\nUID:yoga\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Yoga\r\n\
         DTSTART;TZID=Europe/Berlin:20261201T190000\r\nDTEND;TZID=Europe/Berlin:20261201T200000\r\n\
         RRULE:FREQ=WEEKLY\r\nX-OTHER-CLIENT:keep me\r\n\
         BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT30M\r\nEND:VALARM\r\nEND:VEVENT\r\n");
    let e = event(
        &ics,
        NaiveDate::from_ymd_opt(2026, 12, 8).unwrap(),
        None,
        "",
    )
    .unwrap();
    assert_eq!(e.content.reminders, [30]);
    let mut new = content(&e);
    new.notes = "Matte mitnehmen".into();
    let saved = save(&ics, d(12, 8), None, &new, false, now()).unwrap();
    assert!(
        saved.contains("RECURRENCE-ID;TZID=Europe/Berlin:20261208T190000\r\n"),
        "{saved}"
    );
    assert!(saved.contains("X-OTHER-CLIENT:keep me"));
    assert!(saved.contains("BEGIN:VTIMEZONE"));
    let changed = event(&saved, d(12, 8), None, "").unwrap();
    assert_eq!(changed.content.notes, "Matte mitnehmen");
    assert_eq!(changed.content.reminders, [30]);
    assert!(
        event(&saved, d(12, 15), None, "")
            .unwrap()
            .content
            .notes
            .is_empty()
    );
}

#[test]
fn durations_and_long_lines() {
    assert_eq!(duration_minutes("-PT15M"), Some(-15));
    assert_eq!(duration_minutes("-P1DT9H"), Some(-1980));
    assert_eq!(duration_minutes("PT0S"), Some(0));
    assert_eq!(duration_minutes("-P1W"), Some(-10080));
    assert_eq!(minutes_duration(-15), "-PT15M");
    assert_eq!(minutes_duration(-1980), "-P1DT9H");
    assert_eq!(minutes_duration(0), "PT0S");
    assert_eq!(minutes_duration(-1440), "-P1D");
    assert_eq!(minutes_duration(540), "PT9H");

    let mut long = Comp::new("VEVENT");
    let text = "Ein sehr langer Titel mit Umlauten äöü, der über die Grenze von fünfundsiebzig Zeichen hinausgeht";
    long.set(Prop::text("SUMMARY", text));
    let written = long.to_string();
    assert!(written.lines().all(|l| l.len() <= 75), "{written}");
    assert_eq!(Comp::parse(&written).unwrap().text("SUMMARY"), text);
}

#[test]
fn an_exception_with_its_own_sequence_still_replaces_its_occurrence() {
    // calcard pairs exceptions by SEQUENCE; other clients count it up for an exception alone
    let ics = cal(&format!(
        "{SYNC}BEGIN:VEVENT\r\nUID:sync\r\nDTSTAMP:20261219T100000Z\r\nSUMMARY:X\r\n\
         DTSTART:20261214T150000\r\nDTEND:20261214T160000\r\nRECURRENCE-ID:20261214T100000\r\n\
         SEQUENCE:3\r\nEND:VEVENT\r\n"
    ));
    let seen: Vec<_> = crate::dav::events_from_ics(&ics, "c", d(12, 13), d(12, 15), "")
        .into_iter()
        .map(|e| (e.start, e.title))
        .collect();
    assert_eq!(seen, [(Some("15:00".to_string()), "X".to_string())]);
}

#[test]
fn the_desktop_reads_place_alarms_and_a_refusal() {
    let ics = cal(&format!(
        "{}BEGIN:VEVENT\r\nUID:no\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Abgelehnt\r\n\
         DTSTART:20261216T090000\r\nDTEND:20261216T100000\r\nORGANIZER:mailto:kim@example.org\r\n\
         ATTENDEE;PARTSTAT=DECLINED:mailto:ich@example.org\r\nEND:VEVENT\r\n",
        DENTIST
    ));
    let events = crate::dav::events_from_ics(&ics, "c", d(12, 15), d(12, 17), "ich@example.org");
    let dentist = events.iter().find(|e| e.uid == "dentist").unwrap();
    assert_eq!(dentist.place, "Praxis Dr. Berg, Marktplatz 1");
    assert_eq!(dentist.reminders, [15]);
    assert!(!dentist.declined);
    assert!(events.iter().find(|e| e.uid == "no").unwrap().declined);
}

#[test]
fn unmanaged_valarms_survive_reminder_edits() {
    let ics = cal(
        "BEGIN:VEVENT\r\nUID:alm\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Termin\r\n\
         DTSTART:20261216T100000Z\r\nDTEND:20261216T110000Z\r\n\
         BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\n\
         BEGIN:VALARM\r\nACTION:EMAIL\r\nTRIGGER:-PT30M\r\nDESCRIPTION:Mail\r\nEND:VALARM\r\n\
         BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER;VALUE=DATE-TIME:20261216T090000Z\r\nEND:VALARM\r\n\
         BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER;RELATED=END:-PT5M\r\nEND:VALARM\r\n\
         END:VEVENT\r\n",
    );
    let e = event(&ics, d(12, 16), None, "").unwrap();
    assert_eq!(e.content.reminders, [15]);
    let mut new = content(&e);
    new.reminders = vec![60];
    let saved = save(&ics, d(12, 16), None, &new, false, now()).unwrap();
    assert!(saved.contains("TRIGGER:-PT1H"), "{saved}");
    assert!(!saved.contains("TRIGGER:-PT15M"), "{saved}");
    assert!(saved.contains("ACTION:EMAIL"), "{saved}");
    assert!(
        saved.contains("TRIGGER;VALUE=DATE-TIME:20261216T090000Z"),
        "{saved}"
    );
    assert!(saved.contains("TRIGGER;RELATED=END:-PT5M"), "{saved}");
}

#[test]
fn delete_following_truncates_series_or_drops_from_first() {
    let ics = cal(SYNC);
    // Deleting from the first occurrence removes the whole object.
    assert!(
        delete_following(&ics, d(11, 30), None, now())
            .unwrap()
            .is_none()
    );
    // Deleting from the second occurrence truncates with UNTIL=20261213T235959Z.
    let kept = delete_following(&ics, d(12, 14), None, now())
        .unwrap()
        .unwrap();
    assert!(kept.contains("UNTIL=20261213T235959Z"), "{kept}");
    assert!(event(&kept, d(12, 7), None, "").is_some());
    assert!(event(&kept, d(12, 14), None, "").is_none());
}

#[test]
fn save_following_splits_series_and_shifts_weekday() {
    let ics = cal(
        "BEGIN:VEVENT\r\nUID:kurs\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Kurs\r\n\
         DTSTART:20261207T180000\r\nDTEND:20261207T190000\r\n\
         RRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=10\r\nEND:VEVENT\r\n",
    );
    let e = event(&ics, d(12, 14), None, "").unwrap();
    let mut new = content(&e);
    // Move Monday 2026-12-14 -> Wednesday 2026-12-16
    new.time.first = "2026-12-16".into();
    new.time.last = "2026-12-16".into();
    new.title = "Kurs (neu)".into();
    let SplitResult::Split { truncated, created } =
        save_following(&ics, d(12, 14), None, &new, "kurs-new", now()).unwrap()
    else {
        panic!("expected split");
    };
    assert!(truncated.contains("UNTIL=20261213T235959Z"), "{truncated}");
    assert!(!truncated.contains("COUNT="), "{truncated}");
    assert!(event(&truncated, d(12, 7), None, "").is_some());
    assert!(event(&truncated, d(12, 14), None, "").is_none());

    assert!(created.contains("UID:kurs-new"), "{created}");
    assert!(created.contains("BYDAY=WE"), "{created}");
    assert!(!created.contains("COUNT="), "{created}");
    assert_eq!(
        event(&created, d(12, 16), None, "").unwrap().content.title,
        "Kurs (neu)"
    );
    assert_eq!(
        event(&created, d(12, 23), None, "").unwrap().content.title,
        "Kurs (neu)"
    );
}
