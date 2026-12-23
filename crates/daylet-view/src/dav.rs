//! The desktop's source (umsetzung.md §3.1): calendars, events and birthdays of a CalDAV/CardDAV
//! account, read with `daylet-dav` and turned into the same [`SourceData`] the phone hands over.
//! Recurrences are expanded here with `calcard`, in the machine's time zone.

use calcard::common::PartialDateTime;
use calcard::common::timezone::Tz;
use calcard::icalendar::dates::{CalendarExpand, TimeOrDelta};
use calcard::icalendar::{
    ICalendar, ICalendarComponent, ICalendarComponentType, ICalendarParameterName,
    ICalendarParameterValue, ICalendarParticipationStatus, ICalendarProperty, ICalendarStatus,
    ICalendarValue,
};
use calcard::vcard::{VCard, VCardProperty, VCardValue};
use chrono::{DateTime, Datelike, Days, Local, NaiveDate, NaiveDateTime};
pub use daylet_dav::Error;
use daylet_dav::{Client, Kind, Url};
use serde::{Deserialize, Serialize};

use std::collections::HashMap;

use crate::place::{ContactDto, KnownPlaces, PastDto};
use crate::providers::Provider;
use crate::source::{CalendarObject, SourceBirthday, SourceCalendar, SourceData, SourceEvent};

/// How many occurrences one event may unfold into (a daily series over decades stays below).
const EXPAND_LIMIT: usize = 50_000;

/// How far beyond the days wanted a series is unfolded: a change of one occurrence *and all that
/// follow* may bring later ones forward.
const UNFOLD_MARGIN: Days = Days::new(40);

/// Unfolds the series of `cal` up to `to`. Without that end a series that never ends (a birthday)
/// would be worked out over thousands of years, which takes up to a second each.
pub(crate) fn unfold_until(cal: &ICalendar, to: NaiveDate) -> CalendarExpand {
    let end = to + UNFOLD_MARGIN;
    let end = PartialDateTime {
        year: u16::try_from(end.year()).ok(),
        month: u8::try_from(end.month()).ok(),
        day: u8::try_from(end.day()).ok(),
        hour: Some(23),
        minute: Some(59),
        second: Some(59),
        ..PartialDateTime::default()
    };
    let key = |d: &PartialDateTime| (d.year, d.month, d.day);
    let mut cal = cal.clone();
    for value in cal
        .components
        .iter_mut()
        // the rules of time zones stay whole
        .filter(|c| c.component_type == ICalendarComponentType::VEvent)
        .flat_map(|c| &mut c.entries)
        .flat_map(|e| &mut e.values)
    {
        if let ICalendarValue::RecurrenceRule(rule) = value
            // one that counts its occurrences ends by itself
            && rule.count.is_none()
            && rule.until.as_ref().is_none_or(|u| key(u) > key(&end))
        {
            rule.until = Some(end.clone());
        }
    }
    cal.expand_dates(Tz::Floating, EXPAND_LIMIT)
}

/// The access to an account.
#[derive(Clone, PartialEq, Eq)]
pub struct Account {
    /// `https://dav.example.org/` or a deeper path.
    pub address: String,
    /// Where the address books are, if not at `address` (a provider with a CardDAV server of its
    /// own, [`crate::providers`]).
    pub contacts: Option<String>,
    pub user: String,
    pub password: String,
}

/// Without the password, so it never ends up in a log.
impl std::fmt::Debug for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Account({} at {})", self.user, self.address)
    }
}

/// The addresses to try for what the user typed: as it is if it names a scheme, else over https,
/// for a bare domain also its usual `dav.` host. Of an e-mail address the domain counts. A name and
/// a password within the address are dropped: they have their own fields.
pub fn addresses(typed: &str) -> Vec<String> {
    let typed = typed.trim();
    if typed.contains("://") {
        let plain = Url::parse(typed).ok().and_then(|mut u| {
            u.set_username("").ok()?;
            u.set_password(None).ok()?;
            Some(u.to_string())
        });
        return vec![plain.unwrap_or_else(|| typed.into())];
    }
    let host = typed.rsplit('@').next().unwrap_or(typed);
    if host.is_empty() {
        return Vec::new();
    }
    let mut all = vec![format!("https://{host}")];
    if !host.contains(['/', ':']) && !host.starts_with("dav.") {
        all.push(format!("https://dav.{host}"));
    }
    all
}

