//! Events in a CalDAV calendar object (iCalendar, RFC 5545): what the sheet of an event shows, and the
//! object after a change, after deleting one occurrence, or for a new event (`termine-bearbeiten.md`).
//! The desktop writes the result back with `bespex-dav`; the phone uses its calendar provider instead.
//!
//! Recurrences are unfolded with `calcard`, in the machine's time zone like [`crate::dav`]. Changes
//! are made on the lines of the object, so whatever Daylet does not know (attendees, colours,
//! properties of other clients) stays as it was.
//!
//! Times are written in the form the event had: in its time zone, in UTC or floating. A new event,
//! or one that gets a time for the first time, is written in UTC, a new series floating: so no time
//! zone is named that the object does not define.

use calcard::common::timezone::Tz;
use calcard::icalendar::dates::TimeOrDelta;
use calcard::icalendar::timezone::TzResolver;
use calcard::icalendar::{ICalendar, ICalendarComponentType};
use chrono::{DateTime, Days, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};

use crate::edit::{DraftDto, repeat_name};

/// What can be changed of an event; `reminders` in minutes before the start (all-day: before the
/// midnight it begins with), empty: the general ones apply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentDto {
    pub title: String,
    pub time: DraftDto,
    #[serde(default)]
    pub place: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub reminders: Vec<i64>,
}

/// One occurrence as the sheet shows it, and what may be done with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventDto {
    pub uid: String,
    /// Address of its calendar; set by the caller.
    pub calendar: String,
    pub content: ContentDto,
    /// How it repeats (`daily`, `weekly`, … as [`repeat_name`]); `None` for a single event.
    pub repeat: Option<String>,
    /// One of a series.
    pub series: bool,
    /// The time of the whole series can be changed: nothing in it hangs on the old time (an end,
    /// left out or changed occurrences).
    pub series_time_free: bool,
    /// One occurrence can be changed on its own (always, over CalDAV).
    pub single_free: bool,
    /// An occurrence that already differs from its series.
    pub exception: bool,
    /// The calendar takes changes; set by the caller.
    pub writable: bool,
    /// Who invited, if it was somebody else.
    pub invited_by: Option<String>,
    /// Attendees besides the organizer.
    pub guests: usize,
}

// ---- reading ------------------------------------------------------------------------------------

/// The occurrence of the object on `date` (local), at `start` if several are that day. `me` is the
/// account's user: an e-mail address tells own events from invitations.
pub fn event(ics: &str, date: NaiveDate, start: Option<NaiveTime>, me: &str) -> Option<EventDto> {
    let object = Object::parse(ics)?;
    let found = object.find(date, start)?;
    let comp = object.event_comp(found.comp)?;
    let master = object.master();
    let series = master.is_some_and(Comp::repeats);
    let organizer = comp.prop("ORGANIZER");
    let organizer_mail = organizer.map(|o| mail(&o.value));
    let attendees: Vec<&Prop> = comp.props("ATTENDEE").collect();
    let guests = attendees
        .iter()
        .filter(|a| Some(mail(&a.value)) != organizer_mail)
        .count();
    let own = organizer_mail.is_none_or(|m| me.contains('@') && m.eq_ignore_ascii_case(me));
    let invited_by = (!own && !attendees.is_empty()).then(|| {
        organizer
            .and_then(|o| o.param("CN"))
            .map(|cn| cn.trim_matches('"').to_string())
            .unwrap_or_else(|| organizer_mail.unwrap_or_default().to_string())
    });
    Some(EventDto {
        uid: comp.text("UID"),
        calendar: String::new(),
        content: ContentDto {
            title: comp.text("SUMMARY"),
            time: found.draft(),
            place: comp.text("LOCATION"),
            notes: comp.text("DESCRIPTION"),
            reminders: comp.reminders(),
        },
        repeat: master.filter(|m| m.repeats()).map(|m| {
            repeat_name(&m.prop("RRULE").map(|r| r.value.clone()).unwrap_or_default()).to_string()
        }),
        series,
        series_time_free: series && master.is_some_and(|m| object.time_free(m)),
        single_free: true,
        exception: found.recurrence.is_some() && !found.from_master,
        writable: true,
        invited_by,
        guests,
    })
}

/// `name@example.org` of `mailto:name@example.org`.
fn mail(value: &str) -> &str {
    let v = value.trim();
    v.get(..7)
        .filter(|p| p.eq_ignore_ascii_case("mailto:"))
        .map_or(v, |_| &v[7..])
}

// ---- changing -----------------------------------------------------------------------------------

