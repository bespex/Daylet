//! Reminders of appointments (`benachrichtigungen.md`): what the app shows now and when it has to
//! look again. The rules are in `daylet_core::notify`; here they meet the stored settings and what
//! this device has already shown (kept on the device, never synced).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use daylet_core::{
    Daily, DayRule, Notice, NoticeDay, NoticeLog, NotifySettings, OpenPreparation, Origin, notices,
    plan,
};
use daylet_store::{Record, Settings};
use serde::{Deserialize, Serialize};

use crate::{Data, Events, SlotDto, State, hhmm};

const LOG: &str = "notify.log";
const OFF: &str = "notify.off";
/// The user has switched reminders on this device on or off once.
const CHOSEN: &str = "notify.chosen";
/// The question after connecting was answered.
const ASKED: &str = "notify.asked";
const TIME: &str = "%Y-%m-%dT%H:%M:%S";

#[derive(Serialize, Deserialize, Default)]
struct StoredLog {
    checked: Option<NaiveDateTime>,
    #[serde(default)]
    shown: BTreeSet<String>,
    #[serde(default)]
    snoozed: BTreeMap<String, NaiveDateTime>,
}

impl State {
    fn notify_on(&self) -> Result<bool, String> {
        match &self.store {
            Some(s) if self.events != Events::Example => Ok(s.meta(OFF)?.is_none()),
            _ => Ok(false),
        }
    }

    fn notice_log(&self) -> Result<NoticeLog, String> {
        let stored = match &self.store {
            Some(s) => s.meta(LOG)?,
            None => None,
        };
        // an unreadable log starts anew: nothing old is announced then
        let l: StoredLog = stored
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Ok(NoticeLog {
            checked: l.checked,
            shown: l.shown,
            snoozed: l.snoozed,
        })
    }

    fn save_notice_log(&self, log: NoticeLog) -> Result<(), String> {
        let json = serde_json::to_string(&StoredLog {
            checked: log.checked,
            shown: log.shown,
            snoozed: log.snoozed,
        })
        .map_err(|e| e.to_string())?;
        match &self.store {
            Some(s) => Ok(s.set_meta(LOG, &json)?),
            None => Ok(()),
        }
    }

    fn notices(&self, now: NaiveDateTime) -> Vec<Notice> {
        notices(
            now,
            &self.occurrences,
            &self.preparations,
            &self.source.details(),
            &self.settings.notify,
        )
    }
}

impl Data {
    /// The messages of the moment and when to look again; empty while reminders are off. Once they
    /// are shown, [`Data::notified`] says so.
    pub fn notifications(&self, now: NaiveDateTime) -> Result<NotificationsDto, String> {
        let st = self.state();
        let p = if st.notify_on()? {
            plan(now, st.notices(now), &st.notice_log()?)
        } else {
            daylet_core::Plan::default()
        };
        Ok(NotificationsDto {
            now: now.format(TIME).to_string(),
            next: p.next.map(|t| t.format(TIME).to_string()),
            notices: p
                .current
                .iter()
                .map(|(n, fresh)| NoticeDto::of(n, *fresh))
                .collect(),
        })
    }

    /// The messages `ids` of the plan made at `seen` are dealt with; `failed` could not be shown and
    /// come again.
    pub fn notified(&self, seen: &str, ids: &[String], failed: &[String]) -> Result<(), String> {
        let seen = NaiveDateTime::parse_from_str(seen, TIME).map_err(|e| e.to_string())?;
        let st = self.state();
        let mut log = st.notice_log()?;
        log.mark(seen, ids, failed, &st.notices(seen));
        st.save_notice_log(log)
    }

    /// *Später*. A message that no longer exists is ignored.
    pub fn snooze(&self, id: &str, now: NaiveDateTime) -> Result<(), String> {
        let st = self.state();
        let Some(notice) = st.notices(now).into_iter().find(|n| n.id == id) else {
            return Ok(());
        };
        let mut log = st.notice_log()?;
        log.snooze(now, &notice);
        st.save_notice_log(log)
    }

    /// *Erledigt* on a message: done, however often it is pressed.
    pub fn finish(&self, id: &str) -> Result<(), String> {
        self.preparation(id, |p| p.done = true)
    }

    /// *Morgen* on a message: resolved for the day after `today`.
    pub fn put_off(&self, id: &str, today: NaiveDate) -> Result<(), String> {
        self.preparation(id, |p| p.intended = today.succ_opt())
    }

