//! A round (*Andere fragen*, `benutzerfuehrung.md`): times the user offered to others, who answered
//! what, and which time suits most. Daylet sends nothing itself and keeps no groups.

use chrono::{NaiveDate, Timelike};

use crate::Draft;

/// Who can when: indices into the round's offers. An empty answer: nothing suits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub name: String,
    pub suits: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    pub id: String,
    pub title: String,
    pub offers: Vec<Draft>,
    pub answers: Vec<Answer>,
}

impl Round {
    /// Enter an answer; the same name again replaces it, however it is written.
    pub fn answer(&mut self, name: &str, suits: &[usize]) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let mut suits: Vec<usize> = suits
            .iter()
            .copied()
            .filter(|i| *i < self.offers.len())
            .collect();
        suits.sort_unstable();
        suits.dedup();
        let known = self
            .answers
            .iter_mut()
            .find(|a| a.name.to_lowercase() == name.to_lowercase());
        match known {
            Some(a) => a.suits = suits,
            None => self.answers.push(Answer {
                name: name.into(),
                suits,
            }),
        }
    }

    /// Who can at offer `i`.
    pub fn names(&self, i: usize) -> Vec<&str> {
        self.answers
            .iter()
            .filter(|a| a.suits.contains(&i))
            .map(|a| a.name.as_str())
            .collect()
    }

    /// The offers that suit most; none as long as nothing suits anybody.
    pub fn best(&self) -> Vec<usize> {
        let counts: Vec<usize> = (0..self.offers.len())
            .map(|i| self.names(i).len())
            .collect();
        let most = counts.iter().copied().max().unwrap_or(0);
        if most == 0 {
            return Vec::new();
        }
        (0..counts.len()).filter(|i| counts[*i] == most).collect()
    }

    /// Whether an offer lies on `day` between the minutes `from` and `until`.
    pub fn touches(&self, day: NaiveDate, from: u32, until: u32) -> bool {
        self.offers.iter().any(|o| {
            if day < o.first || day > o.last {
                return false;
            }
            if o.all_day {
                return true;
            }
            let minute = |t: chrono::NaiveTime| t.hour() * 60 + t.minute();
            let start = if day == o.first { minute(o.from) } else { 0 };
            let end = if day == o.last {
                minute(o.until)
            } else {
                24 * 60
            };
            start < until && end > from
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 1, d).unwrap()
    }

    fn offer(d: u32, from: u32, until: u32) -> Draft {
        let t = |h| NaiveTime::from_hms_opt(h, 0, 0).unwrap();
        Draft {
            first: day(d),
            last: if until < from { day(d + 1) } else { day(d) },
            from: t(from),
            until: t(until),
            all_day: false,
        }
    }

    fn round() -> Round {
        Round {
            id: "r".into(),
            title: "Spieleabend".into(),
            offers: vec![offer(4, 18, 21), offer(7, 19, 22), offer(8, 21, 1)],
            answers: Vec::new(),
        }
    }

    #[test]
    fn the_offer_that_suits_most() {
        let mut r = round();
        assert!(r.best().is_empty());
        r.answer("Jonas", &[1, 2]);
        assert_eq!(r.best(), [1, 2]);
        r.answer(" Mira ", &[1, 0, 1, 9]);
        assert_eq!(r.answers[1].name, "Mira");
        assert_eq!(r.answers[1].suits, [0, 1]);
        assert_eq!(r.best(), [1]);
        assert_eq!(r.names(1), ["Jonas", "Mira"]);
        // nothing suits is an answer, too
        r.answer("Tom", &[]);
        assert_eq!(r.answers.len(), 3);
    }

    #[test]
    fn the_same_name_replaces_its_answer() {
        let mut r = round();
        r.answer("Mira", &[0]);
        r.answer("mira", &[2]);
        r.answer("  ", &[0]);
        assert_eq!(r.answers.len(), 1);
        assert_eq!(r.names(2), ["Mira"]);
    }

    #[test]
    fn offers_are_known_on_their_day() {
        let mut r = round();
        assert!(r.touches(day(4), 18 * 60, 24 * 60));
        assert!(!r.touches(day(4), 12 * 60, 18 * 60));
        assert!(!r.touches(day(5), 0, 24 * 60));
        // past midnight
        assert!(r.touches(day(9), 0, 60) && !r.touches(day(9), 60, 24 * 60));
        r.offers[0].all_day = true;
        assert!(r.touches(day(4), 8 * 60, 9 * 60));
    }
}