/// The object after `new` was written over the occurrence on `date` (at `start`), or over its
/// `whole` series. For the whole series only the time of day may change, not its day.
pub fn save(
    ics: &str,
    date: NaiveDate,
    start: Option<NaiveTime>,
    new: &ContentDto,
    whole: bool,
    now: DateTime<Utc>,
) -> Result<String, String> {
    let mut object = Object::parse(ics).ok_or("Der Termin lässt sich nicht lesen.")?;
    let found = object
        .find(date, start)
        .ok_or("Der Termin ist nicht mehr da.")?;
    let old_title = object
        .event_comp(found.comp)
        .ok_or("Der Termin ist nicht mehr da.")?
        .text("SUMMARY");
    let old_time = found.draft();
    let series = object.master().is_some_and(Comp::repeats);
    let moved = !same_time(&old_time, &new.time);

    let index = if series && whole {
        if moved && !whole_series_possible(&old_time, &new.time) {
            return Err("Für die ganze Serie geht nur eine andere Uhrzeit am selben Tag.".into());
        }
        let master = object.master().ok_or("Die Serie fehlt.")?;
        if moved && !object.time_free(master) {
            return Err("Die Uhrzeit dieser Serie lässt sich nur je Termin ändern.".into());
        }
        object.master_index().ok_or("Die Serie fehlt.")?
    } else if series && found.from_master {
        // a new exception: the occurrence as it was, without the rule
        let master = object.master().ok_or("Die Serie fehlt.")?;
        let recurrence = found
            .recurrence
            .clone()
            .ok_or("Der Termin ist nicht mehr da.")?;
        let mut copy = master.clone();
        for name in ["RRULE", "RDATE", "EXDATE", "EXRULE", "RECURRENCE-ID"] {
            copy.remove(name);
        }
        copy.set(recurrence.renamed("RECURRENCE-ID"));
        let at = object.master_index().unwrap_or(0) + 1;
        object.root.children.insert(at, copy);
        // its time is that of this occurrence, not the series' first
        let zones = object.cal.build_owned_tz_resolver();
        object.root.children[at].set_time(&old_time, found.start_form.clone(), &zones);
        at
    } else {
        object
            .child_index(found.comp)
            .ok_or("Der Termin ist nicht mehr da.")?
    };

    let zones = object.cal.build_owned_tz_resolver();
    let target = &mut object.root.children[index];
    if new.title != old_title {
        target.set(Prop::text("SUMMARY", new.title.trim()));
    }
    for (name, value) in [("LOCATION", &new.place), ("DESCRIPTION", &new.notes)] {
        if value.trim() != target.text(name).trim() {
            if value.trim().is_empty() {
                target.remove(name);
            } else {
                target.set(Prop::text(name, value.trim()));
            }
        }
    }
    if moved {
        let mut time = new.time.clone();
        if series && whole {
            // the series keeps its day; only the time of day changes
            let first = target.start_date().ok_or("Die Serie hat keinen Beginn.")?;
            let length = parse(&time.last)? - parse(&time.first)?;
            time.first = first.to_string();
            time.last = (first + length).to_string();
        }
        let form = target.start_form();
        target.set_time(&time, form, &zones);
        // an exception keeps the series' count: so every client pairs them
        if target.prop("RECURRENCE-ID").is_none() {
            let sequence = target
                .prop("SEQUENCE")
                .and_then(|s| s.value.trim().parse::<i64>().ok())
                .unwrap_or(0);
            target.set(Prop::new("SEQUENCE", (sequence + 1).to_string()));
        }
    }
    if new.reminders != target.reminders() {
        target.set_reminders(&new.reminders);
    }
    target.set(Prop::new("DTSTAMP", stamp(now)));
    target.set(Prop::new("LAST-MODIFIED", stamp(now)));
    Ok(object.to_string())
}

/// The object without the occurrence on `date` (at `start`), or without its `whole` series;
/// `None`: nothing is left, delete the object.
pub fn delete(
    ics: &str,
    date: NaiveDate,
    start: Option<NaiveTime>,
    whole: bool,
    now: DateTime<Utc>,
) -> Result<Option<String>, String> {
    let mut object = Object::parse(ics).ok_or("Der Termin lässt sich nicht lesen.")?;
    let found = object
        .find(date, start)
        .ok_or("Der Termin ist nicht mehr da.")?;
    let series = object.master().is_some_and(Comp::repeats);
    if !series || whole {
        return Ok(None);
    }
    let recurrence = found.recurrence.ok_or("Der Termin ist nicht mehr da.")?;
    if !found.from_master
        && let Some(i) = object.child_index(found.comp)
    {
        object.root.children.remove(i);
    }
    let i = object.master_index().ok_or("Die Serie fehlt.")?;
    let master = &mut object.root.children[i];
    master.add(recurrence.renamed("EXDATE"));
    master.set(Prop::new("DTSTAMP", stamp(now)));
    master.set(Prop::new("LAST-MODIFIED", stamp(now)));
    Ok(Some(object.to_string()))
}

/// Result of changing a recurring series from one occurrence onward (*dieser und alle folgenden*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitResult {
    /// The occurrence was the first one: the existing object was updated in place.
    InPlace(String),
    /// Earlier occurrences stay in `truncated`; the changed series starts anew in `created`.
    Split { truncated: String, created: String },
}

