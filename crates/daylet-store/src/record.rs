//! One stored entry of Daylet's own data and its JSON (`umsetzung.md` §3.3).
//!
//! Every record is one entry on the device and later one `VTODO` on the server: a preparation, an
//! own type, what was said about an event or the shared settings. The JSON is the content of the Daylet
//! block (`{"v":1,"kind":…}`); on the server the visible parts of a preparation (name, done, for
//! today) also go into `SUMMARY`, `STATUS` and `DTSTART`.

use chrono::{NaiveDate, NaiveTime};
use daylet_core::{
    Absence, Cue, Daily, DayFrame, DayRule, EventType, Lead, NoticeDay, NotifySettings,
    OccurrenceKey, Preparation, TypePreparation,
};
use serde::{Deserialize, Serialize};

/// Version of the JSON; a newer one is not read but left alone.
pub const VERSION: u32 = 1;

/// The id of the one settings record.
pub const SETTINGS_ID: &str = "settings";

/// The kinds of records, as they appear in the JSON and in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Preparation,
    Type,
    Dismissed,
    Absence,
    Settings,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Preparation,
        Kind::Type,
        Kind::Dismissed,
        Kind::Absence,
        Kind::Settings,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Preparation => "prep",
            Kind::Type => "type",
            Kind::Dismissed => "dismissed",
            Kind::Absence => "absence",
            Kind::Settings => "settings",
        }
    }

    pub fn from_name(name: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.name() == name)
    }
}

/// Settings both devices share: which calendars count, the frame of the day for the sunshine and the
/// general reminders.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Settings {
    pub frame: DayFrame,
    /// Addresses of the calendars that count; empty means all.
    pub calendars: Vec<String>,
    /// Leave out the birthdays of the contacts.
    pub hide_birthdays: bool,
    /// Addresses of the calendars that rest while the user is free.
    pub paused: Vec<String>,
    pub notify: NotifySettings,
}

/// One entry of Daylet's own data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    Preparation(Preparation),
    Type(EventType),
    /// The type Daylet recognised for this occurrence was settled: it fits, or it does not.
    Dismissed {
        occurrence: OccurrenceKey,
        fits: bool,
    },
    /// Whether the user is free or away during this occurrence; `until` is its last day.
    Absence {
        occurrence: OccurrenceKey,
        until: NaiveDate,
        absence: Absence,
    },
    Settings(Settings),
}

impl Record {
    pub fn kind(&self) -> Kind {
        match self {
            Record::Preparation(_) => Kind::Preparation,
            Record::Type(_) => Kind::Type,
            Record::Dismissed { .. } => Kind::Dismissed,
            Record::Absence { .. } => Kind::Absence,
            Record::Settings(_) => Kind::Settings,
        }
    }

    /// The id within its kind; fixed, so two devices name the same entry alike.
    pub fn id(&self) -> String {
        match self {
            Record::Preparation(p) => p.id.clone(),
            Record::Type(t) => t.id.clone(),
            Record::Dismissed { occurrence, .. } | Record::Absence { occurrence, .. } => {
                dismissed_id(occurrence)
            }
            Record::Settings(_) => SETTINGS_ID.into(),
        }
    }

    /// The day after which the record is no longer needed: the last day of its
    /// occurrence.
    pub fn occurrence_day(&self) -> Option<NaiveDate> {
        match self {
            Record::Preparation(p) => Some(p.occurrence.day),
            Record::Dismissed { occurrence, .. } => Some(occurrence.day),
            Record::Absence { until, .. } => Some(*until),
            Record::Type(_) | Record::Settings(_) => None,
        }
    }

    pub fn to_json(&self) -> String {
        // Serialising plain structs of strings, numbers and lists cannot fail.
        serde_json::to_string(&Wire::of(self)).unwrap_or_default()
    }

    pub fn from_json(json: &str) -> Result<Record, String> {
        let wire: Wire = serde_json::from_str(json).map_err(|e| e.to_string())?;
        wire.into_record()
    }
}

