//! Finding an event again (`app-beschreibung.md` §6): by its title, its place or what is to be
//! prepared for it. Every word that was typed has to be found; how it is written (umlauts, capitals)
//! does not matter, and a small slip only counts when nothing fits exactly.

use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime};

use crate::place::words;
use crate::{Occurrence, OccurrenceKey, Preparation};

/// How many hits each part shows at most.
pub const MOST: usize = 40;

/// An event to look through, with where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub occurrence: Occurrence,
    pub place: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub entry: Entry,
    /// The preparation that was found, when the event itself was not.
    pub preparation: Option<String>,
    /// For a series that goes on: the last time it was on.
    pub last: Option<NaiveDate>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// Going on or still to come, the next one first.
    pub coming: Vec<Hit>,
    /// Over, the last one first.
    pub past: Vec<Hit>,
    /// There are more than [`MOST`] of one kind.
    pub more: bool,
}

/// What was typed, ready to compare.
#[derive(Debug, Clone)]
pub struct Query(Vec<String>);

/// How well something fits; the better one is smaller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fit {
    Written,
    /// With a slip in at least one word.
    Slip,
}

impl Query {
    /// Nothing for less than two letters: that would find everything.
    pub fn new(typed: &str) -> Option<Self> {
        let words = words(typed);
        (words.iter().map(|w| w.chars().count()).sum::<usize>() >= 2).then_some(Self(words))
    }

    /// Whether every word is in one of the texts.
    pub fn fits(&self, texts: &[&str]) -> Option<Fit> {
        let there: Vec<String> = texts.iter().flat_map(|t| words(t)).collect();
        self.0
            .iter()
            .map(|w| there.iter().filter_map(|t| word_fits(w, t)).min())
            .try_fold(Fit::Written, |worst, fit| fit.map(|f| worst.max(f)))
    }
}

/// A word begins as it was typed, holds it („arzt“ in „Zahnarzt“), or almost begins so.
fn word_fits(typed: &str, word: &str) -> Option<Fit> {
    let length = typed.chars().count();
    if word.starts_with(typed) || length >= 3 && word.contains(typed) {
        return Some(Fit::Written);
    }
    // a digit is meant as it is; in short words a slip makes another word
    let slips = match length {
        _ if typed.contains(|c: char| c.is_ascii_digit()) => 0,
        0..=4 => 0,
        5..=8 => 1,
        _ => 2,
    };
    (slips > 0 && slips_to_a_beginning(typed, word) <= slips).then_some(Fit::Slip)
}