/// The object without the occurrence on `date` and all following occurrences of its series;
/// `None`: the occurrence is the first (or not a series), so the whole object is deleted.
pub fn delete_following(
    ics: &str,
    date: NaiveDate,
    start: Option<NaiveTime>,
    now: DateTime<Utc>,
) -> Result<Option<String>, String> {
    let mut object = Object::parse(ics).ok_or("Der Termin lässt sich nicht lesen.")?;
    let _found = object
        .find(date, start)
        .ok_or("Der Termin ist nicht mehr da.")?;
    let Some(master) = object.master() else {
        return Ok(None);
    };
    if !master.repeats() || master.start_date().is_some_and(|first| date <= first) {
        return Ok(None);
    }
    truncate_before(&mut object, date, now)?;
    Ok(Some(object.to_string()))
}

/// Writes `new` over the occurrence on `date` and all following occurrences of its series.
/// Earlier occurrences remain untouched; if `date` is after the first occurrence, the series is
/// split into the truncated existing object and a new series object with `new_uid`.
pub fn save_following(
    ics: &str,
    date: NaiveDate,
    start: Option<NaiveTime>,
    new: &ContentDto,
    new_uid: &str,
    now: DateTime<Utc>,
) -> Result<SplitResult, String> {
    let mut object = Object::parse(ics).ok_or("Der Termin lässt sich nicht lesen.")?;
    let found = object
        .find(date, start)
        .ok_or("Der Termin ist nicht mehr da.")?;
    let old_time = found.draft();
    let master_idx = object.master_index().ok_or("Die Serie fehlt.")?;
    let rrule = object.root.children[master_idx]
        .prop("RRULE")
        .map(|p| p.value.clone())
        .ok_or("Der Termin hat keine Serienregel.")?;
    let first = object.root.children[master_idx].start_date();
    let old_day = parse(&old_time.first)?;
    let new_day = parse(&new.time.first)?;

    if first.is_some_and(|f| date <= f) {
        let zones = object.cal.build_owned_tz_resolver();
        let target = &mut object.root.children[master_idx];
        target.set(Prop::text("SUMMARY", new.title.trim()));
        for (name, value) in [("LOCATION", &new.place), ("DESCRIPTION", &new.notes)] {
            if value.trim().is_empty() {
                target.remove(name);
            } else {
                target.set(Prop::text(name, value.trim()));
            }
        }
        let form = target.start_form();
        target.set_time(&new.time, form, &zones);
        let shifted = shift_rrule(&rrule, old_day, new_day, false);
        target.set(Prop::new("RRULE", shifted));
        let sequence = target
            .prop("SEQUENCE")
            .and_then(|s| s.value.trim().parse::<i64>().ok())
            .unwrap_or(0);
        target.set(Prop::new("SEQUENCE", (sequence + 1).to_string()));
        if new.reminders != target.reminders() {
            target.set_reminders(&new.reminders);
        }
        target.set(Prop::new("DTSTAMP", stamp(now)));
        target.set(Prop::new("LAST-MODIFIED", stamp(now)));
        return Ok(SplitResult::InPlace(object.to_string()));
    }

    truncate_before(&mut object, date, now)?;
    let next_rule = shift_rrule(&rrule, old_day, new_day, true);
    let created = create(new_uid, new, Some(&next_rule), now);
    Ok(SplitResult::Split {
        truncated: object.to_string(),
        created,
    })
}

/// Truncates a recurring object so no occurrences remain on or after `cutoff`.
fn truncate_before(
    object: &mut Object,
    cutoff: NaiveDate,
    now: DateTime<Utc>,
) -> Result<(), String> {
    let prev = cutoff.pred_opt().ok_or("Das Datum liegt zu weit zurück.")?;
    let master_idx = object.master_index().ok_or("Die Serie fehlt.")?;
    let all_day = matches!(object.root.children[master_idx].start_form(), Form::Date);
    let until = if all_day {
        prev.format("%Y%m%d").to_string()
    } else {
        format!("{}T235959Z", prev.format("%Y%m%d"))
    };

    // Drop exception VEVENTs on or after cutoff.
    let mut keep_children = Vec::with_capacity(object.root.children.len());
    for (i, child) in object.root.children.drain(..).enumerate() {
        if i != master_idx
            && child.name == "VEVENT"
            && child
                .prop("RECURRENCE-ID")
                .and_then(|p| ics_date(&p.value))
                .is_some_and(|d| d >= cutoff)
        {
            continue;
        }
        keep_children.push(child);
    }
    object.root.children = keep_children;

    let master_idx = object.master_index().ok_or("Die Serie fehlt.")?;
    let master = &mut object.root.children[master_idx];
    let old_rule = master
        .prop("RRULE")
        .map(|p| p.value.clone())
        .ok_or("Der Termin hat keine Serienregel.")?;
    let mut parts: Vec<String> = old_rule
        .split(';')
        .filter(|part| {
            let up = part.trim().to_ascii_uppercase();
            !up.is_empty() && !up.starts_with("UNTIL=") && !up.starts_with("COUNT=")
        })
        .map(|s| s.trim().to_string())
        .collect();
    parts.push(format!("UNTIL={until}"));
    master.set(Prop::new("RRULE", parts.join(";")));

    // Drop EXDATE properties on or after cutoff.
    master.props.retain(|p| {
        if p.name != "EXDATE" {
            return true;
        }
        !ics_date(&p.value).is_some_and(|d| d >= cutoff)
    });

    master.set(Prop::new("DTSTAMP", stamp(now)));
    master.set(Prop::new("LAST-MODIFIED", stamp(now)));
    Ok(())
}