/// Looks for the account at what the user typed and reads it: at the provider's servers if one is
/// known, else at the address. Gives the address that worked along, for the next time.
pub fn find(
    typed: &str,
    provider: Option<&Provider>,
    user: &str,
    password: &str,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<(Account, SourceData), Error> {
    locate(typed, provider, user, password, |a| read(a, from, to))
}

/// Like [`find`], but only signs in and lists the calendars, without their events and the
/// contacts: quick, for the setup. The events follow with [`read`].
pub fn check(
    typed: &str,
    provider: Option<&Provider>,
    user: &str,
    password: &str,
) -> Result<(Account, SourceData), Error> {
    locate(typed, provider, user, password, calendars)
}

fn locate<T>(
    typed: &str,
    provider: Option<&Provider>,
    user: &str,
    password: &str,
    attempt: impl Fn(&Account) -> Result<T, Error>,
) -> Result<(Account, T), Error> {
    let (addresses, contacts) = match provider {
        Some(p) => (vec![p.caldav.url.clone()], p.contacts().map(String::from)),
        None => (addresses(typed), None),
    };
    let mut failed: Option<Error> = None;
    for address in addresses {
        let account = Account {
            address,
            contacts: contacts.clone(),
            user: user.into(),
            password: password.into(),
        };
        match attempt(&account) {
            Ok(found) => return Ok((account, found)),
            // the right server, the wrong password
            Err(Error::Unauthorized) => return Err(Error::Unauthorized),
            // a host that does not exist says less than one that answered
            Err(e) => {
                if !matches!(e, Error::Network(_)) || failed.is_none() {
                    failed = Some(e);
                }
            }
        }
    }
    Err(failed.unwrap_or_else(|| Error::Address(typed.into())))
}

/// The calendars of the account, without events.
fn calendars(account: &Account) -> Result<SourceData, Error> {
    let Opened {
        client, calendars, ..
    } = open(account)?;
    let mut data = SourceData::default();
    if let Some(home) = &calendars {
        for c in client.collections(home)? {
            if c.kind != Kind::Calendar || !c.accepts("VEVENT") {
                continue;
            }
            data.calendars.push(source_calendar(&c, account));
            if !c.writable {
                data.read_only.push(c.url.to_string());
            }
        }
    }
    Ok(data)
}

fn source_calendar(c: &daylet_dav::Collection, account: &Account) -> SourceCalendar {
    let address = c.url.to_string();
    SourceCalendar {
        name: c.name.clone().unwrap_or_else(|| last_segment(&address)),
        address,
        account: account.user.clone(),
        color: c.color.as_deref().and_then(argb),
    }
}

/// The account's servers: its calendars, and its address books where they are.
struct Opened {
    client: Client,
    calendars: Option<Url>,
    books: Option<(Client, Url)>,
}

fn open(account: &Account) -> Result<Opened, Error> {
    let client = Client::new(&account.address, &account.user, &account.password)?;
    let homes = client.discover()?;
    let books = match &account.contacts {
        Some(at) => {
            let other = Client::new(at, &account.user, &account.password)?;
            let home = other.discover()?.address_books;
            home.map(|h| (other, h))
        }
        None => match homes.address_books {
            Some(h) => Some((
                Client::new(&account.address, &account.user, &account.password)?,
                h,
            )),
            None => None,
        },
    };
    Ok(Opened {
        client,
        calendars: homes.calendars,
        books,
    })
}

/// Everything the account holds for the days `from` to `to`: its calendars with events (task lists
/// are left out), and the birthdays of all its address books. Strict: a calendar or address book
/// that does not answer fails the read.
pub fn read(account: &Account, from: NaiveDate, to: NaiveDate) -> Result<SourceData, Error> {
    let (mut data, missed) = read_events(account, from, to, &[], &mut Events::default())?;
    if let Some(m) = missed.into_iter().next() {
        return Err(m.error);
    }
    let mut cards = Cards::default();
    if let Some(m) = read_cards(account, &mut cards)?.into_iter().next() {
        return Err(m.error);
    }
    data.birthdays = cards.birthdays();
    Ok(data)
}

/// A calendar or address book that did not answer this time, by its name; what it held before is
/// kept. The rest of the read went through.
#[derive(Debug)]
pub struct Missed {
    pub name: String,
    pub error: Error,
}

/// What a collection says about its state: its sync token, else its CTag. Unchanged, its entries are
/// as last read; a server that says neither is asked each time.
fn tag(c: &daylet_dav::Collection) -> Option<String> {
    c.sync_token.clone().or_else(|| c.ctag.clone())
}

/// Notes in the log which calendar was asked for its events and how long the answer took.
fn asked<T>(
    c: &daylet_dav::Collection,
    ask: impl FnOnce() -> Result<Vec<T>, Error>,
) -> Result<Vec<T>, Error> {
    let begin = std::time::Instant::now();
    let answer = ask();
    if let Ok(entries) = &answer {
        eprintln!(
            "daylet: calendar {} read in {:.1} s ({} entries)",
            c.name.as_deref().unwrap_or(c.url.path()),
            begin.elapsed().as_secs_f32(),
            entries.len()
        );
    }
    answer
}

/// Only the sign-in fails the whole read; any other error of one collection is that one's.
fn own(error: Error, c: &daylet_dav::Collection, missed: &mut Vec<Missed>) -> Result<(), Error> {
    match error {
        Error::Unauthorized => Err(Error::Unauthorized),
        error => {
            let name = c
                .name
                .clone()
                .unwrap_or_else(|| last_segment(c.url.as_str()));
            missed.push(Missed { name, error });
            Ok(())
        }
    }
}

/// The events of the calendars as read, by address with the tag and days they were read for, so
/// that the next read asks only calendars that changed: a large calendar or a computed one (the
/// birthdays at Open-Xchange) can take a minute to answer.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Events {
    known: HashMap<String, Held>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Held {
    tag: Option<String>,
    /// The days that were asked for.
    from: NaiveDate,
    to: NaiveDate,
    entries: Vec<HeldEntry>,
}

/// A calendar object as it was read.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct HeldEntry {
    url: String,
    etag: Option<String>,
    body: String,
}

