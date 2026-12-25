//! A record as a `VTODO` on the CalDAV server, and back (`umsetzung.md` §3.3).
//!
//! What other apps show sits in plain properties: `SUMMARY` (name), `STATUS` and `COMPLETED`
//! (done) and, for a preparation resolved for a day, `DTSTART` as a date. Everything else is in the
//! Daylet block at the end of `DESCRIPTION`: a line `---daylet---`, then the record's JSON. Servers
//! like mailbox.org drop `X-*` properties, so nothing of Daylet's own may live there.
//!
//! Other apps may change an entry. On reading, the plain properties win over the block: an entry
//! ticked or renamed elsewhere counts as ticked or renamed. On writing over an earlier version,
//! text before the marker and all properties Daylet does not set stay as they were.

use calcard::common::PartialDateTime;
use calcard::icalendar::{
    ICalendar, ICalendarComponent, ICalendarComponentType, ICalendarEntry, ICalendarParameter,
    ICalendarProperty, ICalendarStatus, ICalendarValue, ICalendarValueType,
};
use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};

use crate::{Kind, Record};

/// The line that starts the Daylet block in `DESCRIPTION`.
pub const MARKER: &str = "---daylet---";

const PRODID: &str = "-//bespex//Daylet//EN";

/// The two lists on the server: preparations where other apps show them, everything else apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum List {
    /// „Daylet“: one entry per preparation.
    Preparations,
    /// „Daylet · Typen“: own types, settled types, the shared settings.
    Types,
}

impl Kind {
    /// The list records of this kind belong to.
    pub fn list(self) -> List {
        match self {
            Kind::Preparation => List::Preparations,
            Kind::Type | Kind::Dismissed | Kind::Absence | Kind::Settings => List::Types,
        }
    }
}

impl Record {
    /// The list the record belongs to.
    pub fn list(&self) -> List {
        self.kind().list()
    }

    /// The `UID` of its `VTODO`, fixed from kind and id: both devices name the same entry alike.
    pub fn uid(&self) -> String {
        format!("daylet-{}-{}", self.kind().name(), self.id())
    }

    /// The record as an iCalendar object. `previous` is the version last read from the server, if
    /// any: what other apps put there stays. `now` stamps the change.
    pub fn to_ics(&self, previous: Option<&str>, now: DateTime<Utc>) -> String {
        let mut cal = previous
            .and_then(|ics| ICalendar::parse(ics).ok())
            .filter(|cal| todo_index(cal).is_some())
            .unwrap_or_else(|| new_calendar(&self.uid()));
        let i = todo_index(&cal).unwrap_or_default();
        let todo = &mut cal.components[i];

        let stamp = utc(now);
        set(
            todo,
            ICalendarProperty::Dtstamp,
            stamp.clone().into(),
            vec![],
        );
        set(todo, ICalendarProperty::LastModified, stamp.into(), vec![]);
        set(
            todo,
            ICalendarProperty::Summary,
            self.summary().into(),
            vec![],
        );

        if let Record::Preparation(p) = self {
            if p.done {
                set(
                    todo,
                    ICalendarProperty::Status,
                    ICalendarStatus::Completed.into(),
                    vec![],
                );
                if find(todo, &ICalendarProperty::Completed).is_none() {
                    set(todo, ICalendarProperty::Completed, utc(now).into(), vec![]);
                }
            } else {
                set(
                    todo,
                    ICalendarProperty::Status,
                    ICalendarStatus::NeedsAction.into(),
                    vec![],
                );
                remove(todo, &ICalendarProperty::Completed);
                remove(todo, &ICalendarProperty::PercentComplete);
            }
            match p.intended {
                Some(day) => set(
                    todo,
                    ICalendarProperty::Dtstart,
                    date(day).into(),
                    vec![ICalendarParameter::value(ICalendarValueType::Date)],
                ),
                None => remove(todo, &ICalendarProperty::Dtstart),
            }
        }

        let foreign = find(todo, &ICalendarProperty::Description)
            .and_then(text)
            .map(|d| before_marker(&d).to_string())
            .unwrap_or_default();
        let block = format!("{MARKER}\n{}", self.to_json());
        let description = if foreign.is_empty() {
            block
        } else {
            format!("{foreign}\n{block}")
        };
        set(
            todo,
            ICalendarProperty::Description,
            description.into(),
            vec![],
        );
        cal.to_string()
    }

