//! Reminders of appointments on the desktop (`benachrichtigungen.md` §5, Desktop): Daylet keeps its
//! own timer while it runs in the tray and shows the messages through the notifications of the
//! system (`org.freedesktop.Notifications`). What is due, the core works out
//! (`Data::notifications`); here it is shown, kept up to date and taken away when it is over.
//!
//! The timer looks at least once a minute, so a machine waking from sleep catches up: what is not
//! over yet comes then, the rest is left out, as on the phone. Off until it is switched on under
//! *Einstellungen*.
//!
//! The wording is the twin of `noticeText` in the phone's `Words.kt`.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use chrono::{Local, NaiveDate, NaiveDateTime};
use daylet_view::Data;
use daylet_view::notify::{NoticeDto, NotificationsDto, OpenDto};
use futures_util::StreamExt;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::Notify;
use zbus::zvariant::Value;
use zbus::{Connection, MatchRule, MessageStream};

const BUS: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
/// Look again at least this often: after sleep, a changed clock or a missed wake.
const AT_LATEST: Duration = Duration::from_secs(60);
const TIME: &str = "%Y-%m-%dT%H:%M:%S";

/// The messages standing on the screen, by the id the notification server gave them.
#[derive(Default)]
pub struct Reminders {
    wake: Notify,
    shown: Mutex<HashMap<u32, Shown>>,
}

#[derive(Clone)]
struct Shown {
    /// What it says, to put it anew only when that changes.
    said: String,
    /// The core's id of the message, for *Später*.
    id: String,
    /// The only preparation still open, for *Erledigt* and *Morgen*.
    open: Option<String>,
    /// One message per occurrence: this names it.
    tag: String,
    date: String,
    uid: String,
    place: String,
}

/// Look again now: the events or the settings changed.
pub fn wake(app: &AppHandle) {
    app.state::<Reminders>().wake.notify_one();
}

/// The timer and the listener for the buttons of the messages, as long as the app runs.
pub fn start(app: &AppHandle) {
    if let Err(e) = app.state::<Data>().notify_off_until_chosen() {
        eprintln!("daylet: reminders: {e}");
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let bus = loop {
            match Connection::session().await {
                Ok(bus) => break bus,
                Err(e) => eprintln!("daylet: no session bus, no reminders yet: {e}"),
            }
            tokio::time::sleep(AT_LATEST).await;
        };
        tauri::async_runtime::spawn(listen(app.clone(), bus.clone()));
        loop {
            let pause = match round(&app, &bus).await {
                Ok(next) => next,
                Err(e) => {
                    eprintln!("daylet: reminders: {e}");
                    AT_LATEST
                }
            };
            let state = app.state::<Reminders>();
            let _ = tokio::time::timeout(pause, state.wake.notified()).await;
        }
    });
}

/// Show what is due, keep up what stands, take away what is over; how long until the next look.
async fn round(app: &AppHandle, bus: &Connection) -> Result<Duration, String> {
    let now = Local::now().naive_local();
    let plan: NotificationsDto = app.state::<Data>().notifications(now)?;
    let standing: Vec<(u32, Shown)> = lock(app).iter().map(|(k, v)| (*k, v.clone())).collect();
    for (number, shown) in &standing {
        if !plan.notices.iter().any(|n| n.tag == shown.tag) {
            close(bus, *number).await;
            lock(app).remove(number);
        }
    }
    let today = now.date();
    let mut failed: Vec<String> = Vec::new();
    for n in &plan.notices {
        let there = standing.iter().find(|(_, s)| s.tag == n.tag);
        let said = format!("{}\n{}\n{}", title(n), body(n, today), n.place);
        // a message standing as it is stays untouched: putting it anew would pop it up again
        if there.is_some_and(|(_, s)| s.said == said) || (!n.fresh && there.is_none()) {
            continue;
        }
        let there = there.map(|(k, _)| *k);
        match notify(bus, n, there, today).await {
            Ok(number) => {
                let mut shown = lock(app);
                if let Some(old) = there.filter(|o| *o != number) {
                    shown.remove(&old);
                }
                shown.insert(
                    number,
                    Shown {
                        said,
                        id: n.id.clone(),
                        open: only_open(n).map(|p| p.id.clone()),
                        tag: n.tag.clone(),
                        date: n.date.clone(),
                        uid: n.uid.clone(),
                        place: n.place.clone(),
                    },
                );
            }
            Err(e) => {
                eprintln!("daylet: notification: {e}");
                // comes again with the next look, a minute later at the latest
                if n.fresh {
                    failed.push(n.id.clone());
                }
            }
        }
    }
    let ids: Vec<String> = plan
        .notices
        .iter()
        .map(|n| n.id.clone())
        .filter(|id| !failed.contains(id))
        .collect();
    app.state::<Data>().notified(&plan.now, &ids, &failed)?;
    let next = plan
        .next
        .and_then(|t| NaiveDateTime::parse_from_str(&t, TIME).ok())
        .map(|t| (t - now).to_std().unwrap_or_default())
        .unwrap_or(AT_LATEST);
    Ok(next.clamp(Duration::from_secs(1), AT_LATEST))
}

