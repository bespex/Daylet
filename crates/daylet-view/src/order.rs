//! What Spex has Daylet do once the user has confirmed it there (`daylet mcp --spex`): enter an
//! event, move or delete one occurrence, add a preparation. Here an order becomes what the sheet
//! would save; the shell sends it. An assistant on `daylet mcp` cannot give orders.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::assist::parse_event_id;
use crate::edit::{ChangeDto, DraftDto};
use crate::ics::ContentDto;
use crate::{Data, hhmm};

/// Length of an event without an end, in minutes.
const LENGTH: i64 = 60;

/// One order; `tool` is the name it is called by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub enum Order {
    AddEvent {
        title: String,
        date: NaiveDate,
        /// `HH:MM`; without one it lasts all day.
        #[serde(default)]
        start: Option<String>,
        #[serde(default)]
        end: Option<String>,
        #[serde(default)]
        place: String,
        #[serde(default)]
        notes: String,
        /// Name of the calendar; the first that takes changes without one.
        #[serde(default)]
        calendar: String,
    },
    MoveEvent {
        event_id: String,
        date: NaiveDate,
        /// The old start without one.
        #[serde(default)]
        start: Option<String>,
        /// The old length without one.
        #[serde(default)]
        end: Option<String>,
    },
    DeleteEvent {
        event_id: String,
    },
    AddPreparation {
        event_id: String,
        title: String,
    },
}

/// An occurrence as the sheet names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub calendar: String,
    pub uid: String,
    pub date: String,
    pub start: Option<String>,
}

impl Order {
    /// The call of tool `name` with these arguments.
    pub fn from_call(name: &str, arguments: Option<Value>) -> Result<Self, String> {
        let Some(Value::Object(mut call)) = arguments else {
            return Err("the arguments must be an object".into());
        };
        call.insert("tool".into(), name.into());
        serde_json::from_value(Value::Object(call)).map_err(|e| e.to_string())
    }

    /// The day whose events must have been read to carry it out.
    pub fn day(&self) -> Result<NaiveDate, String> {
        match self {
            Order::AddEvent { date, .. } => Ok(*date),
            Order::MoveEvent { event_id, .. }
            | Order::DeleteEvent { event_id }
            | Order::AddPreparation { event_id, .. } => Ok(parse_event_id(event_id)?.0.day),
        }
    }
}

/// `draft` at these times: the start decides, a missing end keeps the length.
fn at(
    draft: DraftDto,
    date: NaiveDate,
    start: Option<&str>,
    end: Option<&str>,
) -> Result<DraftDto, String> {
    let time = |t: &str| {
        NaiveTime::parse_from_str(t, "%H:%M")
            .map(hhmm)
            .map_err(|_| format!("not a time: {t}"))
    };
    let date = date.to_string();
    let mut draft = draft.change(&ChangeDto::Day { date: date.clone() })?;
    if let Some(start) = start {
        draft = draft.change(&ChangeDto::From { time: time(start)? })?;
    }
    if let Some(end) = end {
        let end = time(end)?;
        if end <= draft.from {
            return Err(format!(
                "the end {end} is not after the start {}",
                draft.from
            ));
        }
        draft = draft.change(&ChangeDto::LastDay { date })?;
        draft = draft.change(&ChangeDto::Until { time: end })?;
    }
    Ok(draft)
}

impl Data {
    /// The calendar a new event goes into: the one of this name, else the first.
    pub fn target(&self, name: &str) -> Result<String, String> {
        let all = self.targets();
        let wanted = name.trim().to_lowercase();
        let named = all.iter().find(|t| t.name.to_lowercase() == wanted);
        if named.is_none() && !wanted.is_empty() {
            return Err(format!(
                "there is no calendar “{}” to write to",
                name.trim()
            ));
        }
        let target = named.or(all.first());
        target
            .map(|t| t.address.clone())
            .ok_or("no calendar takes new events".into())
    }