/// The id of a settled type or of an absence: event UID and day.
pub fn dismissed_id(key: &OccurrenceKey) -> String {
    format!("{}@{}", key.uid, key.day)
}

/// An id `prefix-…` no other device will come up with (own types have nothing to derive one from).
pub fn fresh_id(prefix: &str) -> String {
    use std::hash::{BuildHasher, RandomState};
    let random = RandomState::new().hash_one(std::process::id());
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    format!("{prefix}-{nanos:x}{random:016x}")
}

// The JSON. Separate from the domain types so the core stays free of serialisation and the format
// can only change on purpose.

#[derive(Serialize, Deserialize)]
struct Wire {
    v: u32,
    #[serde(flatten)]
    body: Body,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Body {
    Prep {
        id: String,
        event: String,
        occ: NaiveDate,
        title: String,
        #[serde(default)]
        done: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        intended: Option<NaiveDate>,
        #[serde(default)]
        lead: WireLead,
    },
    Type {
        id: String,
        name: String,
        #[serde(default)]
        cues: Vec<WireCue>,
        #[serde(default)]
        preparations: Vec<WireTypePrep>,
    },
    Dismissed {
        event: String,
        occ: NaiveDate,
        /// Missing in what an older Daylet wrote: there a suggestion could only be ignored.
        #[serde(default)]
        fits: bool,
    },
    Absence {
        event: String,
        occ: NaiveDate,
        until: NaiveDate,
        #[serde(default)]
        free: bool,
        #[serde(default)]
        away: bool,
    },
    Settings {
        #[serde(default = "default_start")]
        start: NaiveTime,
        #[serde(default = "default_end")]
        end: NaiveTime,
        #[serde(default)]
        calendars: Vec<String>,
        #[serde(default, rename = "hideBirthdays")]
        hide_birthdays: bool,
        #[serde(default)]
        paused: Vec<String>,
        #[serde(default)]
        notify: WireNotify,
    },
}

/// The general reminders; `timed` in minutes before, `null` for none.
#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct WireNotify {
    timed: Option<u32>,
    all_day: WireDayRule,
    birthday: WireDayRule,
    open: WireDaily,
}

#[derive(Serialize, Deserialize)]
struct WireDaily {
    on: bool,
    at: NaiveTime,
}

