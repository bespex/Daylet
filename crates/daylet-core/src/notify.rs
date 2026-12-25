//! When Daylet reminds of an appointment (`benachrichtigungen.md`): the reminders set at the event
//! itself, else the general ones. And of what is still to be done today: one message in the evening.
//! Pure rules without a clock; the app sets the alarm and shows what [`plan`] gives it.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta};

use crate::schedule::due_day;
use crate::{Occurrence, OccurrenceKey, Origin, Preparation, When};

/// On which day a message about an all-day event comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeDay {
    Eve,
    SameDay,
}

/// The general rule for all-day events or birthdays; `on: None` sends nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayRule {
    pub on: Option<NoticeDay>,
    pub at: NaiveTime,
}

/// A message once a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Daily {
    pub on: bool,
    pub at: NaiveTime,
}

/// The general reminders, shared by both devices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifySettings {
    /// Minutes before an event with a time; `None` sends nothing.
    pub timed: Option<u32>,
    pub all_day: DayRule,
    pub birthday: DayRule,
    /// The preparations still open under *Heute*, in one message.
    pub open: Daily,
}

impl Default for NotifySettings {
    fn default() -> Self {
        let at = |h| NaiveTime::from_hms_opt(h, 0, 0).unwrap_or_default();
        Self {
            timed: Some(15),
            all_day: DayRule {
                on: Some(NoticeDay::Eve),
                at: at(18),
            },
            birthday: DayRule {
                on: Some(NoticeDay::SameDay),
                at: at(9),
            },
            open: Daily {
                on: true,
                at: at(18),
            },
        }
    }
}

/// What the calendar knows about an occurrence beyond its title and time.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Details {
    /// One of a series.
    pub series: bool,
    /// Its own reminders in minutes before the start (all-day: before the midnight it begins with).
    /// Empty: the general rule applies.
    pub reminders: Vec<i64>,
    pub place: String,
    /// The user has declined the invitation: no reminder.
    pub declined: bool,
}

/// The details by occurrence; the time is part of the key, a series may come twice a day.
pub type DetailsMap = BTreeMap<(OccurrenceKey, When), Details>;

/// A preparation still open, as a message names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenPreparation {
    pub id: String,
    pub title: String,
    /// The event it is for, and its day.
    pub event: String,
    pub day: NaiveDate,
    /// Tomorrow is still before the event: it can be put off.
    pub may_wait: bool,
}

/// One message: about which event, from when until when it is of use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The same as long as event and time of the message stay the same.
    pub id: String,
    /// The same for all messages about one occurrence: a later one replaces an earlier one.
    pub tag: String,
    /// `None`: the message in the evening, about all that is open.
    pub occurrence: Option<Occurrence>,
    pub at: NaiveDateTime,
    pub until: NaiveDateTime,
    pub place: String,
    /// The preparations still open.
    pub open: Vec<OpenPreparation>,
}

impl Notice {
    fn start(&self) -> NaiveDateTime {
        self.occurrence.as_ref().map_or(self.at, start)
    }
}

fn midnight(day: NaiveDate) -> NaiveDateTime {
    day.and_time(NaiveTime::MIN)
}

fn start(o: &Occurrence) -> NaiveDateTime {
    match o.when {
        When::AllDay => midnight(o.day()),
        When::Timed { start, .. } => o.day().and_time(start),
    }
}

/// When a message about `o` is of no more use: at its end, for events without a length a little later.
fn end(o: &Occurrence) -> Option<NaiveDateTime> {
    match o.when {
        When::AllDay => o.day().checked_add_days(Days::new(1)).map(midnight),
        When::Timed { start, end } => o
            .day()
            .and_time(start)
            .checked_add_signed(TimeDelta::minutes(15))
            .map(|least| least.max(o.day().and_time(end))),
    }
}

fn times(o: &Occurrence, own: &[i64], settings: &NotifySettings) -> Vec<NaiveDateTime> {
    let before = |m: i64| start(o).checked_sub_signed(TimeDelta::try_minutes(m)?);
    if !own.is_empty() {
        return own.iter().filter_map(|&m| before(m)).collect();
    }
    let rule = match (o.when, &o.origin) {
        (When::Timed { .. }, _) => {
            return settings
                .timed
                .and_then(|m| before(m.into()))
                .into_iter()
                .collect();
        }
        (When::AllDay, Origin::Contacts) => settings.birthday,
        (When::AllDay, Origin::Calendar(_)) => settings.all_day,
    };
    let day = match rule.on {
        Some(NoticeDay::Eve) => o.day().checked_sub_days(Days::new(1)),
        Some(NoticeDay::SameDay) => Some(o.day()),
        None => None,
    };
    day.map(|d| d.and_time(rule.at)).into_iter().collect()
}