    /// The record in an iCalendar object from the server. `Ok(None)`: an entry without a Daylet
    /// block (someone else's), which Daylet leaves alone.
    pub fn from_ics(ics: &str) -> Result<Option<Record>, String> {
        let cal = ICalendar::parse(ics).map_err(|_| "not an iCalendar object".to_string())?;
        let Some(todo) = todo_index(&cal).map(|i| &cal.components[i]) else {
            return Ok(None);
        };
        let Some(json) = find(todo, &ICalendarProperty::Description)
            .and_then(text)
            .and_then(|d| after_marker(&d).map(str::to_string))
        else {
            return Ok(None);
        };
        let mut record = Record::from_json(&json)?;
        if let Record::Preparation(p) = &mut record {
            if let Some(summary) = find(todo, &ICalendarProperty::Summary).and_then(text) {
                p.title = summary;
            }
            let status = find(todo, &ICalendarProperty::Status).and_then(|e| e.values.first());
            p.done = matches!(
                status,
                Some(ICalendarValue::Status(ICalendarStatus::Completed))
            ) || (status.is_none() && find(todo, &ICalendarProperty::Completed).is_some());
            p.intended = find(todo, &ICalendarProperty::Dtstart)
                .and_then(|e| e.values.first())
                .and_then(|v| match v {
                    ICalendarValue::PartialDateTime(d) => {
                        NaiveDate::from_ymd_opt(d.year?.into(), d.month?.into(), d.day?.into())
                    }
                    _ => None,
                });
        }
        Ok(Some(record))
    }

    /// What other apps show as the entry's name.
    fn summary(&self) -> String {
        match self {
            Record::Preparation(p) => p.title.clone(),
            Record::Type(t) => format!("Typ: {}", t.name),
            Record::Dismissed {
                occurrence: k,
                fits,
            } => {
                let said = if *fits { "passt" } else { "passt nicht" };
                format!("Typ {said}: {} am {}", k.uid, k.day)
            }
            Record::Absence {
                occurrence: k,
                until,
                absence,
            } => {
                let said = match (absence.free, absence.away) {
                    (true, true) => "frei und weg",
                    (true, false) => "frei",
                    (false, true) => "weg",
                    (false, false) => "weder frei noch weg",
                };
                format!("Einordnung: {} bis {until}, {said}", k.day)
            }
            Record::Settings(_) => "Einstellungen".into(),
        }
    }
}

fn new_calendar(uid: &str) -> ICalendar {
    let mut cal = ICalendarComponent::new(ICalendarComponentType::VCalendar);
    cal.add_property(ICalendarProperty::Version, "2.0");
    cal.add_property(ICalendarProperty::Prodid, PRODID);
    cal.component_ids = vec![1];
    let mut todo = ICalendarComponent::new(ICalendarComponentType::VTodo);
    todo.add_uid(uid);
    ICalendar {
        components: vec![cal, todo],
    }
}

fn todo_index(cal: &ICalendar) -> Option<usize> {
    cal.components
        .iter()
        .position(|c| c.component_type == ICalendarComponentType::VTodo)
}

fn find<'a>(c: &'a ICalendarComponent, name: &ICalendarProperty) -> Option<&'a ICalendarEntry> {
    c.entries.iter().find(|e| &e.name == name)
}

fn text(e: &ICalendarEntry) -> Option<String> {
    match e.values.first()? {
        ICalendarValue::Text(t) => Some(t.clone()),
        _ => None,
    }
}

/// Replace every entry of `name` by one with `value`, in the place of the first.
fn set(
    c: &mut ICalendarComponent,
    name: ICalendarProperty,
    value: ICalendarValue,
    params: Vec<ICalendarParameter>,
) {
    let entry = ICalendarEntry::new(name.clone())
        .with_params(params)
        .with_value(value);
    match c.entries.iter().position(|e| e.name == name) {
        Some(i) => {
            c.entries[i] = entry;
            let mut seen = 0;
            c.entries.retain(|e| {
                if e.name == name {
                    seen += 1;
                    seen == 1
                } else {
                    true
                }
            });
        }
        None => c.entries.push(entry),
    }
}

fn remove(c: &mut ICalendarComponent, name: &ICalendarProperty) {
    c.entries.retain(|e| &e.name != name);
}

fn utc(t: DateTime<Utc>) -> PartialDateTime {
    PartialDateTime {
        year: u16::try_from(t.year()).ok(),
        month: u8::try_from(t.month()).ok(),
        day: u8::try_from(t.day()).ok(),
        hour: u8::try_from(t.hour()).ok(),
        minute: u8::try_from(t.minute()).ok(),
        second: u8::try_from(t.second()).ok(),
        tz_hour: Some(0),
        tz_minute: Some(0),
        tz_minus: false,
    }
}

fn date(d: NaiveDate) -> PartialDateTime {
    PartialDateTime {
        year: u16::try_from(d.year()).ok(),
        month: u8::try_from(d.month()).ok(),
        day: u8::try_from(d.day()).ok(),
        ..Default::default()
    }
}

/// The text before the marker line, without trailing line breaks; all of it without a marker.
fn before_marker(description: &str) -> &str {
    let end = marker_line(description).map_or(description.len(), |(start, _)| start);
    description[..end].trim_end_matches(['\n', '\r'])
}

/// The JSON line after the marker.
fn after_marker(description: &str) -> Option<&str> {
    let (_, end) = marker_line(description)?;
    description[end..]
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
}

