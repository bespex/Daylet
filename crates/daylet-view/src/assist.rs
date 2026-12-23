//! What an AI assistant may read (`daylet mcp`): appointments, what they still need, and free time,
//! as lists of flat rows for finding, counting and adding up. Nothing here changes anything.

use chrono::{Datelike, Days, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use daylet_core::schedule::due_day;
use daylet_core::{Occurrence, OccurrenceKey, Origin, When, sun_day};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{Data, Events, hhmm, parse_date};

/// Rows a list holds unless the assistant asks for fewer, and the most it can ask for.
const ROWS: usize = 200;
const MOST_ROWS: usize = 1000;
/// Days one question covers without its own end, and the most.
const DAYS: u64 = 14;
const MOST_DAYS: u64 = 800;

/// The arguments of the reading tools; `tool` is the name they are called by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub enum Ask {
    ListEvents {
        #[serde(default)]
        from: Option<NaiveDate>,
        #[serde(default)]
        until: Option<NaiveDate>,
        #[serde(default)]
        query: String,
        #[serde(default)]
        limit: Option<usize>,
    },
    ListPreparations {
        #[serde(default)]
        from: Option<NaiveDate>,
        #[serde(default)]
        until: Option<NaiveDate>,
        #[serde(default)]
        open_only: bool,
    },
    FreeTime {
        #[serde(default)]
        from: Option<NaiveDate>,
        #[serde(default)]
        until: Option<NaiveDate>,
    },
}

impl Ask {
    /// The call of tool `name` with these arguments (a JSON object, or nothing).
    pub fn from_call(name: &str, arguments: Option<Value>) -> Result<Self, String> {
        let mut call = match arguments {
            Some(Value::Object(map)) => map,
            None | Some(Value::Null) => serde_json::Map::new(),
            Some(_) => return Err("the arguments must be an object".into()),
        };
        call.insert("tool".into(), name.into());
        serde_json::from_value(Value::Object(call)).map_err(|e| e.to_string())
    }

    /// The first and the last day asked for: from today on, two weeks, unless said otherwise.
    pub fn days(&self, today: NaiveDate) -> Result<(NaiveDate, NaiveDate), String> {
        let (Ask::ListEvents { from, until, .. }
        | Ask::ListPreparations { from, until, .. }
        | Ask::FreeTime { from, until }) = self;
        let first = from.unwrap_or(today.min(until.unwrap_or(today)));
        let last = until.unwrap_or(first + Days::new(DAYS - 1));
        if last < first {
            return Err("until lies before from".into());
        }
        if last > first + Days::new(MOST_DAYS) {
            return Err(format!("at most {MOST_DAYS} days at once"));
        }
        Ok((first, last))
    }
}

/// Where an occurrence is found again: its day, its start and the event it belongs to.
pub fn event_id(o: &Occurrence) -> String {
    let start = match o.when {
        When::AllDay => "-".into(),
        When::Timed { start, .. } => hhmm(start),
    };
    format!("{}|{start}|{}", o.day(), o.key.uid)
}

/// The occurrence and start an [`event_id`] names.
pub fn parse_event_id(id: &str) -> Result<(OccurrenceKey, Option<NaiveTime>), String> {
    let mut parts = id.splitn(3, '|');
    let (Some(day), Some(start), Some(uid)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(format!("not an event id: {id}"));
    };
    let start = NaiveTime::parse_from_str(start, "%H:%M").ok();
    Ok((OccurrenceKey::new(uid, parse_date(day)?), start))
}

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

fn weekday(d: NaiveDate) -> &'static str {
    WEEKDAYS[d.weekday().num_days_from_monday() as usize]
}

/// Whether every word stands in one of the texts; case does not matter.
fn has_words(query: &str, texts: &[&str]) -> bool {
    let text = texts.join("\n").to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|w| text.contains(w))
}