    /// Reminders on this device on or off. Switched on, only what comes from now on is announced.
    pub fn notify_on_device(&self, on: bool) -> Result<(), String> {
        let st = self.state();
        let Some(store) = &st.store else {
            return Err("without stored data there are no reminders".into());
        };
        store.set_meta(CHOSEN, "1")?;
        if on {
            st.save_notice_log(NoticeLog::default())?;
            store.delete_meta(OFF)?;
        } else {
            store.set_meta(OFF, "1")?;
        }
        Ok(())
    }

    /// Reminders stay off on this device until they are switched on (the desktop,
    /// `benachrichtigungen.md` §8); once chosen, the choice stays.
    pub fn notify_off_until_chosen(&self) -> Result<(), String> {
        let st = self.state();
        let Some(store) = &st.store else {
            return Ok(());
        };
        if store.meta(CHOSEN)?.is_none() {
            store.set_meta(OFF, "1")?;
        }
        Ok(())
    }

    /// Whether to ask once if this device should remind: neither answered nor chosen so far.
    pub fn may_ask_to_remind(&self) -> Result<bool, String> {
        let st = self.state();
        match &st.store {
            Some(s) if st.events != Events::Example => {
                Ok(s.meta(CHOSEN)?.is_none() && s.meta(ASKED)?.is_none())
            }
            _ => Ok(false),
        }
    }

    /// The question was answered, whatever the answer.
    pub fn asked_to_remind(&self) -> Result<(), String> {
        match &self.state().store {
            Some(s) => Ok(s.set_meta(ASKED, "1")?),
            None => Ok(()),
        }
    }

    pub fn notify_settings(&self) -> Result<NotifyDto, String> {
        let st = self.state();
        let n = &st.settings.notify;
        Ok(NotifyDto {
            enabled: st.notify_on()?,
            timed: n.timed,
            all_day: DayRuleDto::of(n.all_day),
            birthday: DayRuleDto::of(n.birthday),
            open: DailyDto {
                on: n.open.on,
                at: hhmm(n.open.at),
            },
        })
    }

    /// Change the general reminders (shared by both devices); `enabled` is not looked at.
    pub fn set_notify_settings(&self, new: &NotifyDto) -> Result<(), String> {
        let mut st = self.state();
        let settings = Settings {
            notify: NotifySettings {
                timed: new.timed,
                all_day: new.all_day.rule()?,
                birthday: new.birthday.rule()?,
                open: Daily {
                    on: new.open.on,
                    at: time(&new.open.at)?,
                },
            },
            ..st.settings.clone()
        };
        st.save(Record::Settings(settings.clone()))?;
        st.settings = settings;
        Ok(())
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationsDto {
    /// The moment this was worked out, for [`Data::notified`].
    pub now: String,
    /// Look again then (`YYYY-MM-DDTHH:MM:SS`, local time).
    pub next: Option<String>,
    /// Whatever stands on the device and is not in here must go.
    pub notices: Vec<NoticeDto>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoticeDto {
    pub id: String,
    /// One message per occurrence stands on the device: this names it.
    pub tag: String,
    /// New: to be announced. Else only to be kept up to date if it still stands there.
    pub fresh: bool,
    /// The message in the evening about all that is open; then there is no event: `uid` and `title`
    /// are empty, `date` is its day.
    pub evening: bool,
    pub uid: String,
    pub date: String,
    pub title: String,
    pub slot: Option<SlotDto>,
    pub birthday: bool,
    pub place: String,
    /// Preparations still open.
    pub open: Vec<OpenDto>,
    pub until: String,
}

/// A preparation a message names.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenDto {
    pub id: String,
    pub title: String,
    pub event: String,
    pub date: String,
    /// *Morgen* is still before the event.
    pub may_wait: bool,
}

impl OpenDto {
    fn of(p: &OpenPreparation) -> Self {
        Self {
            id: p.id.clone(),
            title: p.title.clone(),
            event: p.event.clone(),
            date: p.day.to_string(),
            may_wait: p.may_wait,
        }
    }
}

impl NoticeDto {
    fn of(n: &Notice, fresh: bool) -> Self {
        let o = n.occurrence.as_ref();
        Self {
            id: n.id.clone(),
            tag: n.tag.clone(),
            fresh,
            evening: o.is_none(),
            uid: o.map(|o| o.key.uid.clone()).unwrap_or_default(),
            date: o.map_or(n.at.date(), |o| o.day()).to_string(),
            title: o.map(|o| o.title.clone()).unwrap_or_default(),
            slot: o.and_then(|o| SlotDto::of(o.when)),
            birthday: o.is_some_and(|o| o.origin == Origin::Contacts),
            place: n.place.clone(),
            open: n.open.iter().map(OpenDto::of).collect(),
            until: n.until.format(TIME).to_string(),
        }
    }
}

/// *Einstellungen → Benachrichtigungen*.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NotifyDto {
    /// On this device.
    #[serde(default)]
    pub enabled: bool,
    /// Minutes before an event with a time, `null` for none.
    pub timed: Option<u32>,
    pub all_day: DayRuleDto,
    pub birthday: DayRuleDto,
    pub open: DailyDto,
}

/// A message once a day.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DailyDto {
    pub on: bool,
    /// `HH:MM`
    pub at: String,
}