#[derive(Serialize, Deserialize)]
struct WireDayRule {
    on: WireNoticeDay,
    at: NaiveTime,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
enum WireNoticeDay {
    Eve,
    Day,
    Never,
}

impl Default for WireNotify {
    fn default() -> Self {
        NotifySettings::default().into()
    }
}

impl From<NotifySettings> for WireNotify {
    fn from(n: NotifySettings) -> Self {
        Self {
            timed: n.timed,
            all_day: n.all_day.into(),
            birthday: n.birthday.into(),
            open: WireDaily {
                on: n.open.on,
                at: n.open.at,
            },
        }
    }
}

impl From<WireNotify> for NotifySettings {
    fn from(n: WireNotify) -> Self {
        Self {
            timed: n.timed,
            all_day: n.all_day.into(),
            birthday: n.birthday.into(),
            open: Daily {
                on: n.open.on,
                at: n.open.at,
            },
        }
    }
}

impl From<DayRule> for WireDayRule {
    fn from(r: DayRule) -> Self {
        Self {
            on: match r.on {
                Some(NoticeDay::Eve) => WireNoticeDay::Eve,
                Some(NoticeDay::SameDay) => WireNoticeDay::Day,
                None => WireNoticeDay::Never,
            },
            at: r.at,
        }
    }
}

impl From<WireDayRule> for DayRule {
    fn from(r: WireDayRule) -> Self {
        Self {
            on: match r.on {
                WireNoticeDay::Eve => Some(NoticeDay::Eve),
                WireNoticeDay::Day => Some(NoticeDay::SameDay),
                WireNoticeDay::Never => None,
            },
            at: r.at,
        }
    }
}

fn default_start() -> NaiveTime {
    DayFrame::default().start
}

fn default_end() -> NaiveTime {
    DayFrame::default().end
}

#[derive(Serialize, Deserialize, Clone, Copy, Default)]
#[serde(rename_all = "camelCase")]
enum WireLead {
    #[default]
    SameDay,
    DayBefore,
    ThreeDays,
    OneWeek,
}

impl From<Lead> for WireLead {
    fn from(lead: Lead) -> Self {
        match lead {
            Lead::SameDay => WireLead::SameDay,
            Lead::DayBefore => WireLead::DayBefore,
            Lead::ThreeDays => WireLead::ThreeDays,
            Lead::OneWeek => WireLead::OneWeek,
        }
    }
}

impl From<WireLead> for Lead {
    fn from(lead: WireLead) -> Self {
        match lead {
            WireLead::SameDay => Lead::SameDay,
            WireLead::DayBefore => Lead::DayBefore,
            WireLead::ThreeDays => Lead::ThreeDays,
            WireLead::OneWeek => Lead::OneWeek,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum WireCue {
    Keyword(String),
    Calendar(String),
    Birthday,
}

#[derive(Serialize, Deserialize)]
struct WireTypePrep {
    title: String,
    #[serde(default)]
    lead: WireLead,
}

impl Wire {
    fn of(record: &Record) -> Self {
        let body = match record {
            Record::Preparation(p) => Body::Prep {
                id: p.id.clone(),
                event: p.occurrence.uid.clone(),
                occ: p.occurrence.day,
                title: p.title.clone(),
                done: p.done,
                intended: p.intended,
                lead: p.lead.into(),
            },
            Record::Type(t) => Body::Type {
                id: t.id.clone(),
                name: t.name.clone(),
                cues: t
                    .cues
                    .iter()
                    .map(|c| match c {
                        Cue::Keyword(k) => WireCue::Keyword(k.clone()),
                        Cue::Calendar(c) => WireCue::Calendar(c.clone()),
                        Cue::Birthday => WireCue::Birthday,
                    })
                    .collect(),
                preparations: t
                    .preparations
                    .iter()
                    .map(|p| WireTypePrep {
                        title: p.title.clone(),
                        lead: p.lead.into(),
                    })
                    .collect(),
            },
            Record::Dismissed { occurrence, fits } => Body::Dismissed {
                event: occurrence.uid.clone(),
                occ: occurrence.day,
                fits: *fits,
            },
            Record::Absence {
                occurrence,
                until,
                absence,
            } => Body::Absence {
                event: occurrence.uid.clone(),
                occ: occurrence.day,
                until: *until,
                free: absence.free,
                away: absence.away,
            },
            Record::Settings(s) => Body::Settings {
                start: s.frame.start,
                end: s.frame.end,
                calendars: s.calendars.clone(),
                hide_birthdays: s.hide_birthdays,
                paused: s.paused.clone(),
                notify: s.notify.clone().into(),
            },
        };
        Wire { v: VERSION, body }
    }

    fn into_record(self) -> Result<Record, String> {
        if self.v > VERSION {
            return Err(format!("written by a newer Daylet (version {})", self.v));
        }
        Ok(match self.body {
            Body::Prep {
                id,
                event,
                occ,
                title,
                done,
                intended,
                lead,
            } => Record::Preparation(Preparation {
                id,
                occurrence: OccurrenceKey::new(event, occ),
                title,
                done,
                intended,
                lead: lead.into(),
            }),
            Body::Type {
                id,
                name,
                cues,
                preparations,
            } => Record::Type(EventType {
                id,
                name,
                cues: cues
                    .into_iter()
                    .map(|c| match c {
                        WireCue::Keyword(k) => Cue::Keyword(k),
                        WireCue::Calendar(c) => Cue::Calendar(c),
                        WireCue::Birthday => Cue::Birthday,
                    })
                    .collect(),
                preparations: preparations
                    .into_iter()
                    .map(|p| TypePreparation::new(p.title, p.lead.into()))
                    .collect(),
            }),
            Body::Dismissed { event, occ, fits } => Record::Dismissed {
                occurrence: OccurrenceKey::new(event, occ),
                fits,
            },
            Body::Absence {
                event,
                occ,
                until,
                free,
                away,
            } => Record::Absence {
                occurrence: OccurrenceKey::new(event, occ),
                until,
                absence: Absence { free, away },
            },
            Body::Settings {
                start,
                end,
                calendars,
                hide_birthdays,
                paused,
                notify,
            } => Record::Settings(Settings {
                frame: DayFrame { start, end },
                calendars,
                hide_birthdays,
                paused,
                notify: notify.into(),
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    #[test]
    fn every_kind_survives_the_round_trip() {
        let mut prep = Preparation::new(
            "trip@2026-12-18#koffer-packen",
            OccurrenceKey::new("trip", day(18)),
            "Koffer packen",
            Lead::DayBefore,
        );
        prep.done = true;
        prep.intended = Some(day(17));
        let ty = EventType {
            id: "t-1".into(),
            name: "Reise".into(),
            cues: vec![
                Cue::Birthday,
                Cue::Keyword("Flug".into()),
                Cue::Calendar("/cal/privat/".into()),
            ],
            preparations: vec![TypePreparation::new("Tickets prüfen", Lead::ThreeDays)],
        };
        let records = [
            Record::Preparation(prep),
            Record::Type(ty),
            Record::Dismissed {
                occurrence: OccurrenceKey::new("lea", day(19)),
                fits: true,
            },
            Record::Absence {
                occurrence: OccurrenceKey::new("tirol", day(21)),
                until: day(27),
                absence: Absence {
                    free: true,
                    away: false,
                },
            },
            Record::Settings(Settings {
                frame: DayFrame {
                    start: NaiveTime::from_hms_opt(6, 30, 0).unwrap(),
                    end: NaiveTime::from_hms_opt(23, 0, 0).unwrap(),
                },
                calendars: vec!["/cal/privat/".into()],
                hide_birthdays: true,
                paused: vec!["/cal/arbeit/".into()],
                notify: NotifySettings {
                    timed: None,
                    birthday: DayRule {
                        on: None,
                        ..NotifySettings::default().birthday
                    },
                    open: Daily {
                        on: false,
                        at: NaiveTime::from_hms_opt(19, 30, 0).unwrap(),
                    },
                    ..NotifySettings::default()
                },
            }),
        ];
        for r in records {
            assert_eq!(Record::from_json(&r.to_json()).unwrap(), r);
        }
    }

    #[test]
    fn the_json_is_the_daylet_block() {
        let prep = Preparation::new(
            "p",
            OccurrenceKey::new("trash", day(17)),
            "Tonne",
            Lead::DayBefore,
        );
        let json: serde_json::Value =
            serde_json::from_str(&Record::Preparation(prep).to_json()).unwrap();
        assert_eq!(json["v"], 1);
        assert_eq!(json["kind"], "prep");
        assert_eq!(json["event"], "trash");
        assert_eq!(json["occ"], "2026-12-17");
        assert_eq!(json["lead"], "dayBefore");
        assert!(json.get("intended").is_none());
    }

    #[test]
    fn missing_fields_take_their_defaults_and_newer_versions_are_refused() {
        let r = Record::from_json(r#"{"v":1,"kind":"settings"}"#).unwrap();
        assert_eq!(r, Record::Settings(Settings::default()));
        let p = Record::from_json(
            r#"{"v":1,"kind":"prep","id":"x","event":"e","occ":"2026-12-17","title":"T","extra":1}"#,
        )
        .unwrap();
        assert!(matches!(p, Record::Preparation(p) if !p.done && p.lead == Lead::SameDay));
        assert!(Record::from_json(r#"{"v":2,"kind":"settings"}"#).is_err());
        assert!(Record::from_json(r#"{"v":1,"kind":"journal"}"#).is_err());
    }
}