/// How many days more than needed are asked for: the days needed move on every day, and without a
/// reserve every calendar would have to be read whole again each morning.
const RESERVE: Days = Days::new(30);

impl Events {
    /// Adds what is held of a calendar to `data`, for the days `from` to `to`.
    pub(crate) fn unfold(
        &self,
        calendar: &str,
        from: NaiveDate,
        to: NaiveDate,
        user: &str,
        data: &mut SourceData,
    ) {
        for entry in self.known.get(calendar).iter().flat_map(|h| &h.entries) {
            let events = events_from_ics(&entry.body, calendar, from, to, user);
            data.objects.push(CalendarObject {
                calendar: calendar.into(),
                url: entry.url.clone(),
                etag: entry.etag.clone(),
                uid: events.first().map(|e| e.uid.clone()).unwrap_or_default(),
                body: entry.body.clone(),
            });
            data.events.extend(events);
        }
    }
}

/// The calendars with their events for the days `from` to `to`, without the contacts: what the day
/// needs first. Only the `chosen` calendars (by address; empty: all) are asked for their events, the
/// others are only listed. Calendars unchanged since `held` was read are not asked again; one that
/// fails keeps what it held and is named in the second part.
pub fn read_events(
    account: &Account,
    from: NaiveDate,
    to: NaiveDate,
    chosen: &[String],
    held: &mut Events,
) -> Result<(SourceData, Vec<Missed>), Error> {
    let Opened {
        client, calendars, ..
    } = open(account)?;
    let mut data = SourceData {
        from: Some(from),
        to: Some(to),
        ..SourceData::default()
    };
    let mut missed = Vec::new();
    let mut now = Events::default();
    let far = to + RESERVE;
    let (start, end) = (utc_stamp(from), utc_stamp(far + Days::new(1)));
    if let Some(home) = &calendars {
        for c in client.collections(home)? {
            if c.kind != Kind::Calendar || !c.accepts("VEVENT") {
                continue;
            }
            let address = c.url.to_string();
            if !c.writable {
                data.read_only.push(address.clone());
            }
            data.calendars.push(source_calendar(&c, account));
            let before = held.known.get(&address).cloned();
            if !chosen.is_empty() && !chosen.contains(&address) {
                // what it held stays, for when it counts again
                if let Some(h) = before {
                    now.known.insert(address, h);
                }
                continue;
            }
            let tag = tag(&c);
            let kept = match before {
                Some(h) if tag.is_some() && h.tag == tag && h.from <= from && h.to >= to => h,
                before => match asked(&c, || client.events_between(&c.url, &start, &end)) {
                    Ok(entries) => Held {
                        tag,
                        from,
                        to: far,
                        entries: entries
                            .into_iter()
                            .map(|e| HeldEntry {
                                url: e.url.to_string(),
                                etag: e.etag,
                                body: e.body,
                            })
                            .collect(),
                    },
                    Err(e) => {
                        own(e, &c, &mut missed)?;
                        // asked again next time
                        Held {
                            tag: None,
                            from,
                            to,
                            entries: before.map(|h| h.entries).unwrap_or_default(),
                        }
                    }
                },
            };
            now.known.insert(address.clone(), kept);
            now.unfold(&address, from, to, &account.user, &mut data);
        }
    }
    *held = now;
    Ok((data, missed))
}