fn time(at: &str) -> Result<NaiveTime, String> {
    NaiveTime::parse_from_str(at, "%H:%M").map_err(|e| format!("{at}: {e}"))
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DayRuleDto {
    pub on: DayRuleOn,
    /// `HH:MM`
    pub at: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum DayRuleOn {
    Eve,
    Day,
    Never,
}

impl DayRuleDto {
    fn of(r: DayRule) -> Self {
        Self {
            on: match r.on {
                Some(NoticeDay::Eve) => DayRuleOn::Eve,
                Some(NoticeDay::SameDay) => DayRuleOn::Day,
                None => DayRuleOn::Never,
            },
            at: hhmm(r.at),
        }
    }

    fn rule(&self) -> Result<DayRule, String> {
        Ok(DayRule {
            on: match self.on {
                DayRuleOn::Eve => Some(NoticeDay::Eve),
                DayRuleOn::Day => Some(NoticeDay::SameDay),
                DayRuleOn::Never => None,
            },
            at: time(&self.at)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use daylet_store::Store;

    fn at(h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 18)
            .unwrap()
            .and_hms_opt(h, m, 0)
            .unwrap()
    }

    fn phone() -> Data {
        let data =
            Data::with_store(Store::in_memory().unwrap(), at(0, 0).date(), Events::Phone).unwrap();
        data.set_phone(
            r#"{"from": "2026-12-14", "to": "2027-01-31",
              "calendars": [{"address": "a", "name": "Privat"}, {"address": "b", "name": "Arbeit"}],
              "events": [
                {"uid": "arzt", "calendar": "a", "title": "Zahnarzt", "date": "2026-12-18",
                 "start": "14:30", "end": "15:30", "place": "Marktplatz 1", "reminders": [30]},
                {"uid": "sync", "calendar": "b", "title": "Sync", "date": "2026-12-18",
                 "start": "14:15", "end": "15:00"}
              ]}"#,
        )
        .unwrap();
        data
    }

    #[test]
    fn a_reminder_from_the_phone_to_the_notification() {
        let data = phone();
        let first = data.notifications(at(8, 0)).unwrap();
        assert!(first.notices.is_empty());
        assert_eq!(first.next.as_deref(), Some("2026-12-18T14:00:00"));
        data.notified(&first.now, &[], &[]).unwrap();

        let due = data.notifications(at(14, 0)).unwrap();
        let json = serde_json::to_value(&due).unwrap();
        let both: Vec<_> = due.notices.iter().map(|n| n.title.as_str()).collect();
        assert_eq!(both, ["Zahnarzt", "Sync"]);
        assert_eq!(json["notices"][0]["place"], "Marktplatz 1");
        assert_eq!(json["notices"][0]["slot"]["start"], "14:30");
        assert_eq!(json["notices"][0]["until"], "2026-12-18T15:30:00");
        assert_eq!(json["notices"][0]["fresh"], true);
        let ids: Vec<String> = due.notices.iter().map(|n| n.id.clone()).collect();
        data.notified(&due.now, &ids, &[]).unwrap();
        assert!(
            data.notifications(at(14, 1))
                .unwrap()
                .notices
                .iter()
                .all(|n| !n.fresh)
        );

        data.snooze(&ids[0], at(14, 1)).unwrap();
        let later = data.notifications(at(14, 1)).unwrap();
        assert_eq!(later.notices.len(), 1);
        assert_eq!(later.next.as_deref(), Some("2026-12-18T14:11:00"));
        // a calendar that no longer counts is quiet
        data.choose_calendar("b", false).unwrap();
        assert!(data.notifications(at(14, 1)).unwrap().notices.is_empty());
    }

    #[test]
    fn the_evening_message_and_its_buttons() {
        use daylet_core::{Lead, OccurrenceKey};
        let data = phone();
        data.set_phone(
            r#"{"from": "2026-12-14", "to": "2027-01-31",
              "calendars": [{"address": "a", "name": "Privat"}],
              "events": [
                {"uid": "reise", "calendar": "a", "title": "Reise", "date": "2026-12-21",
                 "start": "08:00", "end": "09:00"}
              ]}"#,
        )
        .unwrap();
        let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        let trip = OccurrenceKey::new("reise", day(21));
        data.add_preparation_with(&trip, "Koffer", Lead::DayBefore)
            .unwrap();
        let id = data.state().preparations[0].id.clone();
        data.preparation(&id, |p| p.intended = Some(day(18)))
            .unwrap();
        data.notified("2026-12-18T08:00:00", &[], &[]).unwrap();

        let n = data.notifications(at(18, 0)).unwrap().notices;
        assert!(n[0].evening && n[0].fresh && n[0].open[0].may_wait);
        assert_eq!(
            (n[0].date.as_str(), n[0].open[0].id.as_str()),
            ("2026-12-18", id.as_str())
        );
        data.put_off(&id, day(18)).unwrap();
        let later = data.notifications(at(18, 1)).unwrap();
        assert!(later.notices.is_empty());
        assert_eq!(later.next.as_deref(), Some("2026-12-19T18:00:00"));
        data.finish(&id).unwrap();
        data.finish(&id).unwrap();
        assert!(data.state().preparations[0].done);
        assert!(data.notifications(at(18, 1)).unwrap().next.as_deref() > Some("2026-12-20"));
    }

    #[test]
    fn the_desktop_is_quiet_until_switched_on() {
        let data = phone();
        data.notify_off_until_chosen().unwrap();
        assert!(data.may_ask_to_remind().unwrap());
        assert!(!data.notify_settings().unwrap().enabled);
        assert!(data.notifications(at(14, 0)).unwrap().notices.is_empty());
        data.notify_on_device(true).unwrap();
        assert!(!data.may_ask_to_remind().unwrap());
        // the next start leaves the choice as it is
        data.notify_off_until_chosen().unwrap();
        assert!(data.notify_settings().unwrap().enabled);
    }

    #[test]
    fn the_question_comes_once_and_a_no_changes_nothing() {
        let data = phone();
        data.notify_off_until_chosen().unwrap();
        data.asked_to_remind().unwrap();
        assert!(!data.may_ask_to_remind().unwrap());
        assert!(!data.notify_settings().unwrap().enabled);
        assert!(!Data::example(at(0, 0).date()).may_ask_to_remind().unwrap());
    }

    #[test]
    fn a_device_value_is_kept_and_forgotten() {
        let data = phone();
        assert_eq!(data.device_value("toggle_key").unwrap(), None);
        data.set_device_value("toggle_key", Some("Ctrl+Alt+KeyD"))
            .unwrap();
        assert_eq!(
            data.device_value("toggle_key").unwrap().as_deref(),
            Some("Ctrl+Alt+KeyD")
        );
        data.set_device_value("toggle_key", None).unwrap();
        assert_eq!(data.device_value("toggle_key").unwrap(), None);
    }

    #[test]
    fn off_and_on_again_announces_nothing_old() {
        let data = phone();
        data.notified("2026-12-18T08:00:00", &[], &[]).unwrap();
        data.notify_on_device(false).unwrap();
        let off = data.notifications(at(14, 0)).unwrap();
        assert!(off.notices.is_empty() && off.next.is_none());
        assert!(!data.notify_settings().unwrap().enabled);
        data.notify_on_device(true).unwrap();
        let on = data.notifications(at(14, 5)).unwrap();
        assert!(on.notices.iter().all(|n| !n.fresh));
    }

    #[test]
    fn the_settings_are_kept_and_apply() {
        let data = phone();
        let mut s = data.notify_settings().unwrap();
        assert_eq!(s.timed, Some(15));
        assert_eq!(s.all_day.at, "18:00");
        s.timed = Some(60);
        s.birthday.on = DayRuleOn::Never;
        data.set_notify_settings(&s).unwrap();
        assert_eq!(data.notify_settings().unwrap(), s);
        // „Sync“ has no reminder of its own: now an hour before
        assert_eq!(
            data.notifications(at(8, 0)).unwrap().next.as_deref(),
            Some("2026-12-18T13:15:00")
        );
        s.all_day.at = "abends".into();
        assert!(data.set_notify_settings(&s).is_err());
    }

    #[test]
    fn the_example_sends_nothing() {
        let data = Data::example(at(0, 0).date());
        assert!(data.notifications(at(9, 50)).unwrap().notices.is_empty());
    }
}