fn ics_date(value: &str) -> Option<NaiveDate> {
    let digits: String = value.trim().chars().take(8).collect();
    NaiveDate::parse_from_str(&digits, "%Y%m%d").ok()
}

fn rfc_weekday(day: NaiveDate) -> &'static str {
    use chrono::Datelike;
    match day.weekday() {
        chrono::Weekday::Mon => "MO",
        chrono::Weekday::Tue => "TU",
        chrono::Weekday::Wed => "WE",
        chrono::Weekday::Thu => "TH",
        chrono::Weekday::Fri => "FR",
        chrono::Weekday::Sat => "SA",
        chrono::Weekday::Sun => "SU",
    }
}

/// Adjusts an `RRULE` for a split series: drops `COUNT` when requested and shifts a single
/// matching `BYDAY` weekday if the event moved to another day of the week.
fn shift_rrule(rule: &str, old_day: NaiveDate, new_day: NaiveDate, drop_count: bool) -> String {
    let old_wd = rfc_weekday(old_day);
    let new_wd = rfc_weekday(new_day);
    rule.split(';')
        .filter_map(|part| {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                return None;
            }
            let up = trimmed.to_ascii_uppercase();
            if drop_count && up.starts_with("COUNT=") {
                return None;
            }
            if old_wd != new_wd
                && let Some(val) = up.strip_prefix("BYDAY=")
                && val == old_wd
            {
                return Some(format!("BYDAY={new_wd}"));
            }
            Some(trimmed.to_string())
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// A new calendar object with one event; `rule` an `RRULE` value like `FREQ=WEEKLY`.
pub fn create(uid: &str, content: &ContentDto, rule: Option<&str>, now: DateTime<Utc>) -> String {
    let mut event = Comp::new("VEVENT");
    event.set(Prop::text("UID", uid));
    event.set(Prop::new("DTSTAMP", stamp(now)));
    event.set(Prop::new("CREATED", stamp(now)));
    event.set(Prop::new("LAST-MODIFIED", stamp(now)));
    event.set(Prop::text("SUMMARY", content.title.trim()));
    let form = if rule.is_some() {
        Form::Floating
    } else {
        Form::Utc
    };
    event.set_time(
        &content.time,
        form,
        &ICalendar::default().build_owned_tz_resolver(),
    );
    if let Some(r) = rule {
        event.set(Prop::new("RRULE", r.to_string()));
    }
    for (name, value) in [
        ("LOCATION", &content.place),
        ("DESCRIPTION", &content.notes),
    ] {
        if !value.trim().is_empty() {
            event.set(Prop::text(name, value.trim()));
        }
    }
    event.set_reminders(&content.reminders);
    let mut root = Comp::new("VCALENDAR");
    root.set(Prop::new("VERSION", "2.0".into()));
    root.set(Prop::new("PRODID", "-//be spex//Daylet//DE".into()));
    root.children.push(event);
    root.to_string()
}

/// The same time: day, length and, unless all-day, the time of day.
pub fn same_time(a: &DraftDto, b: &DraftDto) -> bool {
    a.all_day == b.all_day
        && a.first == b.first
        && a.last == b.last
        && (a.all_day || a.from == b.from && a.until == b.until)
}

/// Whether the whole series can take this time: unchanged, or another time of day on the same day.
pub fn whole_series_possible(old: &DraftDto, new: &DraftDto) -> bool {
    same_time(old, new) || old.first == new.first && !old.all_day && !new.all_day
}

fn parse(date: &str) -> Result<NaiveDate, String> {
    crate::parse_date(date)
}

fn stamp(now: DateTime<Utc>) -> String {
    now.format("%Y%m%dT%H%M%SZ").to_string()
}

/// The object as calcard should unfold it: calcard pairs an exception with its series only if both
/// have the same `SEQUENCE`, while clients may count it up for the exception alone.
pub(crate) fn unfoldable(ics: &str) -> Option<String> {
    let root = Comp::parse(ics)?;
    Some(paired(&root).to_string())
}

fn paired(root: &Comp) -> Comp {
    let mut root = root.clone();
    let sequence = |c: &Comp| c.prop("SEQUENCE").map(|s| s.value.trim().to_string());
    let masters: Vec<(String, Option<String>)> = root
        .children
        .iter()
        .filter(|c| c.name == "VEVENT" && c.prop("RECURRENCE-ID").is_none())
        .map(|c| (c.text("UID"), sequence(c)))
        .collect();
    for c in root
        .children
        .iter_mut()
        .filter(|c| c.name == "VEVENT" && c.prop("RECURRENCE-ID").is_some())
    {
        let uid = c.text("UID");
        if let Some((_, seq)) = masters.iter().find(|(u, _)| *u == uid) {
            match seq {
                Some(seq) => c.set(Prop::new("SEQUENCE", seq.clone())),
                None => c.remove("SEQUENCE"),
            }
        }
    }
    root
}

// ---- the object ---------------------------------------------------------------------------------

/// A calendar object as calcard reads it, and as lines to change.
struct Object {
    cal: ICalendar,
    root: Comp,
}

/// An occurrence found in the object.
struct Found {
    /// calcard's id of the component it comes from.
    comp: u32,
    from_master: bool,
    start: NaiveDateTime,
    end: NaiveDateTime,
    all_day: bool,
    /// Its `RECURRENCE-ID` (as a property named so), for one of a series.
    recurrence: Option<Prop>,
    /// The form of the time it starts at.
    start_form: Form,
}

impl Found {
    fn draft(&self) -> DraftDto {
        let (from, until) = if self.all_day {
            ("09:00".to_string(), "10:00".to_string())
        } else {
            (hhmm(self.start.time()), hhmm(self.end.time()))
        };
        // all-day ends are exclusive: an event of one day ends the next morning
        let last = if self.all_day {
            self.end
                .date()
                .pred_opt()
                .unwrap_or(self.start.date())
                .max(self.start.date())
        } else {
            self.end.date()
        };
        let minutes = if self.all_day {
            0
        } else {
            (self.end - self.start).num_minutes()
        };
        DraftDto {
            first: self.start.date().to_string(),
            last: last.to_string(),
            from,
            until,
            all_day: self.all_day,
            minutes,
        }
    }
}

fn hhmm(t: NaiveTime) -> String {
    t.format("%H:%M").to_string()
}

impl Object {
    fn parse(ics: &str) -> Option<Self> {
        let root = Comp::parse(ics)?;
        let cal = ICalendar::parse(paired(&root).to_string()).ok()?;
        Some(Self { cal, root })
    }

    /// The event that holds the rule, or the only one.
    fn master(&self) -> Option<&Comp> {
        self.master_index().map(|i| &self.root.children[i])
    }

    fn master_index(&self) -> Option<usize> {
        self.root
            .children
            .iter()
            .position(|c| c.name == "VEVENT" && c.prop("RECURRENCE-ID").is_none())
    }

    /// The direct child that calcard numbers `id` (components are numbered in the order they
    /// begin, the calendar itself 0).
    fn child_index(&self, id: u32) -> Option<usize> {
        let mut next = 1;
        for (i, c) in self.root.children.iter().enumerate() {
            if next == id {
                return Some(i);
            }
            next += c.size();
        }
        None
    }

    fn event_comp(&self, id: u32) -> Option<&Comp> {
        self.child_index(id).map(|i| &self.root.children[i])
    }

    /// Nothing in the series hangs on its time: no end, nothing left out or changed.
    fn time_free(&self, master: &Comp) -> bool {
        let rule = master.prop("RRULE").map(|r| r.value.to_ascii_uppercase());
        rule.is_some_and(|r| !r.contains("UNTIL=") && !r.contains("COUNT="))
            && master.prop("RDATE").is_none()
            && master.prop("EXDATE").is_none()
            && !self
                .root
                .children
                .iter()
                .any(|c| c.name == "VEVENT" && c.prop("RECURRENCE-ID").is_some())
    }

    fn find(&self, date: NaiveDate, start: Option<NaiveTime>) -> Option<Found> {
        let expanded = crate::dav::unfold_until(&self.cal, date);
        let mut best: Option<Found> = None;
        for occurrence in expanded.events {
            let comp = self.cal.component_by_id(occurrence.comp_id)?;
            if comp.component_type != ICalendarComponentType::VEvent {
                continue;
            }
            let at = local(occurrence.start);
            if at.date() != date {
                continue;
            }
            let end = match occurrence.end {
                TimeOrDelta::Time(t) => local(t),
                TimeOrDelta::Delta(d) => at + d,
            };
            let Some(own) = self.event_comp(occurrence.comp_id) else {
                continue;
            };
            let all_day = own.start_form() == Form::Date;
            let from_master = own.prop("RECURRENCE-ID").is_none();
            let master = self.master();
            let recurrence = if from_master {
                master.filter(|m| m.repeats()).map(|m| {
                    // the occurrence's own start, written as the series' start is
                    let form = m.start_form();
                    let naive = occurrence.start.naive_local();
                    let (params, value) = form.write_resolved(naive);
                    Prop {
                        name: "RECURRENCE-ID".into(),
                        params,
                        value,
                    }
                })
            } else {
                own.prop("RECURRENCE-ID").cloned()
            };
            let found = Found {
                comp: occurrence.comp_id,
                from_master,
                start: at,
                end,
                all_day,
                recurrence,
                start_form: own.start_form(),
            };
            let exact = start.is_none_or(|s| all_day || at.time() == s);
            if exact {
                return Some(found);
            }
            best.get_or_insert(found);
        }
        best
    }
}

impl std::fmt::Display for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.root.fmt(f)
    }
}