/// The fewest slips (a letter wrong, missing, too many, or two swapped) from `typed` to any
/// beginning of `word`.
fn slips_to_a_beginning(typed: &str, word: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (typed.chars().collect(), word.chars().collect());
    let mut rows: Vec<Vec<usize>> = vec![(0..=b.len()).collect()];
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let wrong = rows[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let mut best = wrong.min(rows[i - 1][j] + 1).min(row[j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            row.push(best);
        }
        rows.push(row);
    }
    rows[a.len()].iter().copied().min().unwrap_or(a.len())
}

/// The events that fit, a series only once: with its next time, or its last one when it is over.
pub fn search(
    query: &Query,
    entries: &[Entry],
    preparations: &[Preparation],
    now: NaiveDateTime,
) -> Found {
    let mut prepared: HashMap<&OccurrenceKey, Vec<&str>> = HashMap::new();
    for p in preparations {
        prepared.entry(&p.occurrence).or_default().push(&p.title);
    }
    let mut hits: Vec<(Fit, Hit)> = entries
        .iter()
        .filter_map(|e| {
            let itself = query.fits(&[&e.occurrence.title, &e.place]);
            let by_preparation = prepared
                .get(&e.occurrence.key)
                .into_iter()
                .flatten()
                .filter_map(|p| query.fits(&[p, &e.occurrence.title]).map(|f| (f, *p)))
                .min_by_key(|(f, _)| *f);
            let (fit, preparation) = match (itself, by_preparation) {
                (Some(f), Some((better, p))) if better < f => (better, Some(p)),
                (Some(f), _) => (f, None),
                (None, Some((f, p))) => (f, Some(p)),
                (None, None) => return None,
            };
            let hit = Hit {
                entry: e.clone(),
                preparation: preparation.map(str::to_string),
                last: None,
            };
            Some((fit, hit))
        })
        .collect();
    let best = hits.iter().map(|(f, _)| *f).min();
    hits.retain(|(f, _)| Some(*f) == best);

    let start = |h: &Hit| h.entry.occurrence.starts_at();
    let (mut coming, mut past): (Vec<Hit>, Vec<Hit>) = hits
        .into_iter()
        .map(|(_, h)| h)
        .partition(|h| h.entry.occurrence.ends_at() > now);
    coming.sort_by_key(start);
    past.sort_by_key(|h| std::cmp::Reverse(start(h)));

    let uid = |h: &Hit| h.entry.occurrence.key.uid.clone();
    let mut series: HashMap<String, NaiveDate> = HashMap::new();
    past.retain(|h| {
        let new = !series.contains_key(&uid(h));
        series
            .entry(uid(h))
            .or_insert_with(|| h.entry.occurrence.day());
        new
    });
    let mut goes_on = std::collections::HashSet::new();
    coming.retain(|h| goes_on.insert(uid(h)));
    for h in &mut coming {
        h.last = series.get(&uid(h)).copied();
    }
    past.retain(|h| !goes_on.contains(&uid(h)));

    let more = coming.len() > MOST || past.len() > MOST;
    coming.truncate(MOST);
    past.truncate(MOST);
    Found { coming, past, more }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Lead, Origin, When};
    use chrono::NaiveTime;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn at(h: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, 0, 0).unwrap()
    }

    fn entry(uid: &str, date: &str, title: &str, place: &str) -> Entry {
        let when = When::Timed {
            start: at(9),
            end: at(10),
        };
        let key = OccurrenceKey::new(uid, day(date));
        Entry {
            occurrence: Occurrence::new(key, title, when, Origin::default()),
            place: place.into(),
        }
    }

    fn book() -> Vec<Entry> {
        vec![
            entry("z1", "2025-03-04", "Zahnarzt", "Bahnhofstr. 3"),
            entry("z2", "2026-06-10", "Zahnarzt Kontrolle", ""),
            entry("z3", "2027-01-12", "Zahnarzt", "Bahnhofstr. 3"),
            entry("yoga", "2026-12-09", "Yoga", "Halle Süd"),
            entry("yoga", "2026-12-16", "Yoga", "Halle Süd"),
            entry("yoga", "2026-12-30", "Yoga", "Halle Süd"),
            entry("yoga", "2027-01-06", "Yoga", "Halle Süd"),
            entry("m", "2026-12-28", "Essen mit Jörg Müller", ""),
            entry("chor", "2026-05-01", "Chor", ""),
            entry("chor", "2026-05-08", "Chor", ""),
        ]
    }

    fn found(typed: &str) -> (Vec<String>, Vec<String>) {
        let preparation = Preparation {
            id: "p".into(),
            occurrence: OccurrenceKey::new("m", day("2026-12-28")),
            title: "Tisch reservieren".into(),
            lead: Lead::DayBefore,
            done: false,
            intended: None,
        };
        let now = day("2026-12-25").and_time(at(12));
        let f = search(&Query::new(typed).unwrap(), &book(), &[preparation], now);
        let names = |hits: Vec<Hit>| {
            hits.into_iter()
                .map(|h| {
                    let last = h.last.map(|d| format!(" <{d}")).unwrap_or_default();
                    let prep = h.preparation.map(|p| format!(" [{p}]")).unwrap_or_default();
                    format!("{}{last}{prep}", h.entry.occurrence.day())
                })
                .collect()
        };
        (names(f.coming), names(f.past))
    }

    fn list(l: &[&str]) -> Vec<String> {
        l.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_nearest_comes_first_on_both_sides_of_now() {
        let both = (list(&["2027-01-12"]), list(&["2026-06-10", "2025-03-04"]));
        assert_eq!(found("zahnarzt"), both);
        assert_eq!(found("ARZT"), both);
        assert_eq!(found("za"), both);
    }

    #[test]
    fn a_series_is_there_once() {
        assert_eq!(
            found("yoga"),
            (list(&["2026-12-30 <2026-12-16"]), list(&[]))
        );
        assert_eq!(found("chor"), (list(&[]), list(&["2026-05-08"])));
    }

    #[test]
    fn every_word_counts_in_title_or_place() {
        assert_eq!(found("bahnhof zahn").1, list(&["2025-03-04"]));
        assert_eq!(found("zahnarzt yoga"), (list(&[]), list(&[])));
    }

    #[test]
    fn umlauts_and_small_slips_do_not_matter() {
        for typed in ["müller", "mueller", "Muller", "jörg mül", "joerg", "essne"] {
            assert_eq!(found(typed).0, list(&["2026-12-28"]), "{typed}");
        }
        assert_eq!(found("zanharzt").0, list(&["2027-01-12"]));
        assert_eq!(found("bahnhfo 3").0, list(&["2027-01-12"]));
        // a short word is meant as it is, and so is a number
        assert_eq!(found("yogi"), (list(&[]), list(&[])));
        assert_eq!(found("bahnhof 4"), (list(&[]), list(&[])));
    }

    #[test]
    fn a_slip_counts_only_when_nothing_fits_exactly() {
        let mut entries = book();
        entries.push(entry("a", "2027-02-01", "Halle", ""));
        entries.push(entry("b", "2027-02-02", "Kalle", ""));
        let now = day("2026-12-25").and_time(at(12));
        let f = search(&Query::new("kalle").unwrap(), &entries, &[], now);
        assert_eq!(f.coming.len(), 1);
        assert_eq!(f.coming[0].entry.occurrence.title, "Kalle");
    }

    #[test]
    fn a_preparation_leads_to_its_event() {
        let hit = list(&["2026-12-28 [Tisch reservieren]"]);
        assert_eq!(found("tisch").0, hit);
        assert_eq!(found("tisch jörg").0, hit);
    }

    #[test]
    fn one_letter_is_too_little() {
        for typed in ["", " ", "z", "–"] {
            assert!(Query::new(typed).is_none(), "{typed:?}");
        }
    }
}