fn lock(app: &AppHandle) -> std::sync::MutexGuard<'_, HashMap<u32, Shown>> {
    app.state::<Reminders>()
        .inner()
        .shown
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Shows the message, or puts it in place of `replaces`; the number the server gave it.
async fn notify(
    bus: &Connection,
    n: &NoticeDto,
    replaces: Option<u32>,
    today: NaiveDate,
) -> zbus::Result<u32> {
    let body = body(n, today);
    let mut actions = vec!["default", "Anzeigen"];
    if let Some(p) = only_open(n) {
        actions.extend(["done", "Erledigt"]);
        if n.evening && p.may_wait {
            actions.extend(["tomorrow", "Morgen"]);
        }
    }
    if !n.birthday && !n.evening {
        actions.extend(["later", "Später"]);
    }
    if !n.place.trim().is_empty() {
        actions.extend([
            "route",
            if crate::events::place_is_link(&n.place) {
                "Link öffnen"
            } else {
                "Route"
            },
        ]);
    }
    let mut hints: HashMap<&str, Value> = HashMap::new();
    hints.insert("desktop-entry", Value::from("daylet"));
    hints.insert("category", Value::from("x-daylet.event"));
    hints.insert("urgency", Value::U8(if n.birthday { 0 } else { 1 }));
    if !n.fresh {
        // kept up to date, not announced again
        hints.insert("suppress-sound", Value::Bool(true));
    }
    let reply = bus
        .call_method(
            Some(BUS),
            PATH,
            Some(BUS),
            "Notify",
            &(
                "Daylet",
                replaces.unwrap_or(0),
                "daylet",
                title(n).as_str(),
                body.as_str(),
                actions,
                hints,
                // stays until the event is over; then the timer takes it away
                0i32,
            ),
        )
        .await?;
    reply.body().deserialize::<u32>()
}

async fn close(bus: &Connection, number: u32) {
    let _ = bus
        .call_method(Some(BUS), PATH, Some(BUS), "CloseNotification", &(number,))
        .await;
}

/// The preparation to tick off from the message; with several it would be unclear which is meant.
fn only_open(n: &NoticeDto) -> Option<&OpenDto> {
    match n.open.as_slice() {
        [one] => Some(one),
        _ => None,
    }
}

fn title(n: &NoticeDto) -> String {
    match n.open.len() {
        _ if !n.evening => n.title.clone(),
        1 => "Heute noch offen".into(),
        many => format!("Heute noch offen: {many}"),
    }
}

/// "Geschenk besorgen (Lea, morgen)". The message in the evening goes at midnight, so *morgen*
/// stays true.
fn open_line(p: &OpenDto, today: NaiveDate) -> String {
    let day = if p.date == today.to_string() {
        "heute".into()
    } else if today.succ_opt().is_some_and(|t| p.date == t.to_string()) {
        "morgen".into()
    } else {
        short_date(&p.date)
    };
    format!("{} ({}, {day})", p.title, p.event)
}

/// "Sa, 19.12. · 10:00–11:00 · Marktplatz 1", then the preparations still open. Never "morgen": the
/// message may still stand there the day after.
fn body(n: &NoticeDto, today: NaiveDate) -> String {
    if n.evening {
        let lines: Vec<String> = n.open.iter().map(|p| open_line(p, today)).collect();
        return escape(&lines.join("\n"));
    }
    let mut parts: Vec<String> = Vec::new();
    let is_today = n.date == today.to_string();
    if !is_today {
        parts.push(short_date(&n.date));
    } else if n.slot.is_none() {
        parts.push("Heute".into());
    }
    if let Some(s) = &n.slot {
        parts.push(if s.start == s.end {
            s.start.clone()
        } else {
            format!("{}–{}", s.start, s.end)
        });
    }
    if let Some(line) = n
        .place
        .lines()
        .next()
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        parts.push(line.to_string());
    }
    let mut text = escape(&parts.join(" · "));
    if !n.open.is_empty() {
        let titles: Vec<&str> = n.open.iter().map(|p| p.title.as_str()).collect();
        text.push_str(&format!("\nNoch offen: {}", escape(&titles.join(", "))));
    }
    text
}

/// "Sa, 19.12."
fn short_date(date: &str) -> String {
    const DAYS: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];
    match NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        Ok(d) => {
            use chrono::Datelike;
            format!(
                "{}, {}.{}.",
                DAYS[d.weekday().num_days_from_monday() as usize],
                d.day(),
                d.month()
            )
        }
        Err(_) => date.to_string(),
    }
}

/// Notification servers read a little markup in the body.
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Where a click on a message leads: the popover on its day, the event in view.
#[derive(Clone, Serialize)]
struct OpenDay {
    date: String,
    uid: String,
}