/// A moment as seen here: floating times (and dates) stay as written, others move to local time.
fn local(t: DateTime<Tz>) -> NaiveDateTime {
    if t.timezone().is_floating() {
        t.naive_local()
    } else {
        t.with_timezone(&Local).naive_local()
    }
}

/// The time zones an object names: its own `VTIMEZONE`s and the IANA names.
type Zones = TzResolver<String>;

/// How a moment is written.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Form {
    Date,
    Floating,
    Utc,
    /// In the time zone of this `TZID`.
    Zone(String),
}

impl Form {
    /// `local` (the machine's time) in this form.
    fn write(&self, local: NaiveDateTime, resolver: &Zones) -> (Vec<(String, String)>, String) {
        match self {
            Form::Date => (
                vec![("VALUE".into(), "DATE".into())],
                local.format("%Y%m%d").to_string(),
            ),
            Form::Floating => (Vec::new(), local.format("%Y%m%dT%H%M%S").to_string()),
            Form::Utc => (
                Vec::new(),
                to_utc(local).format("%Y%m%dT%H%M%SZ").to_string(),
            ),
            Form::Zone(id) => {
                // a zone not known here is taken to be the local one
                let there = resolver
                    .resolve(id)
                    .and_then(|tz| {
                        Local
                            .from_local_datetime(&local)
                            .earliest()
                            .map(|t| t.with_timezone(&tz).naive_local())
                    })
                    .unwrap_or(local);
                (
                    vec![("TZID".into(), quote(id))],
                    there.format("%Y%m%dT%H%M%S").to_string(),
                )
            }
        }
    }