fn open_of(p: &Preparation, o: &Occurrence, today: NaiveDate) -> OpenPreparation {
    let tomorrow = today.checked_add_days(Days::new(1));
    OpenPreparation {
        id: p.id.clone(),
        title: p.title.clone(),
        event: o.title.clone(),
        day: o.day(),
        may_wait: tomorrow.is_some_and(|t| start(o) > midnight(t)),
    }
}

/// The message in the evening of `day`: what stands open under *Heute*. Left out is what a message
/// about the event itself says: all for an event of the day, and for a later one if its message
/// comes the same evening. `None` if nothing is left.
fn evening(
    day: NaiveDate,
    occurrences: &[Occurrence],
    preparations: &[Preparation],
    details: &DetailsMap,
    settings: &NotifySettings,
) -> Option<Notice> {
    let at = day.and_time(settings.open.at);
    let said = |o: &Occurrence| {
        let own = details
            .get(&(o.key.clone(), o.when))
            .map_or(&[][..], |d| &d.reminders);
        let times = times(o, own, settings);
        if o.day() == day {
            !times.is_empty() || end(o).is_none_or(|e| e <= at)
        } else {
            times.iter().any(|t| t.date() == day && *t >= at)
        }
    };
    let declined = |o: &Occurrence| {
        details
            .get(&(o.key.clone(), o.when))
            .is_some_and(|d| d.declined)
    };
    let mut open: Vec<(&Occurrence, OpenPreparation)> = preparations
        .iter()
        .filter(|p| !p.done)
        .filter_map(|p| {
            let o = occurrences
                .iter()
                .find(|o| o.key == p.occurrence && !o.paused && !declined(o))?;
            (o.day() >= day && due_day(p, o.day(), day) == day && !said(o))
                .then(|| (o, open_of(p, o, day)))
        })
        .collect();
    open.sort_by(|(a, _), (b, _)| a.sort_key().cmp(&b.sort_key()));
    (!open.is_empty()).then(|| Notice {
        id: format!("open@{}", at.format("%Y-%m-%dT%H:%M")),
        tag: "open".into(),
        occurrence: None,
        at,
        until: day.checked_add_days(Days::new(1)).map_or(at, midnight),
        place: String::new(),
        open: open.into_iter().map(|(_, p)| p).collect(),
    })
}

/// All messages about `occurrences` that are not over at `now`, earliest first. The same event in
/// two calendars gives one. The message in the evening is there for today and tomorrow: the app looks
/// again within a day.
pub fn notices(
    now: NaiveDateTime,
    occurrences: &[Occurrence],
    preparations: &[Preparation],
    details: &DetailsMap,
    settings: &NotifySettings,
) -> Vec<Notice> {
    let none = Details::default();
    let mut all: BTreeMap<String, Notice> = BTreeMap::new();
    for o in occurrences.iter().filter(|o| !o.paused) {
        let Some(until) = end(o).filter(|&until| until > now) else {
            continue;
        };
        let d = details.get(&(o.key.clone(), o.when)).unwrap_or(&none);
        if d.declined {
            continue;
        }
        let tag = match o.when {
            When::AllDay => format!("{}@{}", o.key.uid, o.day()),
            When::Timed { start, .. } => {
                format!("{}@{}T{}", o.key.uid, o.day(), start.format("%H:%M"))
            }
        };
        for at in times(o, &d.reminders, settings) {
            if at >= until {
                continue;
            }
            let id = format!("{tag}#{}", at.format("%Y-%m-%dT%H:%M"));
            all.entry(id.clone()).or_insert_with(|| Notice {
                id,
                tag: tag.clone(),
                occurrence: Some(o.clone()),
                at,
                until,
                place: d.place.trim().to_string(),
                open: preparations
                    .iter()
                    .filter(|p| p.occurrence == o.key && !p.done)
                    .map(|p| open_of(p, o, now.date()))
                    .collect(),
            });
        }
    }
    let mut all: Vec<Notice> = all.into_values().collect();
    if settings.open.on {
        let tomorrow = now.date().checked_add_days(Days::new(1));
        all.extend(
            [Some(now.date()), tomorrow]
                .into_iter()
                .flatten()
                .filter_map(|d| evening(d, occurrences, preparations, details, settings)),
        );
    }
    all.sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
    all
}