impl Data {
    /// Whether the events of these days were read. The example and the phone have what they have.
    pub fn covers(&self, first: NaiveDate, last: NaiveDate) -> bool {
        let st = self.state();
        match (st.events, st.source.from, st.source.to) {
            (Events::Server, Some(from), Some(to)) => from <= first && last <= to,
            (Events::Server, ..) => false,
            _ => true,
        }
    }

    /// The answer to a reading tool.
    pub fn assist(&self, ask: &Ask, now: NaiveDateTime) -> Result<Value, String> {
        let (first, last) = ask.days(now.date())?;
        let mut answer = match ask {
            Ask::ListEvents { query, limit, .. } => {
                let mut rows = self.event_rows(first, last, query);
                let total = rows.len();
                rows.truncate(limit.unwrap_or(ROWS).min(MOST_ROWS));
                json!({ "total": total, "items": rows })
            }
            Ask::ListPreparations { open_only, .. } => {
                let rows = self.preparation_rows(first, last, *open_only, now.date());
                json!({ "total": rows.len(), "items": rows })
            }
            Ask::FreeTime { .. } => json!({ "items": self.free_rows(first, last, now) }),
        };
        answer["from"] = first.to_string().into();
        answer["until"] = last.to_string().into();
        if self.state().events == Events::Example {
            answer["note"] = "No calendar is connected: these are Daylet's examples.".into();
        }
        Ok(answer)
    }

    fn event_rows(&self, first: NaiveDate, last: NaiveDate, query: &str) -> Vec<Value> {
        let st = self.state();
        let details = st.source.details();
        let mut found: Vec<&Occurrence> = st
            .occurrences
            .iter()
            .filter(|o| o.day() <= last && o.last_day() >= first)
            .collect();
        found.sort_by_key(|o| o.sort_key());
        let rows = found.into_iter().filter_map(|o| {
            let calendar = match &o.origin {
                Origin::Contacts => "",
                Origin::Calendar(address) => st
                    .source
                    .calendars
                    .iter()
                    .find(|c| &c.address == address)
                    .map_or("", |c| c.name.as_str()),
            };
            let more = details.get(&(o.key.clone(), o.when));
            let place = more.map_or("", |d| d.place.as_str());
            if !has_words(query, &[&o.title, place, calendar]) {
                return None;
            }
            let mut row = json!({
                "id": event_id(o),
                "date": o.day(),
                "weekday": weekday(o.day()),
                "title": o.title,
            });
            match o.when {
                When::AllDay => row["all_day"] = true.into(),
                When::Timed { start, .. } => {
                    row["start"] = hhmm(start).into();
                    row["end"] = hhmm(o.ends_at().time()).into();
                    row["minutes"] = (o.ends_at() - o.starts_at()).num_minutes().into();
                }
            }
            if o.last_day() > o.day() {
                row["last_day"] = o.last_day().to_string().into();
            }
            for (name, text) in [("place", place), ("calendar", calendar)] {
                if !text.trim().is_empty() {
                    row[name] = text.trim().into();
                }
            }
            if o.origin == Origin::Contacts {
                row["birthday"] = true.into();
            }
            if more.is_some_and(|d| d.declined) {
                row["declined"] = true.into();
            }
            // Its calendar rests, or the user said that it does not take their time.
            if !o.takes_time() {
                row["takes_no_time"] = true.into();
            }
            Some(row)
        });
        rows.collect()
    }

    fn preparation_rows(
        &self,
        first: NaiveDate,
        last: NaiveDate,
        open_only: bool,
        today: NaiveDate,
    ) -> Vec<Value> {
        let st = self.state();
        let mut found: Vec<_> = st
            .preparations
            .iter()
            .filter(|p| !(open_only && p.done))
            .filter_map(|p| Some((st.occurrences.iter().find(|o| o.key == p.occurrence)?, p)))
            .filter(|(o, _)| (first..=last).contains(&o.day()))
            .collect();
        found.sort_by_key(|(o, p)| (o.sort_key(), &p.title));
        found
            .into_iter()
            .map(|(o, p)| {
                json!({
                    "title": p.title,
                    "done": p.done,
                    "do_on": due_day(p, o.day(), today),
                    "event_id": event_id(o),
                    "event": o.title,
                    "event_date": o.day(),
                })
            })
            .collect()
    }