    /// A moment already in this form's own time (as calcard gives an occurrence's start).
    fn write_resolved(&self, own: NaiveDateTime) -> (Vec<(String, String)>, String) {
        match self {
            Form::Date => (
                vec![("VALUE".into(), "DATE".into())],
                own.format("%Y%m%d").to_string(),
            ),
            Form::Floating => (Vec::new(), own.format("%Y%m%dT%H%M%S").to_string()),
            Form::Utc => (Vec::new(), own.format("%Y%m%dT%H%M%SZ").to_string()),
            Form::Zone(id) => (
                vec![("TZID".into(), quote(id))],
                own.format("%Y%m%dT%H%M%S").to_string(),
            ),
        }
    }
}

fn to_utc(local: NaiveDateTime) -> NaiveDateTime {
    Local
        .from_local_datetime(&local)
        .earliest()
        .map(|t| t.naive_utc())
        .unwrap_or(local)
}

/// A parameter value in quotes if it needs them.
fn quote(value: &str) -> String {
    if value.contains([':', ';', ',']) {
        format!("\"{value}\"")
    } else {
        value.to_string()
    }
}

// ---- lines --------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct Prop {
    name: String,
    params: Vec<(String, String)>,
    value: String,
}

impl Prop {
    fn new(name: &str, value: String) -> Self {
        Self {
            name: name.into(),
            params: Vec::new(),
            value,
        }
    }

    fn text(name: &str, text: &str) -> Self {
        Self::new(name, escape(text))
    }

    fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn renamed(&self, name: &str) -> Self {
        Self {
            name: name.into(),
            ..self.clone()
        }
    }

    fn parse(line: &str) -> Option<Self> {
        // the value starts at the first colon outside quotes
        let mut quoted = false;
        let mut colon = None;
        for (i, ch) in line.char_indices() {
            match ch {
                '"' => quoted = !quoted,
                ':' if !quoted => {
                    colon = Some(i);
                    break;
                }
                _ => {}
            }
        }
        let colon = colon?;
        let (head, value) = (&line[..colon], &line[colon + 1..]);
        let mut parts = split_outside_quotes(head, ';').into_iter();
        let name = parts.next()?.trim().to_ascii_uppercase();
        let params = parts
            .filter_map(|p| {
                let (k, v) = p.split_once('=')?;
                Some((k.trim().to_ascii_uppercase(), v.to_string()))
            })
            .collect();
        Some(Self {
            name,
            params,
            value: value.to_string(),
        })
    }

    fn line(&self) -> String {
        let mut s = self.name.clone();
        for (k, v) in &self.params {
            s.push(';');
            s.push_str(k);
            s.push('=');
            s.push_str(v);
        }
        s.push(':');
        s.push_str(&self.value);
        s
    }
}