    /// The content of a new event.
    pub fn new_content(&self, order: &Order, now: NaiveDateTime) -> Result<ContentDto, String> {
        let Order::AddEvent {
            title,
            date,
            start,
            end,
            place,
            notes,
            ..
        } = order
        else {
            return Err("not a new event".into());
        };
        if title.trim().is_empty() {
            return Err("an event needs a title".into());
        }
        let draft = self.new_event(*date, now);
        let time = match start.as_deref() {
            None if end.is_some() => return Err("an end needs a start".into()),
            None => at(draft, *date, None, None)?.change(&ChangeDto::AllDay { on: true })?,
            Some(start) => {
                let begins = draft.change(&ChangeDto::AllDay { on: false })?;
                let hour = begins.change(&ChangeDto::Length { minutes: LENGTH })?;
                at(hour, *date, Some(start), end.as_deref())?
            }
        };
        Ok(ContentDto {
            title: title.trim().into(),
            time,
            place: place.trim().into(),
            notes: notes.trim().into(),
            reminders: vec![],
        })
    }

    /// Where an event listed under this id is kept.
    pub fn place_of(&self, event_id: &str) -> Result<Place, String> {
        let (key, start) = parse_event_id(event_id)?;
        let occurrence = self.occurrence(&key)?;
        let daylet_core::Origin::Calendar(calendar) = occurrence.origin else {
            return Err("a birthday comes from the contacts".into());
        };
        Ok(Place {
            calendar,
            uid: key.uid,
            date: key.day.to_string(),
            start: start.map(hhmm),
        })
    }

    /// The content of a listed event at its new time.
    pub fn moved_content(
        &self,
        place: &Place,
        order: &Order,
        me: &str,
    ) -> Result<ContentDto, String> {
        let Order::MoveEvent {
            date, start, end, ..
        } = order
        else {
            return Err("not a move".into());
        };
        let begins = place.start.as_deref();
        let begins = begins.and_then(|t| NaiveTime::parse_from_str(t, "%H:%M").ok());
        let event = self
            .event(
                &place.calendar,
                &place.uid,
                crate::parse_date(&place.date)?,
                begins,
                me,
            )
            .ok_or("this event is no longer there")?;
        if !event.writable {
            return Err("this calendar does not take changes".into());
        }
        let mut content = event.content;
        let mut draft = content.time;
        if draft.all_day && start.is_some() {
            draft = draft.change(&ChangeDto::AllDay { on: false })?;
            draft = draft.change(&ChangeDto::Length { minutes: LENGTH })?;
        }
        content.time = at(draft, *date, start.as_deref(), end.as_deref())?;
        Ok(content)
    }
}

