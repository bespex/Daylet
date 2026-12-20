//! The main view with the example data of the click dummy (`.scratch/clickdummy`):
//! Wednesday, 16 December 2026, 12:04.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use daylet_core::{
    AheadHint, DayView, Lead, Occurrence, OccurrenceKey, Preparation, When, day_view,
};

fn d(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
}

fn t(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).unwrap()
}

fn now() -> NaiveDateTime {
    d(16).and_time(t(12, 4))
}

fn occ(uid: &str, day: u32, title: &str, when: When) -> Occurrence {
    Occurrence {
        key: OccurrenceKey::new(uid, d(day)),
        title: title.into(),
        when,
        origin: Default::default(),
        ends: None,
        absence: Default::default(),
        paused: false,
    }
}

fn timed(h: u32, m: u32, dur_min: u32) -> When {
    let start = t(h, m);
    let end = start + chrono::Duration::minutes(dur_min.into());
    When::Timed { start, end }
}

fn key(uid: &str, day: u32) -> OccurrenceKey {
    OccurrenceKey::new(uid, d(day))
}

fn occurrences() -> Vec<Occurrence> {
    vec![
        // given out of order on purpose
        occ("dentist", 16, "Zahnarzt", timed(14, 30, 60)),
        occ("sync", 16, "Projekt-Sync", timed(10, 0, 60)),
        occ("trash", 17, "Müllabfuhr (Restmüll)", When::AllDay),
        occ("trip", 18, "Kurzreise nach Hamburg", timed(8, 30, 600)),
        occ("lea", 19, "Leas Geburtstag", When::AllDay),
        occ("dinner", 21, "Jahresabschluss-Essen", timed(19, 0, 180)),
        occ("nye", 31, "Silvester mit Freunden", timed(19, 30, 240)),
    ]
}

fn preparations() -> Vec<Preparation> {
    let mut p3 = Preparation::new(
        "p3",
        key("trip", 18),
        "Bahnticket herunterladen",
        Lead::ThreeDays,
    );
    p3.intended = Some(d(16));
    let mut p4 = Preparation::new("p4", key("trip", 18), "Koffer packen", Lead::DayBefore);
    p4.intended = Some(d(17));
    let mut p6 = Preparation::new(
        "p6",
        key("dinner", 21),
        "Tischreservierung bestätigen",
        Lead::ThreeDays,
    );
    p6.done = true;
    vec![
        Preparation::new(
            "p1",
            key("dentist", 16),
            "Versichertenkarte & Befund einstecken",
            Lead::SameDay,
        ),
        Preparation::new(
            "p2",
            key("trash", 17),
            "Tonne an die Straße stellen",
            Lead::DayBefore,
        ),
        p3,
        p4,
        Preparation::new(
            "p5",
            key("dinner", 21),
            "Wichtelgeschenk einpacken",
            Lead::ThreeDays,
        ),
        p6,
        Preparation::new(
            "p7",
            key("nye", 31),
            "Raclette-Zutaten besorgen",
            Lead::DayBefore,
        ),
        Preparation::new("g1", key("lea", 19), "Geschenk besorgen", Lead::OneWeek),
        Preparation::new(
            "g2",
            key("lea", 19),
            "Glückwunsch vorbereiten",
            Lead::SameDay,
        ),
    ]
}

fn view(day: u32) -> DayView {
    day_view(d(day), now(), &occurrences(), &preparations())
}

fn due_ids(v: &DayView) -> Vec<&str> {
    v.due.iter().map(|e| e.id.as_str()).collect()
}

fn hints<'a>(v: &'a DayView, uid: &str) -> Vec<(&'a str, AheadHint)> {
    v.ahead
        .iter()
        .find(|g| g.occurrence.uid == uid)
        .unwrap()
        .preparations
        .iter()
        .map(|e| (e.id.as_str(), e.hint))
        .collect()
}

#[test]
fn agenda_of_today_is_sorted_and_marks_the_past() {
    let v = view(16);
    let agenda: Vec<(&str, bool)> = v
        .agenda
        .iter()
        .map(|a| (a.title.as_str(), a.past))
        .collect();
    assert_eq!(agenda, [("Projekt-Sync", true), ("Zahnarzt", false)]);
}

#[test]
fn today_holds_what_must_be_done_today() {
    let v = view(16);
    // dentist today, bin tomorrow with a lead, train ticket resolved for today
    assert_eq!(due_ids(&v), ["p1", "p2", "p3"]);
    assert_eq!(v.open_count(), 3);
    assert_eq!(v.due[1].occurrence_title, "Müllabfuhr (Restmüll)");
}

#[test]
fn ahead_lists_later_occurrences_whose_shadow_has_reached_the_day() {
    let v = view(16);
    let titles: Vec<&str> = v.ahead.iter().map(|g| g.title.as_str()).collect();
    // the dinner on the 21st (three days ahead) and New Year's Eve cast no shadow yet
    assert_eq!(
        titles,
        [
            "Müllabfuhr (Restmüll)",
            "Kurzreise nach Hamburg",
            "Leas Geburtstag"
        ]
    );

    assert_eq!(hints(&v, "trash"), [("p2", AheadHint::DueOnDay)]);
    assert_eq!(
        hints(&v, "trip"),
        [
            ("p3", AheadHint::Intended(d(16))),
            ("p4", AheadHint::Intended(d(17)))
        ]
    );
    assert_eq!(
        hints(&v, "lea"),
        [("g1", AheadHint::Possible), ("g2", AheadHint::None)]
    );
    let v = view(18);
    assert_eq!(
        hints(&v, "dinner"),
        [("p5", AheadHint::Possible), ("p6", AheadHint::None)]
    );
    assert!(!v.ahead.iter().any(|g| g.occurrence.uid == "nye"));
    assert_eq!(hints(&view(30), "nye"), [("p7", AheadHint::DueOnDay)]);
}

#[test]
fn shadow_per_occurrence_counts_open_preparations() {
    let v = view(16);
    let open: Vec<usize> = v.ahead.iter().map(|g| g.open_count()).collect();
    assert_eq!(open, [1, 2, 2]);
}

#[test]
fn the_gift_moves_to_today_on_the_eve() {
    let v = view(18);
    assert_eq!(due_ids(&v), ["g1"]);
    assert_eq!(hints(&v, "lea")[0], ("g1", AheadHint::DueOnDay));
}

#[test]
fn a_day_without_anything_is_empty() {
    let v = view(25);
    assert!(v.agenda.is_empty());
    assert!(v.due.is_empty());
    assert!(v.ahead.is_empty()); // New Year's Eve casts its shadow from the 30th
}

#[test]
fn preparation_without_occurrence_is_left_out() {
    let mut preps = preparations();
    preps.push(Preparation::new(
        "orphan",
        key("gone", 16),
        "Verwaist",
        Lead::SameDay,
    ));
    let v = day_view(d(16), now(), &occurrences(), &preps);
    assert!(!due_ids(&v).contains(&"orphan"));
}