fn split_outside_quotes(s: &str, sep: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut quoted = false;
    let mut from = 0;
    for (i, ch) in s.char_indices() {
        if ch == '"' {
            quoted = !quoted;
        } else if ch == sep && !quoted {
            parts.push(&s[from..i]);
            from = i + 1;
        }
    }
    parts.push(&s[from..]);
    parts
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace('\n', "\\n")
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// A component: its properties, then the components within.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Comp {
    name: String,
    props: Vec<Prop>,
    children: Vec<Comp>,
}

impl Comp {
    fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            props: Vec::new(),
            children: Vec::new(),
        }
    }

    fn parse(ics: &str) -> Option<Self> {
        let unfolded = ics
            .replace("\r\n ", "")
            .replace("\r\n\t", "")
            .replace("\n ", "")
            .replace("\n\t", "");
        let mut stack: Vec<Comp> = Vec::new();
        let mut root = None;
        for raw in unfolded.lines() {
            let line = raw.trim_end_matches('\r');
            if line.trim().is_empty() {
                continue;
            }
            let Some(prop) = Prop::parse(line) else {
                continue;
            };
            match prop.name.as_str() {
                "BEGIN" => stack.push(Comp::new(&prop.value.trim().to_ascii_uppercase())),
                "END" => {
                    let done = stack.pop()?;
                    match stack.last_mut() {
                        Some(parent) => parent.children.push(done),
                        None => {
                            root = Some(done);
                            break;
                        }
                    }
                }
                _ => stack.last_mut()?.props.push(prop),
            }
        }
        root
    }

    /// Itself and all components within: how many numbers calcard gives them.
    fn size(&self) -> u32 {
        1 + self.children.iter().map(Comp::size).sum::<u32>()
    }

    fn prop(&self, name: &str) -> Option<&Prop> {
        self.props.iter().find(|p| p.name == name)
    }

    fn props<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Prop> {
        self.props.iter().filter(move |p| p.name == name)
    }

    /// The text of a property, unescaped; empty if there is none.
    fn text(&self, name: &str) -> String {
        self.prop(name)
            .map(|p| unescape(&p.value))
            .unwrap_or_default()
    }

    /// Replaces the first property of that name (and drops the others), or adds it.
    fn set(&mut self, prop: Prop) {
        match self.props.iter().position(|p| p.name == prop.name) {
            Some(i) => {
                let name = prop.name.clone();
                self.props[i] = prop;
                let mut seen = false;
                self.props.retain(|p| {
                    if p.name != name {
                        return true;
                    }
                    let keep = !seen;
                    seen = true;
                    keep
                });
            }
            None => self.props.push(prop),
        }
    }

    fn add(&mut self, prop: Prop) {
        self.props.push(prop);
    }

    fn remove(&mut self, name: &str) {
        self.props.retain(|p| p.name != name);
    }

    fn repeats(&self) -> bool {
        self.prop("RRULE").is_some() || self.prop("RDATE").is_some()
    }

    fn start_form(&self) -> Form {
        let Some(p) = self.prop("DTSTART") else {
            return Form::Utc;
        };
        if p.param("VALUE")
            .is_some_and(|v| v.eq_ignore_ascii_case("DATE"))
            || p.value.trim().len() == 8
        {
            Form::Date
        } else if let Some(tz) = p.param("TZID") {
            Form::Zone(tz.trim_matches('"').to_string())
        } else if p.value.trim().ends_with(['Z', 'z']) {
            Form::Utc
        } else {
            Form::Floating
        }
    }

    /// The day of `DTSTART` as written (for a series in a time zone: its day there).
    fn start_date(&self) -> Option<NaiveDate> {
        let v = self.prop("DTSTART")?.value.trim().to_string();
        NaiveDate::parse_from_str(v.get(..8)?, "%Y%m%d").ok()
    }

    /// Writes the time of `draft` (local) in `form`; an all-day draft as dates, a timed one that had
    /// a date in UTC.
    fn set_time(&mut self, draft: &DraftDto, form: Form, resolver: &Zones) {
        let (Ok(first), Ok(last)) = (parse(&draft.first), parse(&draft.last)) else {
            return;
        };
        self.remove("DURATION");
        if draft.all_day {
            let start = first.and_time(NaiveTime::MIN);
            let end = (last + Days::new(1)).and_time(NaiveTime::MIN);
            let (p, v) = Form::Date.write(start, resolver);
            self.set(Prop {
                name: "DTSTART".into(),
                params: p,
                value: v,
            });
            let (p, v) = Form::Date.write(end, resolver);
            self.set(Prop {
                name: "DTEND".into(),
                params: p,
                value: v,
            });
            return;
        }
        let time = |s: &str| NaiveTime::parse_from_str(s, "%H:%M").unwrap_or(NaiveTime::MIN);
        let start = first.and_time(time(&draft.from));
        let end = last.and_time(time(&draft.until));
        let form = if form == Form::Date { Form::Utc } else { form };
        let (p, v) = form.write(start, resolver);
        self.set(Prop {
            name: "DTSTART".into(),
            params: p,
            value: v,
        });
        let (p, v) = form.write(end, resolver);
        self.set(Prop {
            name: "DTEND".into(),
            params: p,
            value: v,
        });
    }

    /// Whether a `VALARM` is a standard relative-to-start display alarm managed by Daylet.
    /// Non-display (e.g. EMAIL/AUDIO), absolute (`VALUE=DATE-TIME`), or end-relative (`RELATED=END`)
    /// alarms are left untouched when reminders are edited.
    fn is_managed_alarm(c: &Comp) -> bool {
        if c.name != "VALARM" {
            return false;
        }
        if let Some(action) = c.prop("ACTION")
            && !action.value.trim().eq_ignore_ascii_case("DISPLAY")
        {
            return false;
        }
        let Some(t) = c.prop("TRIGGER") else {
            return false;
        };
        if t.param("VALUE")
            .is_some_and(|v| v.eq_ignore_ascii_case("DATE-TIME"))
            || t.param("RELATED")
                .is_some_and(|r| r.eq_ignore_ascii_case("END"))
        {
            return false;
        }
        duration_minutes(&t.value).is_some()
    }

    /// Minutes before the start of its alarms that count from the start.
    fn reminders(&self) -> Vec<i64> {
        self.children
            .iter()
            .filter(|c| Self::is_managed_alarm(c))
            .filter_map(|a| {
                let t = a.prop("TRIGGER")?;
                duration_minutes(&t.value).map(|m| -m)
            })
            .collect()
    }

    fn set_reminders(&mut self, reminders: &[i64]) {
        self.children.retain(|c| !Self::is_managed_alarm(c));
        for &m in reminders {
            let mut alarm = Comp::new("VALARM");
            alarm.set(Prop::new("ACTION", "DISPLAY".into()));
            alarm.set(Prop::text("DESCRIPTION", &self.text("SUMMARY")));
            alarm.set(Prop::new("TRIGGER", minutes_duration(-m)));
            self.children.push(alarm);
        }
    }
}