/// The orders with their description and input schema, listed only for Spex.
pub fn tools() -> Vec<Value> {
    let text = |what: &str| json!({ "type": "string", "description": what });
    let date = json!({ "type": "string", "format": "date" });
    let id = text("An id from list_events; of a repeated event only that day is meant.");
    let tool = |name: &str, what: &str, properties: Value, required: &[&str]| {
        json!({
            "name": name,
            "description": format!("{what} Only once the user has confirmed exactly this."),
            "annotations": { "destructiveHint": name == "delete_event" },
            "inputSchema": { "type": "object", "properties": properties, "required": required,
                             "additionalProperties": false },
        })
    };
    let start = text("HH:MM");
    vec![
        tool(
            "add_event",
            "Enter a new event; without a start it lasts all day, without an end an hour.",
            json!({ "title": text("Short"), "date": date, "start": start, "end": start,
                    "place": text("Where"), "notes": text("More"),
                    "calendar": text("Name of the calendar") }),
            &["title", "date"],
        ),
        tool(
            "move_event",
            "Move an event to another day or time; without an end it keeps its length.",
            json!({ "event_id": id, "date": date, "start": start, "end": start }),
            &["event_id", "date"],
        ),
        tool(
            "add_preparation",
            "Add something to do before an event.",
            json!({ "event_id": id, "title": text("What is to be done") }),
            &["event_id", "title"],
        ),
        tool(
            "delete_event",
            "Delete an event.",
            json!({ "event_id": id }),
            &["event_id"],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Events;
    use crate::source::SourceData;
    use daylet_store::Store;

    const TEAM: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:team\r\n\
        DTSTAMP:20261201T000000Z\r\nDTSTART:20261216T100000\r\nDTEND:20261216T113000\r\n\
        SUMMARY:Team\r\nLOCATION:Room 4\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn now() -> NaiveDateTime {
        d(15).and_hms_opt(9, 0, 0).unwrap()
    }

    fn data() -> Data {
        let data = Data::with_store(Store::in_memory().unwrap(), d(15), Events::Server).unwrap();
        let mut source: SourceData = serde_json::from_value(json!({
            "from": "2026-12-01", "to": "2026-12-31",
            "calendars": [{ "address": "/work/", "name": "Work" }, { "address": "/home/", "name": "Home" }],
            "events": [{ "uid": "team", "calendar": "/work/", "title": "Team", "date": "2026-12-16",
                         "start": "10:00", "end": "11:30" }],
            "birthdays": [{ "uid": "mira", "name": "Mira", "date": "1980-12-17" }],
        }))
        .unwrap();
        source.objects.push(crate::source::CalendarObject {
            calendar: "/work/".into(),
            url: "/work/team.ics".into(),
            etag: None,
            body: TEAM.into(),
            uid: "team".into(),
        });
        data.connect(source, d(15)).unwrap();
        data
    }

    fn add(arguments: Value) -> Result<DraftDto, String> {
        let order = Order::from_call("add_event", Some(arguments)).unwrap();
        data().new_content(&order, now()).map(|c| c.time)
    }

    #[test]
    fn a_new_event_gets_its_time() {
        let full =
            json!({ "title": "Plan", "date": "2026-12-18", "start": "9:15", "end": "11:00" });
        let time = add(full).unwrap();
        assert_eq!(
            (time.first.as_str(), time.last.as_str()),
            ("2026-12-18", "2026-12-18")
        );
        assert_eq!(
            (time.from.as_str(), time.until.as_str()),
            ("09:15", "11:00")
        );
        assert!(!time.all_day);
        let open = add(json!({ "title": "Plan", "date": "2026-12-18", "start": "23:30" })).unwrap();
        assert_eq!(open.minutes, 60);
        assert_eq!(open.last, "2026-12-19");
        let day = add(json!({ "title": "Fair", "date": "2026-12-18" })).unwrap();
        assert!(day.all_day && day.first == "2026-12-18" && day.last == day.first);
        for wrong in [
            json!({ "title": " ", "date": "2026-12-18" }),
            json!({ "title": "x", "date": "2026-12-18", "start": "three" }),
            json!({ "title": "x", "date": "2026-12-18", "end": "10:00" }),
            json!({ "title": "x", "date": "2026-12-18", "start": "10:00", "end": "09:00" }),
        ] {
            assert!(add(wrong.clone()).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_calendar_is_found_by_its_name() {
        let data = data();
        assert_eq!(data.target("home").unwrap(), "/home/");
        assert_eq!(data.target("").unwrap(), "/work/");
        assert!(data.target("Club").is_err());
    }

    #[test]
    fn a_moved_event_keeps_what_is_not_said() {
        let data = data();
        let id = "2026-12-16|10:00|team";
        let place = data.place_of(id).unwrap();
        assert_eq!(place.calendar, "/work/");
        let moved = |more: Value| {
            let mut args = json!({ "event_id": id, "date": "2026-12-18" });
            args.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            let order = Order::from_call("move_event", Some(args)).unwrap();
            assert_eq!(order.day().unwrap(), d(16));
            data.moved_content(&place, &order, "").unwrap()
        };
        let day = moved(json!({}));
        assert_eq!((day.title.as_str(), day.place.as_str()), ("Team", "Room 4"));
        assert_eq!(
            (day.time.from.as_str(), day.time.until.as_str()),
            ("10:00", "11:30")
        );
        assert_eq!(day.time.first, "2026-12-18");
        let later = moved(json!({ "start": "14:00" })).time;
        assert_eq!(
            (later.from.as_str(), later.until.as_str()),
            ("14:00", "15:30")
        );
        let short = moved(json!({ "start": "14:00", "end": "14:30" })).time;
        assert_eq!(short.minutes, 30);
        assert!(data.place_of("2026-12-17|-|mira").is_err());
        assert!(data.place_of("2026-12-20|10:00|team").is_err());
    }

    #[test]
    fn an_assistant_is_not_offered_orders() {
        let reading: Vec<Value> = crate::assist::tools();
        for order in tools() {
            assert!(reading.iter().all(|t| t["name"] != order["name"]));
            assert_ne!(order["annotations"]["readOnlyHint"], true);
        }
    }
}