/// What this device has already shown or put off.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NoticeLog {
    /// When the device last looked; `None` before the first time, then nothing old is announced.
    pub checked: Option<NaiveDateTime>,
    pub shown: BTreeSet<String>,
    pub snoozed: BTreeMap<String, NaiveDateTime>,
}

/// The messages of the moment and when to look again.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// One per occurrence. `true`: new, to be announced; `false`: announced before, it may still
    /// stand there. Whatever stands there and is not in this list must go.
    pub current: Vec<(Notice, bool)>,
    pub next: Option<NaiveDateTime>,
}

/// Sorts `notices` into now and later.
///
/// What fell due while the device was off is announced as long as the event is not over. A message
/// whose time had passed before the event was known (entered or moved at short notice) still comes
/// if the event has not begun.
pub fn plan(now: NaiveDateTime, notices: Vec<Notice>, log: &NoticeLog) -> Plan {
    let mut plan = Plan::default();
    let mut latest: BTreeMap<String, Notice> = BTreeMap::new();
    let mut later = |at: NaiveDateTime| {
        plan.next = Some(plan.next.map_or(at, |n: NaiveDateTime| n.min(at)));
    };
    for n in notices {
        if n.at > now {
            later(n.at);
        } else if n.until > now {
            // sorted by time: the last one wins
            latest.insert(n.tag.clone(), n);
        }
    }
    for n in latest.into_values() {
        let fresh = match log.snoozed.get(&n.id) {
            Some(&at) if at > now => {
                later(at);
                continue;
            }
            Some(_) => true,
            None => {
                !log.shown.contains(&n.id)
                    && log.checked.is_some_and(|c| n.at > c || n.start() > now)
            }
        };
        plan.current.push((n, fresh));
    }
    plan
}

impl NoticeLog {
    /// The messages `current` are dealt with as of `now`; forgets what is over (not in `known`).
    /// `failed` could not be shown: they stay new for the next look.
    pub fn mark(
        &mut self,
        now: NaiveDateTime,
        current: &[String],
        failed: &[String],
        known: &[Notice],
    ) {
        self.shown.extend(current.iter().cloned());
        self.shown.retain(|id| known.iter().any(|n| &n.id == id));
        self.snoozed.retain(|id, at| {
            (*at > now || failed.contains(id)) && known.iter().any(|n| &n.id == id)
        });
        // what fell due since the last look without a failure is still to be announced
        if failed.is_empty() {
            self.checked = Some(now);
        }
    }