/// The contacts of an account as read, by address book with its tag and per card its ETag, so that
/// the next read lists only books that changed and fetches only cards that are new or changed:
/// address books can hold thousands of cards (Open-Xchange collects every address one wrote to),
/// and reading them whole takes minutes.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Cards {
    books: HashMap<String, Book>,
    /// Whether they were read at least once.
    pub read: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Book {
    tag: Option<String>,
    /// address → (ETag, vCard)
    cards: HashMap<String, (Option<String>, String)>,
}

impl Cards {
    fn all(&self) -> impl Iterator<Item = &str> {
        self.books
            .values()
            .flat_map(|b| b.cards.values().map(|(_, vcf)| vcf.as_str()))
    }

    pub fn birthdays(&self) -> Vec<SourceBirthday> {
        self.all().filter_map(birthday_from_vcard).collect()
    }

    /// The postal addresses of all contacts, for the place offers.
    pub fn addresses(&self) -> Vec<ContactDto> {
        self.all().flat_map(addresses_from_vcard).collect()
    }

    pub fn len(&self) -> usize {
        self.books.values().map(|b| b.cards.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Brings `cards` up to date with all address books of the account: a book whose tag is unchanged
/// is left as it is; of the others the cards are listed (addresses and ETags) and only new or
/// changed ones fetched, gone ones dropped. A book that fails keeps its cards and is named.
pub fn read_cards(account: &Account, cards: &mut Cards) -> Result<Vec<Missed>, Error> {
    let Opened { books, .. } = open(account)?;
    let mut missed = Vec::new();
    let mut before = cards.books.clone();
    let mut now = HashMap::new();
    if let Some((client, home)) = &books {
        for book in client.collections(home)? {
            if book.kind != Kind::AddressBook {
                continue;
            }
            let address = book.url.to_string();
            let old = before.remove(&address).unwrap_or_default();
            let tag = tag(&book);
            if cards.read && tag.is_some() && old.tag == tag {
                now.insert(address, old);
                continue;
            }
            match refresh(client, &book.url, &old.cards) {
                Ok(fresh) => {
                    now.insert(address, Book { tag, cards: fresh });
                }
                Err(e) => {
                    own(e, &book, &mut missed)?;
                    now.insert(address, Book { tag: None, ..old });
                }
            }
        }
    }
    cards.books = now;
    cards.read = true;
    Ok(missed)
}

/// The cards of one address book, fetching only those not in `old` with the same ETag.
fn refresh(
    client: &Client,
    book: &Url,
    old: &HashMap<String, (Option<String>, String)>,
) -> Result<HashMap<String, (Option<String>, String)>, Error> {
    let mut now = HashMap::new();
    let mut wanted = Vec::new();
    for r in client.list(book)? {
        let key = r.url.to_string();
        match old.get(&key) {
            Some((etag, vcf)) if etag.is_some() && *etag == r.etag => {
                now.insert(key, (etag.clone(), vcf.clone()));
            }
            _ => wanted.push(r.url),
        }
    }
    for card in client.get_many(book, Kind::AddressBook, &wanted)? {
        now.insert(card.url.to_string(), (card.etag, card.body));
    }
    Ok(now)
}

/// What the account knows about places, for offers on the sheet ([`crate::place`]): where its
/// events of the days `from` to `to` were (each title and place once, at its latest day), and the
/// addresses of its contacts as read into `cards`.
pub fn read_places(
    account: &Account,
    from: NaiveDate,
    to: NaiveDate,
    cards: &Cards,
) -> Result<KnownPlaces, Error> {
    let Opened {
        client, calendars, ..
    } = open(account)?;
    let mut latest: HashMap<(String, String), NaiveDate> = HashMap::new();
    let (start, end) = (utc_stamp(from), utc_stamp(to + Days::new(1)));
    if let Some(home) = &calendars {
        for c in client.collections(home)? {
            // read-only calendars (birthdays, holidays, subscriptions) hold no places of one's own
            if c.kind != Kind::Calendar || !c.accepts("VEVENT") || !c.writable {
                continue;
            }
            let entries = match client.events_between(&c.url, &start, &end) {
                Ok(entries) => entries,
                Err(Error::Unauthorized) => return Err(Error::Unauthorized),
                Err(e) => {
                    eprintln!("daylet: places of {} not read: {e}", c.url);
                    continue;
                }
            };
            for entry in entries {
                for e in events_from_ics(&entry.body, "", from, to, &account.user) {
                    let place = one_line(&e.place);
                    if e.title.trim().is_empty() || place.is_empty() {
                        continue;
                    }
                    let day = latest
                        .entry((e.title.trim().to_string(), place))
                        .or_insert(e.date);
                    *day = (*day).max(e.date);
                }
            }
        }
    }
    let mut known = KnownPlaces {
        past: latest
            .into_iter()
            .map(|((title, place), date)| PastDto { title, place, date })
            .collect(),
        contacts: Vec::new(),
    };
    known.past.sort_by_key(|p| std::cmp::Reverse(p.date));
    known.contacts = cards.addresses();
    Ok(known)
}

/// The postal addresses of a contact, each on one line ("Marktplatz 1, 28195 Bremen"), with its
/// name and organization.
pub fn addresses_from_vcard(vcf: &str) -> Vec<ContactDto> {
    let Ok(card) = VCard::parse(vcf) else {
        return Vec::new();
    };
    let part = |v: &VCardValue| match v {
        VCardValue::Text(t) => t.trim().to_string(),
        VCardValue::Component(parts) => parts
            .iter()
            .map(|p| p.trim())
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    };
    let first = |p: &VCardProperty| {
        card.property(p)
            .and_then(|e| e.values.first())
            .map(part)
            .unwrap_or_default()
    };
    let name = first(&VCardProperty::Fn);
    let organization = first(&VCardProperty::Org);
    card.properties(&VCardProperty::Adr)
        .filter_map(|adr| {
            // post office box; extended; street; locality; region; postal code; country
            let at = |i: usize| adr.values.get(i).map(part).unwrap_or_default();
            let town = [at(5), at(3)]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            let address = [at(2), at(1), town, at(6)]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
            (!address.is_empty()).then(|| ContactDto {
                name: name.clone(),
                organization: organization.clone(),
                address: one_line(&address),
            })
        })
        .collect()
}

/// Lines and their spaces as one line: "Marktplatz 1\n28195 Bremen" → "Marktplatz 1, 28195 Bremen".
fn one_line(s: &str) -> String {
    s.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .map(|l| l.trim_matches(',').trim().to_string())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The occurrences of the events in one calendar object between `from` and `to`, in local time.
/// Cancelled ones are left out; an event spanning days is placed on its first day. `me` is the
/// account's user: an invitation it declined is marked.
pub fn events_from_ics(
    ics: &str,
    calendar: &str,
    from: NaiveDate,
    to: NaiveDate,
    me: &str,
) -> Vec<SourceEvent> {
    let paired = crate::ics::unfoldable(ics);
    let Ok(cal) = ICalendar::parse(paired.as_deref().unwrap_or(ics)) else {
        return Vec::new();
    };
    let expanded = unfold_until(&cal, to);
    let mut events = Vec::new();
    for occurrence in expanded.events {
        let Some(comp) = cal.component_by_id(occurrence.comp_id) else {
            continue;
        };
        if comp.component_type != ICalendarComponentType::VEvent {
            continue;
        }
        let cancelled = comp
            .property(&ICalendarProperty::Status)
            .and_then(|s| s.values.first())
            .is_some_and(|v| matches!(v, ICalendarValue::Status(ICalendarStatus::Cancelled)));
        if cancelled {
            continue;
        }
        let all_day = comp
            .property(&ICalendarProperty::Dtstart)
            .and_then(|p| p.values.first())
            .is_some_and(|v| matches!(v, ICalendarValue::PartialDateTime(d) if d.hour.is_none()));
        let start = local(occurrence.start);
        let end = match occurrence.end {
            TimeOrDelta::Time(t) => local(t),
            TimeOrDelta::Delta(d) => start + d,
        };
        let date = start.date();
        // all-day ends are exclusive: an event of one day ends the next morning
        let last = if all_day {
            end.date().pred_opt().unwrap_or(date).max(date)
        } else {
            end.date()
        };
        // one that began earlier still counts while it lasts
        if last < from || date > to {
            continue;
        }
        let text = |p: &ICalendarProperty| {
            comp.property(p)
                .and_then(|s| s.values.first())
                .and_then(|v| v.as_text())
                .unwrap_or_default()
                .to_string()
        };
        let title = text(&ICalendarProperty::Summary);
        let alarms = cal
            .alarms_for_id(occurrence.comp_id)
            .filter_map(alarm_minutes)
            .collect();
        events.push(SourceEvent {
            uid: comp.uid().unwrap_or_default().to_string(),
            calendar: calendar.to_string(),
            title,
            date,
            all_day,
            start: (!all_day).then(|| start.format("%H:%M").to_string()),
            end: (!all_day).then(|| end.format("%H:%M").to_string()),
            end_date: (last > date).then_some(last),
            reminders: alarms,
            place: text(&ICalendarProperty::Location),
            declined: declined(comp, me),
        });
    }
    events.sort_by(|a, b| (a.date, &a.start).cmp(&(b.date, &b.start)));
    events
}

/// Minutes before the start of an alarm that counts from the start; `None` for one at a fixed time
/// or counting from the end.
fn alarm_minutes(alarm: &ICalendarComponent) -> Option<i64> {
    let trigger = alarm.property(&ICalendarProperty::Trigger)?;
    let related_end = trigger.params.iter().any(|p| {
        p.name == ICalendarParameterName::Related
            && p.value
                .as_text()
                .is_some_and(|v| v.eq_ignore_ascii_case("END"))
    });
    if related_end {
        return None;
    }
    match trigger.values.first()? {
        ICalendarValue::Duration(d) => Some(-d.to_time_delta()?.num_minutes()),
        _ => None,
    }
}

/// Whether `me` (an e-mail address) declined this invitation.
fn declined(comp: &ICalendarComponent, me: &str) -> bool {
    if !me.contains('@') {
        return false;
    }
    comp.properties(&ICalendarProperty::Attendee).any(|a| {
        let mine = a.values.first().and_then(|v| v.as_text()).is_some_and(|v| {
            v.trim_start_matches("mailto:")
                .trim_start_matches("MAILTO:")
                .eq_ignore_ascii_case(me)
        });
        mine && a.params.iter().any(|p| {
            matches!(
                p.value,
                ICalendarParameterValue::Partstat(ICalendarParticipationStatus::Declined)
            )
        })
    })
}

/// The birthday of a contact, if its card has one (`BDAY`, with or without year).
pub fn birthday_from_vcard(vcf: &str) -> Option<SourceBirthday> {
    let card = VCard::parse(vcf).ok()?;
    let text = |p: &VCardProperty| {
        card.property(p)
            .and_then(|e| e.values.first())
            .and_then(|v| match v {
                VCardValue::Text(t) => Some(t.trim().to_string()),
                _ => None,
            })
            .filter(|t| !t.is_empty())
    };
    let date = match card.property(&VCardProperty::Bday)?.values.first()? {
        VCardValue::PartialDateTime(d) => date_of(d)?,
        VCardValue::Text(t) => t.trim().to_string(),
        _ => return None,
    };
    let name = text(&VCardProperty::Fn)?;
    let uid = card
        .uid()
        .map(String::from)
        .unwrap_or_else(|| format!("{name}@{date}"));
    Some(SourceBirthday { uid, name, date })
}

/// `yyyy-MM-dd`, or `--MM-dd` without a year.
fn date_of(d: &PartialDateTime) -> Option<String> {
    let (m, day) = (d.month?, d.day?);
    Some(match d.year {
        Some(y) => format!("{y:04}-{m:02}-{day:02}"),
        None => format!("--{m:02}-{day:02}"),
    })
}

/// A moment as seen here: floating times (and dates) stay as written, others move to local time.
fn local(t: DateTime<Tz>) -> NaiveDateTime {
    if t.timezone().is_floating() {
        t.naive_local()
    } else {
        t.with_timezone(&Local).naive_local()
    }
}

/// The start of a day here, as iCalendar UTC (`20261218T230000Z`).
fn utc_stamp(day: NaiveDate) -> String {
    let midnight = day.and_hms_opt(0, 0, 0).unwrap_or_default();
    let utc = midnight
        .and_local_timezone(Local)
        .earliest()
        .map(|t| t.naive_utc())
        .unwrap_or(midnight);
    utc.format("%Y%m%dT%H%M%SZ").to_string()
}

/// `#rrggbb` as Android's signed ARGB, so both sources give the same.
fn argb(color: &str) -> Option<i64> {
    let rgb = u32::from_str_radix(color.strip_prefix('#')?.get(..6)?, 16).ok()?;
    Some(i64::from((0xff00_0000 | rgb) as i32))
}

fn last_segment(address: &str) -> String {
    address
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(address)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, day).unwrap()
    }

    fn cal(body: &str) -> String {
        format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\n{body}END:VCALENDAR\r\n")
    }

    #[test]
    fn a_weekly_series_unfolds_with_exceptions_and_a_moved_occurrence() {
        let ics = cal(
            "BEGIN:VEVENT\r\nUID:sync\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Projekt-Sync\r\n\
             DTSTART:20261130T100000\r\nDTEND:20261130T110000\r\nRRULE:FREQ=WEEKLY\r\n\
             EXDATE:20261214T100000\r\nEND:VEVENT\r\n\
             BEGIN:VEVENT\r\nUID:sync\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Projekt-Sync (verschoben)\r\n\
             RECURRENCE-ID:20261221T100000\r\nDTSTART:20261222T140000\r\nDTEND:20261222T150000\r\n\
             END:VEVENT\r\n",
        );
        let events = events_from_ics(&ics, "/cal/arbeit/", d(12, 7), d(12, 28), "");
        let seen: Vec<_> = events
            .iter()
            .map(|e| {
                format!(
                    "{} {} {}",
                    e.date,
                    e.start.as_deref().unwrap_or("-"),
                    e.title
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                "2026-12-07 10:00 Projekt-Sync",
                "2026-12-22 14:00 Projekt-Sync (verschoben)",
                "2026-12-28 10:00 Projekt-Sync",
            ]
        );
        assert!(
            events
                .iter()
                .all(|e| e.uid == "sync" && e.calendar == "/cal/arbeit/")
        );
    }

    #[test]
    fn a_series_is_unfolded_only_as_far_as_needed() {
        // without an end: a birthday since 1950, and a weekly one whose far occurrence was moved here
        let ics = cal(
            "BEGIN:VEVENT\r\nUID:geb\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Geburtstag\r\n\
             DTSTART;VALUE=DATE:19501220\r\nRRULE:FREQ=YEARLY\r\nEND:VEVENT\r\n\
             BEGIN:VEVENT\r\nUID:yoga\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Yoga\r\n\
             DTSTART:20270601T180000\r\nDURATION:PT1H\r\nRRULE:FREQ=WEEKLY\r\nEND:VEVENT\r\n\
             BEGIN:VEVENT\r\nUID:yoga\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Yoga (vorgezogen)\r\n\
             RECURRENCE-ID:20270608T180000\r\nDTSTART:20261221T180000\r\nDURATION:PT1H\r\n\
             END:VEVENT\r\n",
        );
        let parsed = ICalendar::parse(&ics).unwrap();
        assert!(unfold_until(&parsed, d(12, 31)).events.len() < 100);
        let titles: Vec<_> = events_from_ics(&ics, "c", d(12, 14), d(12, 31), "")
            .into_iter()
            .map(|e| format!("{} {}", e.date, e.title))
            .collect();
        assert_eq!(
            titles,
            ["2026-12-20 Geburtstag", "2026-12-21 Yoga (vorgezogen)"]
        );
        // a series that ends earlier, or counts, keeps its own end
        for rule in ["UNTIL=20261216T235959Z", "COUNT=2"] {
            let ics = cal(&format!(
                "BEGIN:VEVENT\r\nUID:k\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Kurs\r\n\
                 DTSTART:20261215T100000\r\nRRULE:FREQ=DAILY;{rule}\r\nEND:VEVENT\r\n"
            ));
            assert_eq!(events_from_ics(&ics, "c", d(12, 1), d(12, 31), "").len(), 2);
        }
    }

    #[test]
    fn all_day_events_end_on_their_last_day_and_cancelled_ones_are_left_out() {
        let ics = cal(
            "BEGIN:VEVENT\r\nUID:muell\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Müllabfuhr\r\n\
             DTSTART;VALUE=DATE:20261219\r\nDTEND;VALUE=DATE:20261220\r\nEND:VEVENT\r\n\
             BEGIN:VEVENT\r\nUID:urlaub\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Urlaub\r\n\
             DTSTART;VALUE=DATE:20261221\r\nDTEND;VALUE=DATE:20261224\r\nEND:VEVENT\r\n\
             BEGIN:VEVENT\r\nUID:weg\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Abgesagt\r\n\
             STATUS:CANCELLED\r\nDTSTART:20261219T090000\r\nDTEND:20261219T100000\r\nEND:VEVENT\r\n",
        );
        let events = events_from_ics(&ics, "c", d(12, 14), d(12, 31), "");
        assert_eq!(events.len(), 2);
        assert!(events[0].all_day && events[0].end_date.is_none());
        assert_eq!(events[1].title, "Urlaub");
        assert_eq!(events[1].end_date, Some(d(12, 23)));
    }

    #[test]
    fn times_in_utc_are_shown_in_local_time() {
        let ics = cal(
            "BEGIN:VEVENT\r\nUID:call\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Call\r\n\
             DTSTART:20261218T120000Z\r\nDTEND:20261218T123000Z\r\nEND:VEVENT\r\n",
        );
        let events = events_from_ics(&ics, "c", d(12, 17), d(12, 19), "");
        let expected = chrono::Utc
            .with_ymd_and_hms(2026, 12, 18, 12, 0, 0)
            .unwrap()
            .with_timezone(&Local)
            .format("%H:%M")
            .to_string();
        assert_eq!(events[0].start.as_deref(), Some(expected.as_str()));
    }

    #[test]
    fn a_card_gives_its_addresses_on_one_line() {
        let found = addresses_from_vcard(
            "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Dr. Berg\r\nORG:Praxis Berg;Zahnmedizin\r\n\
             ADR;TYPE=work:;;Marktplatz 1;Bremen;;28195;\r\n\
             ADR;TYPE=home:;Hinterhaus;Lange Str. 5\\nAufgang B;Oldenburg;;26122;Deutschland\r\n\
             END:VCARD\r\n",
        );
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[0].name, "Dr. Berg");
        assert_eq!(found[0].organization, "Praxis Berg");
        assert_eq!(found[0].address, "Marktplatz 1, 28195 Bremen");
        assert_eq!(
            found[1].address,
            "Lange Str. 5, Aufgang B, Hinterhaus, 26122 Oldenburg, Deutschland"
        );
        assert!(
            addresses_from_vcard("BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Ohne\r\nEND:VCARD\r\n")
                .is_empty()
        );
    }

    #[test]
    fn birthdays_come_with_or_without_year() {
        let lea = birthday_from_vcard(
            "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:urn:uuid:lea\r\nFN:Lea Meier\r\nBDAY:19901220\r\nEND:VCARD\r\n",
        )
        .unwrap();
        assert_eq!(
            (lea.uid.as_str(), lea.name.as_str(), lea.date.as_str()),
            ("urn:uuid:lea", "Lea Meier", "1990-12-20")
        );
        let tom = birthday_from_vcard(
            "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:tom\r\nFN:Tom\r\nBDAY:--0301\r\nEND:VCARD\r\n",
        )
        .unwrap();
        assert_eq!(tom.date, "--03-01");
        assert!(
            birthday_from_vcard("BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Ohne\r\nEND:VCARD\r\n").is_none()
        );
    }

    #[test]
    fn what_is_typed_becomes_addresses_to_try() {
        assert_eq!(
            addresses(" example.org "),
            ["https://example.org", "https://dav.example.org"]
        );
        assert_eq!(addresses("ich@example.org"), addresses("example.org"));
        assert_eq!(addresses("example.org/dav/"), ["https://example.org/dav/"]);
        assert_eq!(
            addresses("https://ich:geheim@dav.example.org/"),
            ["https://dav.example.org/"]
        );
        assert!(addresses("  ").is_empty());
    }

    #[test]
    fn colours_become_android_argb() {
        assert_eq!(argb("#008000"), Some(-16744448));
        assert_eq!(argb("#3f51b5ff"), Some(-12627531));
        assert_eq!(argb("blau"), None);
    }

    use chrono::TimeZone;
}
