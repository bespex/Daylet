//! The desktop's events as calendar objects on the server: what one of them holds for the sheet,
//! the calendars a new event can go into, and an object changed by Daylet taken in at once, before
//! the account is read again. Writing them is the desktop's ([`crate::ics`] makes the content).

use chrono::{NaiveDate, NaiveTime};
use serde::Serialize;

use crate::Data;
use crate::dav::events_from_ics;
use crate::ics::{self, EventDto};
use crate::source::CalendarObject;

/// A calendar that takes a new event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetDto {
    pub address: String,
    pub name: String,
    /// ARGB as Android gives it.
    pub color: Option<i64>,
}

impl Data {
    /// The object an event of `calendar` with `uid` is kept in.
    pub fn object(&self, calendar: &str, uid: &str) -> Option<CalendarObject> {
        self.state()
            .source
            .objects
            .iter()
            .find(|o| o.calendar == calendar && o.uid == uid)
            .cloned()
    }

    /// The occurrence on `date` (at `start`) as the sheet shows it; `me` is the account's user.
    pub fn event(
        &self,
        calendar: &str,
        uid: &str,
        date: NaiveDate,
        start: Option<NaiveTime>,
        me: &str,
    ) -> Option<EventDto> {
        let object = self.object(calendar, uid)?;
        let mut e = ics::event(&object.body, date, start, me)?;
        e.calendar = calendar.to_string();
        e.writable = !self.state().source.read_only.iter().any(|a| a == calendar);
        Some(e)
    }

    /// The calendars that count and take changes, as the source lists them.
    pub fn targets(&self) -> Vec<TargetDto> {
        let st = self.state();
        let chosen = &st.settings.calendars;
        st.source
            .calendars
            .iter()
            .filter(|c| chosen.is_empty() || chosen.contains(&c.address))
            .filter(|c| !st.source.read_only.contains(&c.address))
            .map(|c| TargetDto {
                address: c.address.clone(),
                name: c.name.clone(),
                color: c.color,
            })
            .collect()
    }

    /// Daylet wrote (or deleted, `None`) the object of `calendar` with `uid`: its events change here at
    /// once, until the next read brings the server's view.
    pub fn take_object(&self, calendar: &str, uid: &str, object: Option<CalendarObject>) {
        let mut st = self.state();
        let source = &mut st.source;
        source
            .objects
            .retain(|o| !(o.calendar == calendar && o.uid == uid));
        source
            .events
            .retain(|e| !(e.calendar == calendar && e.uid == uid));
        if let Some(o) = object {
            if let (Some(from), Some(to)) = (source.from, source.to) {
                let me = String::new();
                source
                    .events
                    .extend(events_from_ics(&o.body, calendar, from, to, &me));
            }
            source.objects.push(o);
        }
        st.unfold();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Events;
    use crate::source::{SourceCalendar, SourceData};
    use chrono::Local;
    use daylet_store::Store;

    fn d(m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, day).unwrap()
    }

    const BODY: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:dentist\r\n\
        DTSTAMP:20261201T000000Z\r\nSUMMARY:Zahnarzt\r\nDTSTART:20261216T143000\r\nDTEND:20261216T153000\r\n\
        END:VEVENT\r\nEND:VCALENDAR\r\n";

    fn data() -> Data {
        let data =
            Data::with_store(Store::in_memory().unwrap(), d(12, 16), Events::Server).unwrap();
        let mut source = SourceData {
            from: Some(d(12, 1)),
            to: Some(d(12, 31)),
            ..SourceData::default()
        };
        for (address, name) in [("/cal/home/", "Privat"), ("/cal/shared/", "Geteilt")] {
            source.calendars.push(SourceCalendar {
                address: address.into(),
                name: name.into(),
                account: String::new(),
                color: None,
            });
        }
        source.read_only.push("/cal/shared/".into());
        source.events = events_from_ics(BODY, "/cal/home/", d(12, 1), d(12, 31), "");
        source.objects.push(CalendarObject {
            calendar: "/cal/home/".into(),
            url: "https://dav/cal/home/dentist.ics".into(),
            etag: Some("\"1\"".into()),
            body: BODY.into(),
            uid: "dentist".into(),
        });
        data.connect(source, d(12, 16)).unwrap();
        data
    }

    #[test]
    fn an_event_of_the_server_comes_with_what_may_be_done() {
        let data = data();
        let e = data
            .event("/cal/home/", "dentist", d(12, 16), None, "")
            .unwrap();
        assert!(e.writable);
        assert_eq!(e.calendar, "/cal/home/");
        assert_eq!(e.content.title, "Zahnarzt");
        assert_eq!(
            data.targets()
                .iter()
                .map(|t| t.name.as_str())
                .collect::<Vec<_>>(),
            ["Privat"]
        );
    }

    #[test]
    fn a_written_object_shows_at_once() {
        let data = data();
        let now = Local::now().naive_local();
        let mut content = data
            .event("/cal/home/", "dentist", d(12, 16), None, "")
            .unwrap()
            .content;
        content.time.first = "2026-12-18".into();
        content.time.last = "2026-12-18".into();
        let body = ics::save(BODY, d(12, 16), None, &content, false, chrono::Utc::now()).unwrap();
        let mut object = data.object("/cal/home/", "dentist").unwrap();
        object.body = body;
        data.take_object("/cal/home/", "dentist", Some(object));
        assert!(data.day(d(12, 16), now).agenda.is_empty());
        assert_eq!(data.day(d(12, 18), now).agenda[0].title, "Zahnarzt");
        data.take_object("/cal/home/", "dentist", None);
        assert!(data.day(d(12, 18), now).agenda.is_empty());
        assert!(
            data.event("/cal/home/", "dentist", d(12, 18), None, "")
                .is_none()
        );
    }
}