    /// One row per free stretch within the day's frame, today only from now on.
    fn free_rows(&self, first: NaiveDate, last: NaiveDate, now: NaiveDateTime) -> Vec<Value> {
        let st = self.state();
        let mut rows = vec![];
        for day in first.iter_days().take_while(|d| *d <= last) {
            for span in sun_day(day, st.settings.frame, now, &st.occurrences).free {
                let begin = if day == now.date() {
                    let minute = now.time().with_second(0).and_then(|t| t.with_nanosecond(0));
                    span.start.max(minute.unwrap_or(span.start))
                } else {
                    span.start
                };
                if day >= now.date() && begin < span.end {
                    rows.push(json!({
                        "date": day,
                        "weekday": weekday(day),
                        "start": hhmm(begin),
                        "end": hhmm(span.end),
                        "minutes": (span.end - begin).num_minutes(),
                    }));
                }
            }
        }
        rows
    }
}

/// The reading tools with their description and input schema (JSON Schema), as MCP lists them.
pub fn tools() -> Vec<Value> {
    let date = |what: &str| json!({ "type": "string", "format": "date", "description": what });
    let from = date("First day, YYYY-MM-DD; today if left out.");
    let until = date("Last day, YYYY-MM-DD; two weeks from the first if left out.");
    let tool = |name: &str, description: &str, properties: Value| {
        json!({
            "name": name,
            "description": description,
            "annotations": { "readOnlyHint": true },
            "inputSchema": { "type": "object", "properties": properties,
                             "additionalProperties": false },
        })
    };
    vec![
        tool(
            "list_events",
            "The user's appointments and birthdays of these days, past ones too, as rows in order: \
             id, date, weekday, start, end, minutes (or all_day), title, place, calendar. A \
             repeated event has one row per day. For statistics name the whole time, e.g. a month.",
            json!({
                "from": from,
                "until": until,
                "query": { "type": "string",
                           "description": "Words that all occur in title, place or calendar." },
                "limit": { "type": "integer", "minimum": 1, "maximum": MOST_ROWS,
                           "default": ROWS },
            }),
        ),
        tool(
            "list_preparations",
            "What the appointments of these days still need or needed (things to do before them), \
             with the day it is to be done.",
            json!({
                "from": from,
                "until": until,
                "open_only": { "type": "boolean", "default": false },
            }),
        ),
        tool(
            "free_time",
            "The free stretches of these days between appointments, within the hours of the day \
             the user has set. Days that are over have none.",
            json!({ "from": from, "until": until }),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::SourceData;
    use daylet_store::Store;

    fn d(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    fn data() -> Data {
        let data =
            Data::with_store(Store::in_memory().unwrap(), d(12, 16), Events::Server).unwrap();
        let source: SourceData = serde_json::from_value(json!({
            "from": "2026-12-01", "to": "2026-12-31",
            "calendars": [{ "address": "/work/", "name": "Work" }],
            "events": [
                { "uid": "team", "calendar": "/work/", "title": "Team", "date": "2026-12-16",
                  "start": "10:00", "end": "11:30", "place": "Room 4" },
                { "uid": "team", "calendar": "/work/", "title": "Team", "date": "2026-12-09",
                  "start": "10:00", "end": "11:00" },
                { "uid": "trip", "calendar": "/work/", "title": "Trip", "date": "2026-12-14",
                  "endDate": "2026-12-15", "allDay": true },
            ],
            "birthdays": [{ "uid": "mira", "name": "Mira", "date": "1980-12-17" }],
        }))
        .unwrap();
        data.connect(source, d(12, 16)).unwrap();
        data
    }

    fn ask(data: &Data, name: &str, arguments: Value) -> Value {
        let ask = Ask::from_call(name, Some(arguments)).unwrap();
        data.assist(&ask, d(12, 16).and_hms_opt(9, 0, 0).unwrap())
            .unwrap()
    }

    #[test]
    fn lists_the_events_of_a_time_with_their_length() {
        let data = data();
        let all = ask(
            &data,
            "list_events",
            json!({ "from": "2026-12-01", "until": "2026-12-31" }),
        );
        assert_eq!(all["total"], 4);
        let row = &all["items"][2];
        assert_eq!(row["title"], "Team");
        assert_eq!(row["weekday"], "Wed");
        assert_eq!(row["minutes"], 90);
        assert_eq!(row["place"], "Room 4");
        assert_eq!(row["calendar"], "Work");
        assert_eq!(all["items"][1]["last_day"], "2026-12-15");
        assert_eq!(all["items"][3]["birthday"], true);
        // Still going on counts too, and by default it is from today on.
        let from = json!({ "from": "2026-12-15", "until": "2026-12-15" });
        assert_eq!(ask(&data, "list_events", from)["items"][0]["title"], "Trip");
        assert_eq!(ask(&data, "list_events", json!({}))["total"], 2);
        let words = json!({ "from": "2026-12-01", "query": "room TEAM", "limit": 5 });
        assert_eq!(
            ask(&data, "list_events", words)["total"],
            0,
            "not within two weeks"
        );
    }

    #[test]
    fn an_id_leads_back_to_its_event() {
        let data = data();
        let list = ask(&data, "list_events", json!({ "query": "team" }));
        let id = list["items"][0]["id"].as_str().unwrap();
        let (key, start) = parse_event_id(id).unwrap();
        assert_eq!(key, OccurrenceKey::new("team", d(12, 16)));
        assert_eq!(start, NaiveTime::from_hms_opt(10, 0, 0));
        assert!(parse_event_id("team").is_err());
        data.add_preparation(&key, "Print the plan").unwrap();
        let preps = ask(&data, "list_preparations", json!({ "open_only": true }));
        assert_eq!(preps["items"][0]["title"], "Print the plan");
        assert_eq!(preps["items"][0]["event_id"], id);
        assert_eq!(preps["items"][0]["do_on"], "2026-12-16");
    }

    #[test]
    fn free_time_begins_now_and_leaves_out_what_is_taken() {
        let today = json!({ "from": "2026-12-15", "until": "2026-12-16" });
        let free = ask(&data(), "free_time", today);
        let spans: Vec<_> = free["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r["start"].as_str().unwrap(), r["end"].as_str().unwrap()))
            .collect();
        assert_eq!(spans, [("09:00", "10:00"), ("11:30", "22:00")]);
    }

    #[test]
    fn says_which_days_were_read_and_refuses_what_makes_no_sense() {
        let data = data();
        assert!(data.covers(d(12, 1), d(12, 31)));
        assert!(!data.covers(d(11, 1), d(12, 31)));
        assert!(Data::example(d(12, 16)).covers(d(1, 1), d(12, 31)));
        let now = d(12, 16).and_hms_opt(9, 0, 0).unwrap();
        let back = Ask::from_call(
            "list_events",
            Some(json!({ "from": "2026-12-16", "until": "2026-12-01" })),
        );
        assert!(data.assist(&back.unwrap(), now).is_err());
        assert!(Ask::from_call("delete_event", None).is_err());
        assert!(Ask::from_call("free_time", Some(json!({ "x": 1 }))).is_err());
    }

    #[test]
    fn every_listed_tool_can_be_called() {
        for tool in tools() {
            assert!(Ask::from_call(tool["name"].as_str().unwrap(), None).is_ok());
        }
    }
}