    /// *Später*: again in ten minutes, but not after the start if that is near; all-day in an hour.
    pub fn snooze(&mut self, now: NaiveDateTime, notice: &Notice) {
        let wait = match notice.occurrence.as_ref().map(|o| o.when) {
            None | Some(When::AllDay) => TimeDelta::hours(1),
            Some(When::Timed { .. }) => TimeDelta::minutes(10),
        };
        let mut at = now + wait;
        let start = notice.start();
        if start < at && start >= now + TimeDelta::minutes(3) {
            at = start;
        }
        self.snoozed.insert(notice.id.clone(), at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Lead;

    fn at(day: u32, h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, day)
            .unwrap()
            .and_hms_opt(h, m, 0)
            .unwrap()
    }

    fn timed(uid: &str, day: u32, from: (u32, u32), to: (u32, u32)) -> Occurrence {
        Occurrence {
            key: OccurrenceKey::new(uid, at(day, 0, 0).date()),
            title: uid.into(),
            when: When::Timed {
                start: at(day, from.0, from.1).time(),
                end: at(day, to.0, to.1).time(),
            },
            origin: Origin::Calendar("c".into()),
            ends: None,
            absence: Default::default(),
            paused: false,
        }
    }

    fn all_day(uid: &str, day: u32, origin: Origin) -> Occurrence {
        Occurrence {
            when: When::AllDay,
            origin,
            ..timed(uid, day, (0, 0), (0, 0))
        }
    }

    fn own(o: &Occurrence, reminders: &[i64]) -> DetailsMap {
        let d = Details {
            reminders: reminders.to_vec(),
            ..Details::default()
        };
        BTreeMap::from([((o.key.clone(), o.when), d)])
    }

    fn all(now: NaiveDateTime, occ: &[Occurrence], details: &DetailsMap) -> Vec<Notice> {
        notices(now, occ, &[], details, &NotifySettings::default())
    }

    fn checked(now: NaiveDateTime) -> NoticeLog {
        NoticeLog {
            checked: Some(now),
            ..NoticeLog::default()
        }
    }

    #[test]
    fn the_general_times() {
        let occ = [
            timed("arzt", 18, (10, 0), (11, 0)),
            all_day("muell", 19, Origin::Calendar("c".into())),
            all_day("lea", 19, Origin::Contacts),
        ];
        let times: Vec<_> = all(at(18, 8, 0), &occ, &DetailsMap::new())
            .into_iter()
            .map(|n| (n.occurrence.unwrap().title, n.at))
            .collect();
        assert_eq!(
            times,
            [
                ("arzt".to_string(), at(18, 9, 45)),
                ("muell".to_string(), at(18, 18, 0)),
                ("lea".to_string(), at(19, 9, 0)),
            ]
        );
    }

    #[test]
    fn the_events_own_reminders_win_and_all_of_them_count() {
        let o = timed("arzt", 18, (10, 0), (11, 0));
        let n = all(
            at(16, 8, 0),
            std::slice::from_ref(&o),
            &own(&o, &[60, 1440]),
        );
        let times: Vec<_> = n.iter().map(|n| n.at).collect();
        assert_eq!(times, [at(17, 10, 0), at(18, 9, 0)]);
        // both are past: only the later one is shown
        let p = plan(at(18, 9, 1), n, &checked(at(16, 8, 0)));
        assert_eq!(p.current.len(), 1);
        assert_eq!(p.current[0].0.at, at(18, 9, 0));
    }

    #[test]
    fn nothing_without_a_rule_or_after_a_refusal() {
        let o = timed("arzt", 18, (10, 0), (11, 0));
        let quiet = NotifySettings {
            timed: None,
            ..NotifySettings::default()
        };
        let occ = [o.clone()];
        let now = at(18, 8, 0);
        assert!(notices(now, &occ, &[], &DetailsMap::new(), &quiet).is_empty());
        // its own reminder still counts
        assert_eq!(notices(now, &occ, &[], &own(&o, &[5]), &quiet).len(), 1);
        let mut declined = own(&o, &[5]);
        for d in declined.values_mut() {
            d.declined = true;
        }
        assert!(all(now, &occ, &declined).is_empty());
    }

    #[test]
    fn what_could_not_be_shown_comes_again_until_the_event_is_over() {
        let occ = [
            timed("arzt", 18, (10, 0), (11, 0)),
            timed("sync", 18, (10, 0), (11, 0)),
        ];
        let list = |now| all(now, &occ, &DetailsMap::new());
        let mut log = checked(at(18, 8, 0));
        let now = at(18, 9, 45);
        let ids: Vec<String> = plan(now, list(now), &log)
            .current
            .iter()
            .map(|(n, _)| n.id.clone())
            .collect();
        log.mark(now, &ids[..1], &ids[1..], &list(now));
        // the event has begun meanwhile: only the one that failed is new
        let fresh = |now, log: &NoticeLog| -> Vec<String> {
            let p = plan(now, list(now), log);
            let new = p.current.into_iter().filter(|(_, fresh)| *fresh);
            new.map(|(n, _)| n.id).collect()
        };
        let now = at(18, 10, 5);
        assert_eq!(fresh(now, &log), ids[1..]);
        assert!(fresh(at(18, 11, 0), &log).is_empty());
        // *Später*, and then it fails: again
        log.mark(now, &ids, &[], &list(now));
        log.snoozed.insert(ids[0].clone(), at(18, 10, 15));
        let now = at(18, 10, 15);
        log.mark(now, &[], &ids[..1], &list(now));
        assert_eq!(fresh(at(18, 10, 16), &log), ids[..1]);
    }

    #[test]
    fn the_same_event_twice_gives_one_message() {
        let o = timed("arzt", 18, (10, 0), (11, 0));
        assert_eq!(
            all(at(18, 8, 0), &[o.clone(), o], &DetailsMap::new()).len(),
            1
        );
    }

    #[test]
    fn open_preparations_stand_in_the_message() {
        let o = timed("arzt", 18, (10, 0), (11, 0));
        let card = Preparation::new("p1", o.key.clone(), "Karte einstecken", Lead::SameDay);
        let mut done = Preparation::new("p2", o.key.clone(), "Fragen notieren", Lead::SameDay);
        done.done = true;
        let n = notices(
            at(18, 8, 0),
            &[o],
            &[card, done],
            &DetailsMap::new(),
            &NotifySettings::default(),
        );
        assert_eq!(titles(&n[0]), ["Karte einstecken"]);
        // the event is today and says it itself: nothing more in the evening
        assert_eq!(n.len(), 1);
    }

    fn titles(n: &Notice) -> Vec<&str> {
        n.open.iter().map(|p| p.title.as_str()).collect()
    }

    fn prep(o: &Occurrence, title: &str, lead: Lead) -> Preparation {
        Preparation::new(title, o.key.clone(), title, lead)
    }

    fn evenings(now: NaiveDateTime, occ: &[Occurrence], preps: &[Preparation]) -> Vec<Notice> {
        let quiet = NotifySettings {
            timed: None,
            ..NotifySettings::default()
        };
        notices(now, occ, preps, &DetailsMap::new(), &quiet)
            .into_iter()
            .filter(|n| n.occurrence.is_none())
            .collect()
    }

    #[test]
    fn one_message_in_the_evening_for_all_that_is_open_today() {
        let lea = all_day("lea", 19, Origin::Contacts);
        let trip = timed("reise", 21, (8, 0), (9, 0));
        let mut pack = prep(&trip, "Koffer", Lead::DayBefore);
        pack.intended = Some(at(18, 0, 0).date());
        let mut done = prep(&lea, "Karte", Lead::DayBefore);
        done.done = true;
        let preps = [pack, prep(&lea, "Geschenk", Lead::OneWeek), done];
        let n = evenings(at(18, 8, 0), &[trip, lea], &preps);
        assert_eq!(n[0].at, at(18, 18, 0));
        assert_eq!(n[0].until, at(19, 0, 0));
        assert_eq!(titles(&n[0]), ["Geschenk", "Koffer"]);
        assert_eq!(n[0].open[0].event, "lea");
        // the birthday is tomorrow, the journey later
        assert!(!n[0].open[0].may_wait);
        assert!(n[0].open[1].may_wait);
    }

    #[test]
    fn nothing_open_or_switched_off_is_quiet_in_the_evening() {
        let lea = all_day("lea", 19, Origin::Contacts);
        let mut gift = prep(&lea, "Geschenk", Lead::OneWeek);
        let off = NotifySettings {
            open: Daily {
                on: false,
                ..NotifySettings::default().open
            },
            ..NotifySettings::default()
        };
        let occ = [lea];
        let now = at(18, 8, 0);
        let all = notices(now, &occ, &[gift.clone()], &DetailsMap::new(), &off);
        assert!(all.iter().all(|n| n.occurrence.is_some()));
        gift.done = true;
        assert!(evenings(now, &occ, &[gift]).is_empty());
    }

    #[test]
    fn what_the_message_of_the_event_says_is_not_said_twice() {
        // the bin: its own message comes at 18:00 as well
        let bin = all_day("muell", 19, Origin::Calendar("c".into()));
        let out = prep(&bin, "Tonne", Lead::DayBefore);
        let n = notices(
            at(18, 8, 0),
            &[bin],
            &[out],
            &DetailsMap::new(),
            &NotifySettings::default(),
        );
        assert_eq!(n.len(), 1);
        assert_eq!(titles(&n[0]), ["Tonne"]);
        // an event of this evening without a message of its own does not get lost, one over does
        let late = timed("kino", 18, (20, 0), (22, 0));
        let over = timed("arzt", 18, (10, 0), (11, 0));
        let preps = [
            prep(&late, "Karten", Lead::SameDay),
            prep(&over, "Ausweis", Lead::SameDay),
        ];
        let n = evenings(at(18, 8, 0), &[late, over], &preps);
        assert_eq!(titles(&n[0]), ["Karten"]);
    }

    #[test]
    fn the_evening_message_comes_once_a_day_and_is_caught_up_until_midnight() {
        let trip = timed("reise", 21, (8, 0), (9, 0));
        let mut pack = prep(&trip, "Koffer", Lead::DayBefore);
        pack.intended = Some(at(18, 0, 0).date());
        let (occ, preps) = ([trip], [pack]);
        let list = |now| evenings(now, &occ, &preps);
        let mut log = checked(at(18, 8, 0));
        // the device was off at 18:00
        let now = at(18, 21, 0);
        let p = plan(now, list(now), &log);
        assert!(p.current[0].1);
        // still open tomorrow: then again
        assert_eq!(p.next, Some(at(19, 18, 0)));
        log.mark(now, &[p.current[0].0.id.clone()], &[], &list(now));
        let p = plan(at(18, 22, 0), list(at(18, 22, 0)), &log);
        assert!(!p.current[0].1);
        assert!(
            plan(at(19, 0, 0), list(at(19, 0, 0)), &log)
                .current
                .is_empty()
        );
    }

    #[test]
    fn announced_once_then_it_only_stands_there() {
        let occ = [timed("arzt", 18, (10, 0), (11, 0))];
        let list = |now| all(now, &occ, &DetailsMap::new());
        let mut log = checked(at(18, 8, 0));
        let before = plan(at(18, 9, 0), list(at(18, 9, 0)), &log);
        assert!(before.current.is_empty());
        assert_eq!(before.next, Some(at(18, 9, 45)));

        let now = at(18, 9, 45);
        let p = plan(now, list(now), &log);
        assert!(p.current[0].1);
        assert_eq!(p.next, None);
        log.mark(now, &[p.current[0].0.id.clone()], &[], &list(now));
        let again = plan(at(18, 9, 50), list(at(18, 9, 50)), &log);
        assert_eq!(again.current.len(), 1);
        assert!(!again.current[0].1);
        // over: gone, and forgotten
        let over = at(18, 11, 0);
        assert!(plan(over, list(over), &log).current.is_empty());
        log.mark(over, &[], &[], &list(over));
        assert!(log.shown.is_empty());
    }

    #[test]
    fn a_moved_event_leaves_and_comes_again() {
        let old = [timed("arzt", 18, (10, 0), (11, 0))];
        let now = at(18, 9, 46);
        let mut log = checked(at(18, 8, 0));
        let list = all(now, &old, &DetailsMap::new());
        log.mark(now, &[list[0].id.clone()], &[], &list);
        let moved = [timed("arzt", 18, (14, 0), (15, 0))];
        let p = plan(now, all(now, &moved, &DetailsMap::new()), &log);
        assert!(p.current.is_empty());
        assert_eq!(p.next, Some(at(18, 13, 45)));
        let now = at(18, 13, 45);
        assert!(plan(now, all(now, &moved, &DetailsMap::new()), &log).current[0].1);
    }

    #[test]
    fn what_was_missed_is_made_up_for_unless_it_is_over() {
        let occ = [
            timed("vorbei", 18, (9, 0), (9, 30)),
            timed("laeuft", 18, (10, 0), (11, 0)),
        ];
        let now = at(18, 10, 5);
        let p = plan(
            now,
            all(now, &occ, &DetailsMap::new()),
            &checked(at(18, 7, 0)),
        );
        assert_eq!(p.current.len(), 1);
        assert_eq!(p.current[0].0.occurrence.as_ref().unwrap().title, "laeuft");
        assert!(p.current[0].1);
    }

    #[test]
    fn entered_at_short_notice_still_comes_but_not_once_begun() {
        let occ = [timed("spontan", 18, (10, 0), (11, 0))];
        let list = |now| all(now, &occ, &DetailsMap::new());
        let (soon, begun) = (at(18, 9, 55), at(18, 10, 5));
        assert!(plan(soon, list(soon), &checked(at(18, 9, 54))).current[0].1);
        assert!(!plan(begun, list(begun), &checked(at(18, 10, 4))).current[0].1);
        // at the very first look nothing old is announced
        assert!(!plan(soon, list(soon), &NoticeLog::default()).current[0].1);
    }

    #[test]
    fn later_means_ten_minutes_or_the_start() {
        let occ = [timed("arzt", 18, (10, 0), (11, 0))];
        let list = |now| all(now, &occ, &DetailsMap::new());
        let now = at(18, 9, 45);
        let mut log = checked(now);
        let n = list(now).remove(0);
        log.mark(now, std::slice::from_ref(&n.id), &[], &list(now));
        log.snooze(now, &n);
        let p = plan(now, list(now), &log);
        assert!(p.current.is_empty());
        assert_eq!(p.next, Some(at(18, 9, 55)));
        let again = at(18, 9, 55);
        assert!(plan(again, list(again), &log).current[0].1);
        log.mark(again, std::slice::from_ref(&n.id), &[], &list(again));
        assert!(!plan(again, list(again), &log).current[0].1);
        // five minutes before the start: at the start
        log.snooze(again, &n);
        assert_eq!(plan(again, list(again), &log).next, Some(at(18, 10, 0)));
    }
}
