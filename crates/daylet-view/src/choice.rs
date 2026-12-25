//! Which calendars count here. The choice is shared by the devices, by the address of the calendar.
//! Two things belong to one device alone: calendars only the phone has (`android:3`), and what to do
//! if the shared choice names none of the calendars there are (another account): then all count,
//! instead of an empty day.

use daylet_store::{Record, Settings};

use crate::{Data, State};

/// Calendars only on this device that do not count; there once the device syncs.
const OFF: &str = "device.calendars.off";

/// Only on this phone: no other device knows this address.
fn is_local(address: &str) -> bool {
    address.starts_with("android:")
}

/// The same collection, however its address is written.
pub(crate) fn same(a: &str, b: &str) -> bool {
    let plain = |s: &str| {
        s.trim_end_matches('/')
            .replace("%40", "@")
            .to_ascii_lowercase()
    };
    a == b || plain(a) == plain(b)
}

fn has(list: &[String], address: &str) -> bool {
    list.iter().any(|a| same(a, address))
}

impl State {
    fn off(&self) -> Option<Vec<String>> {
        let kept = self.store.as_ref().and_then(|s| s.meta(OFF).ok()?);
        kept.and_then(|s| serde_json::from_str(&s).ok())
    }

    fn keep_off(&self, off: &[String]) -> Result<(), String> {
        let json = serde_json::to_string(off).map_err(|e| e.to_string())?;
        match &self.store {
            Some(s) => Ok(s.set_meta(OFF, &json)?),
            None => Ok(()),
        }
    }

    /// The addresses of the calendars that count; empty: all of them.
    pub(crate) fn counting(&self) -> Vec<String> {
        let chosen = &self.settings.calendars;
        let there: Vec<&str> = self
            .source
            .calendars
            .iter()
            .map(|c| c.address.as_str())
            .collect();
        if there.is_empty() {
            return chosen.clone();
        }
        let off = self.off();
        let own = |a: &str| off.is_some() && is_local(a);
        let known = there.iter().any(|a| !own(a) && has(chosen, a));
        let counts = |a: &str| match &off {
            Some(off) if is_local(a) => !has(off, a),
            _ => !known || has(chosen, a),
        };
        let list: Vec<String> = there
            .iter()
            .filter(|a| counts(a))
            .map(|a| a.to_string())
            .collect();
        if list.len() == there.len() {
            return Vec::new();
        }
        if list.is_empty() {
            // not „all“
            return vec![String::new()];
        }
        list
    }

    /// The calendars that rest while the user is free, as this device writes their addresses.
    pub(crate) fn resting(&self) -> Vec<String> {
        let paused = &self.settings.paused;
        self.source
            .calendars
            .iter()
            .map(|c| &c.address)
            .filter(|a| has(paused, a))
            .cloned()
            .collect()
    }
}

impl Data {
    /// Let a calendar count or not (*Kalender, die zählen*).
    pub fn choose_calendar(&self, address: &str, chosen: bool) -> Result<(), String> {
        let mut st = self.state();
        let off = st.off();
        let there: Vec<String> = st
            .source
            .calendars
            .iter()
            .map(|c| c.address.clone())
            .collect();
        let counting = st.counting();
        let mut now: Vec<String> = there
            .iter()
            .filter(|a| counting.is_empty() || counting.contains(a))
            .cloned()
            .collect();
        now.retain(|a| !same(a, address));
        if chosen {
            now.push(address.to_string());
        }
        if now.is_empty() {
            return Err("at least one calendar must count".into());
        }
        if let Some(mut off) = off
            && is_local(address)
        {
            off.retain(|a| a != address);
            if !chosen {
                off.push(address.to_string());
            }
            st.keep_off(&off)?;
            st.unfold();
            return Ok(());
        }
        let shared = |a: &&String| st.off().is_none() || !is_local(a);
        let all: Vec<&String> = there.iter().filter(shared).collect();
        let list: Vec<String> = now.iter().filter(shared).cloned().collect();
        if list.is_empty() {
            return Err("at least one shared calendar must count".into());
        }
        // all of them again: keep it open for calendars yet to come
        let settings = Settings {
            calendars: if all.iter().all(|a| has(&list, a)) {
                Vec::new()
            } else {
                list
            },
            ..st.settings.clone()
        };
        st.save(Record::Settings(settings.clone()))?;
        st.settings = settings;
        st.unfold();
        Ok(())
    }

    /// Before the first sync: the choice among calendars only this device has stays with it.
    pub fn prepare_sync(&self) -> Result<(), String> {
        let mut st = self.state();
        if st.off().is_some() {
            return Ok(());
        }
        let counting = st.counting();
        let off: Vec<String> = st
            .source
            .calendars
            .iter()
            .map(|c| c.address.clone())
            .filter(|a| is_local(a) && !counting.is_empty() && !counting.contains(a))
            .collect();
        st.keep_off(&off)?;
        if st.settings.calendars.iter().any(|a| is_local(a)) {
            let mut settings = st.settings.clone();
            settings.calendars.retain(|a| !is_local(a));
            st.save(Record::Settings(settings.clone()))?;
            st.settings = settings;
        }
        st.unfold();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Events;
    use chrono::NaiveDate;
    use daylet_store::Store;

    const DAV: &str = "https://dav.example.org/anna%40example.org/privat/";

    fn phone() -> Data {
        let day = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let data = Data::with_store(Store::in_memory().unwrap(), day, Events::Phone).unwrap();
        let json = format!(
            r#"{{"from":"2026-12-14","to":"2027-01-31","events":[],"calendars":[
              {{"address":"{DAV}","name":"Privat"}},
              {{"address":"https://dav.example.org/anna%40example.org/arbeit/","name":"Arbeit"}},
              {{"address":"android:3","name":"Handy"}},{{"address":"android:4","name":"Alt"}}]}}"#
        );
        data.set_phone(&json).unwrap();
        data
    }

    fn on(data: &Data) -> Vec<String> {
        let all = data.calendars().calendars;
        let on = all.into_iter().filter(|c| c.chosen);
        on.map(|c| c.calendar.name).collect()
    }

    fn shared(data: &Data, list: &[&str]) {
        let mut st = data.state();
        st.settings.calendars = list.iter().map(|s| s.to_string()).collect();
        st.unfold();
    }

    #[test]
    fn calendars_of_the_phone_keep_their_choice_when_it_syncs() {
        let data = phone();
        data.choose_calendar("android:4", false).unwrap();
        assert_eq!(on(&data), ["Privat", "Arbeit", "Handy"]);
        data.prepare_sync().unwrap();
        assert_eq!(on(&data), ["Privat", "Arbeit", "Handy"]);
        assert!(data.state().settings.calendars.iter().all(|a| !is_local(a)));
        // the desktop chose, and writes the address in its own way
        shared(&data, &["https://dav.example.org/anna@example.org/privat"]);
        assert_eq!(on(&data), ["Privat", "Handy"]);
        data.choose_calendar("android:3", false).unwrap();
        data.choose_calendar("android:4", true).unwrap();
        assert_eq!(on(&data), ["Privat", "Alt"]);
        assert_eq!(data.state().settings.calendars.len(), 1);
    }

    #[test]
    fn a_choice_that_names_nothing_here_empties_nothing() {
        let data = phone();
        data.prepare_sync().unwrap();
        shared(&data, &["https://other.example.org/x/"]);
        assert_eq!(on(&data).len(), 4);
        data.choose_calendar(DAV, false).unwrap();
        assert_eq!(on(&data), ["Arbeit", "Handy", "Alt"]);
    }
}