/// The buttons of the messages, and messages closed on the screen.
async fn listen(app: AppHandle, bus: Connection) {
    let rule = |member: &'static str| {
        MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .interface(BUS)
            .and_then(|b| b.member(member))
            .map(|b| b.build())
    };
    let (Ok(invoked), Ok(closed)) = (rule("ActionInvoked"), rule("NotificationClosed")) else {
        return;
    };
    let (Ok(invoked), Ok(closed)) = (
        MessageStream::for_match_rule(invoked, &bus, None).await,
        MessageStream::for_match_rule(closed, &bus, None).await,
    ) else {
        return;
    };
    let mut both =
        futures_util::stream::select(invoked.map(|m| (true, m)), closed.map(|m| (false, m)));
    while let Some((action, Ok(message))) = both.next().await {
        if action {
            let Ok((number, key)) = message.body().deserialize::<(u32, String)>() else {
                continue;
            };
            let Some(shown) = lock(&app).get(&number).cloned() else {
                continue;
            };
            act(&app, &bus, number, &shown, &key).await;
        } else if let Ok((number, _reason)) = message.body().deserialize::<(u32, u32)>() {
            lock(&app).remove(&number);
        }
    }
}

async fn act(app: &AppHandle, bus: &Connection, number: u32, shown: &Shown, key: &str) {
    match key {
        "later" => {
            let now = Local::now().naive_local();
            if let Err(e) = app.state::<Data>().snooze(&shown.id, now) {
                eprintln!("daylet: snooze: {e}");
            }
            close(bus, number).await;
            lock(app).remove(&number);
            wake(app);
        }
        "done" | "tomorrow" => {
            let Some(id) = &shown.open else { return };
            let data = app.state::<Data>();
            let changed = if key == "done" {
                data.finish(id)
            } else {
                data.put_off(id, Local::now().date_naive())
            };
            if let Err(e) = changed {
                eprintln!("daylet: preparation: {e}");
            }
            // many servers take a message away once a button is pressed; the timer shows what is left
            crate::account::tell(app);
        }
        "route" => {
            let _ = crate::events::open_place(shown.place.clone());
        }
        _ => {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || crate::popover::show(&handle, None));
            let _ = app.emit(
                "open-day",
                OpenDay {
                    date: shown.date.clone(),
                    uid: shown.uid.clone(),
                },
            );
        }
    }
}

/// *Testmeldung senden*.
pub async fn test() -> Result<(), String> {
    let bus = Connection::session().await.map_err(|e| e.to_string())?;
    let hints: HashMap<&str, Value> = HashMap::from([("desktop-entry", Value::from("daylet"))]);
    bus.call_method(
        Some(BUS),
        PATH,
        Some(BUS),
        "Notify",
        &(
            "Daylet",
            0u32,
            "daylet",
            "Daylet",
            "So meldet sich Daylet vor einem Termin.",
            Vec::<&str>::new(),
            hints,
            -1i32,
        ),
    )
    .await
    .map(drop)
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use daylet_view::SlotDto;

    fn prep(title: &str, date: &str) -> OpenDto {
        OpenDto {
            id: title.into(),
            title: title.into(),
            event: "Lea".into(),
            date: date.into(),
            may_wait: false,
        }
    }

    #[test]
    fn the_evening_message_names_what_is_open_and_for_what() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
        let mut n = notice("2026-12-19", None, "", &["Geschenk"]);
        n.evening = true;
        assert_eq!(title(&n), "Heute noch offen");
        assert_eq!(body(&n, today), "Geschenk (Lea, morgen)");
        assert!(only_open(&n).is_some());
        n.open.push(prep("Koffer", "2026-12-22"));
        assert_eq!(title(&n), "Heute noch offen: 2");
        assert_eq!(
            body(&n, today),
            "Geschenk (Lea, morgen)\nKoffer (Lea, Di, 22.12.)"
        );
        assert!(only_open(&n).is_none());
    }

    fn notice(date: &str, slot: Option<(&str, &str)>, place: &str, open: &[&str]) -> NoticeDto {
        NoticeDto {
            id: "x".into(),
            tag: "t".into(),
            fresh: true,
            evening: false,
            uid: "u".into(),
            date: date.into(),
            title: "Zahnarzt".into(),
            slot: slot.map(|(s, e)| SlotDto {
                start: s.into(),
                end: e.into(),
            }),
            birthday: false,
            place: place.into(),
            open: open.iter().map(|s| prep(s, "2026-12-20")).collect(),
            until: "2026-12-19T11:00:00".into(),
        }
    }

    #[test]
    fn the_message_says_date_time_place_and_what_is_open() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
        let n = notice(
            "2026-12-19",
            Some(("10:00", "11:00")),
            "Marktplatz 1\nBremen",
            &[],
        );
        assert_eq!(body(&n, today), "10:00–11:00 · Marktplatz 1");
        let n = notice("2026-12-20", None, "", &["Tonne raus & los"]);
        assert_eq!(
            body(&n, today),
            "So, 20.12.\nNoch offen: Tonne raus &amp; los"
        );
        let n = notice("2026-12-19", None, "", &[]);
        assert_eq!(body(&n, today), "Heute");
    }
}