/// Start and end of the marker line, which must stand on a line of its own.
fn marker_line(description: &str) -> Option<(usize, usize)> {
    let mut offset = 0;
    for line in description.split_inclusive('\n') {
        if line.trim() == MARKER {
            return Some((offset, offset + line.len()));
        }
        offset += line.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use daylet_core::{Cue, EventType, Lead, OccurrenceKey, Preparation, TypePreparation};

    use super::*;
    use crate::Settings;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 18, 9, 30, 0).unwrap()
    }

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn prep() -> Preparation {
        let mut p = Preparation::new(
            "trip@2026-12-20#koffer-packen",
            OccurrenceKey::new("trip", day(20)),
            "Koffer packen",
            Lead::DayBefore,
        );
        p.intended = Some(day(19));
        p
    }

    #[test]
    fn every_kind_survives_the_round_trip() {
        let mut done = prep();
        done.done = true;
        done.intended = None;
        let records = [
            Record::Preparation(prep()),
            Record::Preparation(done),
            Record::Type(EventType {
                id: "t-1".into(),
                name: "Reise; Ausflug, lang".into(),
                cues: vec![Cue::Birthday, Cue::Keyword("Flug".into())],
                preparations: vec![TypePreparation::new("Tickets prüfen", Lead::ThreeDays)],
            }),
            Record::Dismissed {
                occurrence: OccurrenceKey::new("lea", day(19)),
                fits: true,
            },
            Record::Settings(Settings::default()),
        ];
        for r in records {
            let ics = r.to_ics(None, now());
            assert_eq!(Record::from_ics(&ics).unwrap(), Some(r), "{ics}");
        }
    }

    #[test]
    fn other_apps_see_name_state_and_day() {
        let mut p = prep();
        p.done = true;
        let ics = Record::Preparation(p).to_ics(None, now());
        for line in [
            "BEGIN:VTODO",
            "UID:daylet-prep-trip@2026-12-20#koffer-packen",
            "SUMMARY:Koffer packen",
            "STATUS:COMPLETED",
            "COMPLETED:20261218T093000Z",
            "DTSTART;VALUE=DATE:20261219",
            "DTSTAMP:20261218T093000Z",
        ] {
            assert!(ics.contains(line), "{line} missing in\n{ics}");
        }
        assert!(!ics.contains("X-"));
    }

    #[test]
    fn changes_from_other_apps_win() {
        let ics = Record::Preparation(prep()).to_ics(None, now());
        let elsewhere = ics
            .replace("SUMMARY:Koffer packen", "SUMMARY:Großen Koffer packen")
            .replace("STATUS:NEEDS-ACTION", "STATUS:COMPLETED")
            .replace("DTSTART;VALUE=DATE:20261219\r\n", "");
        let Some(Record::Preparation(p)) = Record::from_ics(&elsewhere).unwrap() else {
            panic!("no preparation in\n{elsewhere}");
        };
        assert_eq!(p.title, "Großen Koffer packen");
        assert!(p.done);
        assert_eq!(p.intended, None);
        assert_eq!(p.lead, Lead::DayBefore);
    }

    #[test]
    fn what_other_apps_added_stays() {
        let first = Record::Preparation(prep()).to_ics(None, now());
        let edited = first.replace(
            "DESCRIPTION:",
            "PRIORITY:1\r\nCATEGORIES:Urlaub\r\nDESCRIPTION:Notiz von Hand\\n",
        );
        let mut p = prep();
        p.done = true;
        p.intended = None;
        let ics = Record::Preparation(p.clone()).to_ics(Some(&edited), now());
        assert!(ics.contains("PRIORITY:1"), "{ics}");
        assert!(ics.contains("CATEGORIES:Urlaub"), "{ics}");
        assert!(
            ics.contains("DESCRIPTION:Notiz von Hand\\n---daylet---\\n"),
            "{ics}"
        );
        assert!(!ics.contains("DTSTART"));
        assert_eq!(ics.matches("DESCRIPTION").count(), 1);
        assert_eq!(
            Record::from_ics(&ics).unwrap(),
            Some(Record::Preparation(p.clone()))
        );

        // undone again: the completion goes, the note stays
        p.done = false;
        let ics = Record::Preparation(p).to_ics(Some(&ics), now());
        assert!(ics.contains("STATUS:NEEDS-ACTION"));
        assert!(!ics.contains("COMPLETED:"));
        assert!(ics.contains("Notiz von Hand"));
    }

    #[test]
    fn entries_without_a_block_are_someone_elses() {
        let ics = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nBEGIN:VTODO\r\nUID:1\r\n\
                   SUMMARY:Milch kaufen\r\nDESCRIPTION:nur Text\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
        assert_eq!(Record::from_ics(ics).unwrap(), None);
        let event = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nBEGIN:VEVENT\r\nUID:1\r\n\
                     END:VEVENT\r\nEND:VCALENDAR\r\n";
        assert_eq!(Record::from_ics(event).unwrap(), None);
        assert!(Record::from_ics("kein Kalender").is_err());
    }

    #[test]
    fn records_go_to_their_list() {
        assert_eq!(Record::Preparation(prep()).list(), List::Preparations);
        assert_eq!(Record::Settings(Settings::default()).list(), List::Types);
    }
}