impl std::fmt::Display for Comp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln_crlf(f, &format!("BEGIN:{}", self.name))?;
        for p in &self.props {
            writeln_crlf(f, &p.line())?;
        }
        for c in &self.children {
            c.fmt(f)?;
        }
        writeln_crlf(f, &format!("END:{}", self.name))
    }
}

/// One content line, folded after 75 octets.
fn writeln_crlf(f: &mut std::fmt::Formatter<'_>, line: &str) -> std::fmt::Result {
    let mut width = 0;
    for ch in line.chars() {
        let n = ch.len_utf8();
        if width + n > 75 {
            f.write_str("\r\n ")?;
            width = 1;
        }
        write!(f, "{ch}")?;
        width += n;
    }
    f.write_str("\r\n")
}

/// `-PT15M`, `-P1DT9H`, `PT0S`, `-P1W` as minutes (negative before).
fn duration_minutes(value: &str) -> Option<i64> {
    let v = value.trim();
    let (sign, rest) = match v.strip_prefix('-') {
        Some(r) => (-1, r),
        None => (1, v.strip_prefix('+').unwrap_or(v)),
    };
    let rest = rest.strip_prefix('P')?;
    let (date, time) = rest.split_once('T').unwrap_or((rest, ""));
    let mut minutes = 0i64;
    let mut number = String::new();
    for ch in date.chars() {
        if ch.is_ascii_digit() {
            number.push(ch);
        } else {
            let n: i64 = number.parse().ok()?;
            number.clear();
            minutes += match ch {
                'W' => n * 7 * 1440,
                'D' => n * 1440,
                _ => return None,
            };
        }
    }
    for ch in time.chars() {
        if ch.is_ascii_digit() {
            number.push(ch);
        } else {
            let n: i64 = number.parse().ok()?;
            number.clear();
            minutes += match ch {
                'H' => n * 60,
                'M' => n,
                'S' => n / 60,
                _ => return None,
            };
        }
    }
    Some(sign * minutes)
}

/// Minutes as a duration: `-PT15M`, `-P1DT9H`, `PT0S`.
fn minutes_duration(minutes: i64) -> String {
    let sign = if minutes < 0 { "-" } else { "" };
    let m = minutes.abs();
    let (days, rest) = (m / 1440, m % 1440);
    let (hours, mins) = (rest / 60, rest % 60);
    let mut s = format!("{sign}P");
    if days > 0 {
        s.push_str(&format!("{days}D"));
    }
    if rest > 0 || days == 0 {
        s.push('T');
        if hours > 0 {
            s.push_str(&format!("{hours}H"));
        }
        if mins > 0 {
            s.push_str(&format!("{mins}M"));
        }
        if rest == 0 {
            s.push_str("0S");
        }
    }
    s
}

#[cfg(test)]
mod tests;
