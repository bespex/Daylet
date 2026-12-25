//! Types and suggestions (`app-beschreibung.md` §3 and §5).
//!
//! A type is a kind of event with its usual preparations („Reise → Tickets prüfen, Koffer
//! packen“). Daylet recognises an event by keywords in its title, by its calendar or as a birthday
//! from the contacts, and then suggests the type's preparations. Nothing comes into being without
//! consent: the chip of the event asks first ([`crate::chip`]).

use std::collections::HashSet;

use crate::{Lead, Occurrence, OccurrenceKey, Origin, Preparation};

/// One preparation a type brings along.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypePreparation {
    pub title: String,
    pub lead: Lead,
}

impl TypePreparation {
    pub fn new(title: impl Into<String>, lead: Lead) -> Self {
        Self {
            title: title.into(),
            lead,
        }
    }
}

/// How a type recognises its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cue {
    /// The title contains this word, case-insensitive; also inside compounds („Arzt“ in
    /// „Zahnarzt“).
    Keyword(String),
    /// The event is in this calendar (address of the collection).
    Calendar(String),
    /// The event is a birthday from the contacts.
    Birthday,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventType {
    pub id: String,
    pub name: String,
    pub cues: Vec<Cue>,
    pub preparations: Vec<TypePreparation>,
}

/// Why Daylet thinks a type fits: shown on the suggestion („erkannt über Kontakte“).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    Contacts,
    Calendar(String),
    Keyword(String),
}

/// The type that fits `occ`, and why. Birthdays first, then calendars, then keywords; within each,
/// the first type in the list wins.
pub fn recognise<'a>(occ: &Occurrence, types: &'a [EventType]) -> Option<(&'a EventType, Reason)> {
    let by = |pick: &dyn Fn(&Cue) -> Option<Reason>| {
        types
            .iter()
            .find_map(|t| t.cues.iter().find_map(pick).map(|r| (t, r)))
    };
    let title = occ.title.to_lowercase();
    by(&|c| match (c, &occ.origin) {
        (Cue::Birthday, Origin::Contacts) => Some(Reason::Contacts),
        _ => None,
    })
    .or_else(|| {
        by(&|c| match (c, &occ.origin) {
            (Cue::Calendar(want), Origin::Calendar(have)) if want == have => {
                Some(Reason::Calendar(want.clone()))
            }
            _ => None,
        })
    })
    .or_else(|| {
        by(&|c| match c {
            Cue::Keyword(k) if !k.trim().is_empty() && title.contains(&k.trim().to_lowercase()) => {
                Some(Reason::Keyword(k.trim().to_string()))
            }
            _ => None,
        })
    })
}

/// The preparations at `chosen` (indices into `offers`) for one occurrence. Unknown indices are
/// skipped; an empty choice gives nothing.
pub fn accept(
    occurrence: &OccurrenceKey,
    offers: &[TypePreparation],
    chosen: &[usize],
) -> Vec<Preparation> {
    let mut seen = HashSet::new();
    chosen
        .iter()
        .filter(|&&i| seen.insert(i))
        .filter_map(|&i| offers.get(i))
        .map(|tp| {
            Preparation::new(
                preparation_id(occurrence, &tp.title),
                occurrence.clone(),
                tp.title.clone(),
                tp.lead,
            )
        })
        .collect()
}

/// The fixed id of a preparation: from the event's UID, the day of the occurrence and the title, so
/// two devices create the same one (`umsetzung.md` §3.3).
pub fn preparation_id(occurrence: &OccurrenceKey, title: &str) -> String {
    let slug: String = title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    format!("{}@{}#{}", occurrence.uid, occurrence.day, slug)
}

/// Whether to ask in passing „Für jeden ‚…‘ merken?“: the occurrence has preparations and no type
/// recognises it yet.
pub fn offers_type(occ: &Occurrence, preparations: &[Preparation], types: &[EventType]) -> bool {
    preparations.iter().any(|p| p.occurrence == occ.key) && recognise(occ, types).is_none()
}

/// *Als Typ merken*: a type named after the event, recognised by its title, with the
/// occurrence's preparations and their leads.
pub fn type_from_event(
    id: impl Into<String>,
    occ: &Occurrence,
    preparations: &[Preparation],
) -> EventType {
    EventType {
        id: id.into(),
        name: occ.title.clone(),
        cues: vec![Cue::Keyword(occ.title.clone())],
        preparations: preparations
            .iter()
            .filter(|p| p.occurrence == occ.key)
            .map(|p| TypePreparation::new(p.title.clone(), p.lead))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::When;
    use chrono::NaiveDate;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn occ(uid: &str, day: u32, title: &str, origin: Origin) -> Occurrence {
        Occurrence {
            key: OccurrenceKey::new(uid, d(day)),
            title: title.into(),
            when: When::AllDay,
            origin,
            ends: None,
            absence: Default::default(),
            paused: false,
        }
    }

    fn cal(name: &str) -> Origin {
        Origin::Calendar(name.into())
    }

    fn types() -> Vec<EventType> {
        vec![
            EventType {
                id: "t-bday".into(),
                name: "Geburtstag".into(),
                cues: vec![Cue::Birthday, Cue::Keyword("Geburtstag".into())],
                preparations: vec![
                    TypePreparation::new("Geschenk besorgen", Lead::OneWeek),
                    TypePreparation::new("Glückwunsch vorbereiten", Lead::SameDay),
                ],
            },
            EventType {
                id: "t-doc".into(),
                name: "Arzttermin".into(),
                cues: vec![Cue::Keyword("Arzt".into()), Cue::Keyword("Vorsorge".into())],
                preparations: vec![TypePreparation::new(
                    "Versichertenkarte einstecken",
                    Lead::SameDay,
                )],
            },
            EventType {
                id: "t-trash".into(),
                name: "Müllabfuhr".into(),
                cues: vec![Cue::Calendar("abfuhr".into()), Cue::Keyword("Müll".into())],
                preparations: vec![TypePreparation::new(
                    "Tonne an die Straße stellen",
                    Lead::DayBefore,
                )],
            },
            EventType {
                id: "t-empty".into(),
                name: "Leer".into(),
                cues: vec![Cue::Keyword("Leer".into())],
                preparations: vec![],
            },
        ]
    }

    #[test]
    fn keywords_match_inside_compounds_and_ignore_case() {
        let t = types();
        let (ty, reason) = recognise(&occ("a", 18, "ZAHNARZT Dr. Weber", cal("p")), &t).unwrap();
        assert_eq!(ty.id, "t-doc");
        assert_eq!(reason, Reason::Keyword("Arzt".into()));
    }

    #[test]
    fn birthdays_from_contacts_come_first() {
        let t = types();
        let (ty, reason) = recognise(&occ("lea", 19, "Lea", Origin::Contacts), &t).unwrap();
        assert_eq!(ty.id, "t-bday");
        assert_eq!(reason, Reason::Contacts);
    }

    #[test]
    fn a_calendar_beats_a_keyword() {
        let t = types();
        // „Arzt“ would match too, but the bin calendar is the stronger cue
        let (ty, reason) =
            recognise(&occ("x", 17, "Arztpraxis Papier", cal("abfuhr")), &t).unwrap();
        assert_eq!(ty.id, "t-trash");
        assert_eq!(reason, Reason::Calendar("abfuhr".into()));
    }

    #[test]
    fn nothing_fits() {
        assert!(recognise(&occ("x", 17, "Kurzes Telefonat", cal("p")), &types()).is_none());
    }

    #[test]
    fn accepting_creates_the_chosen_preparations_with_their_leads() {
        let (t, key) = (types(), OccurrenceKey::new("lea", d(19)));
        let preps = accept(&key, &t[0].preparations, &[1, 0, 1, 9]);
        let got: Vec<(&str, Lead)> = preps.iter().map(|p| (p.title.as_str(), p.lead)).collect();
        assert_eq!(
            got,
            [
                ("Glückwunsch vorbereiten", Lead::SameDay),
                ("Geschenk besorgen", Lead::OneWeek)
            ]
        );
        assert_eq!(preps[1].id, "lea@2026-12-19#geschenk-besorgen");
        assert!(preps.iter().all(|p| !p.done && p.intended.is_none()));
        assert!(accept(&key, &t[0].preparations, &[]).is_empty());
    }

    #[test]
    fn ids_are_stable_and_plain() {
        let k = OccurrenceKey::new("uid-1", d(24));
        assert_eq!(
            preparation_id(&k, "Versichertenkarte & Befund einstecken!"),
            "uid-1@2026-12-24#versichertenkarte-befund-einstecken"
        );
        assert_eq!(
            preparation_id(&k, "Glückwunsch"),
            "uid-1@2026-12-24#glückwunsch"
        );
    }

    #[test]
    fn learning_a_type_in_passing() {
        let t = types();
        let dinner = occ("dinner", 21, "Jahresabschluss-Essen", cal("p"));
        let preps = vec![Preparation::new(
            "w",
            dinner.key.clone(),
            "Wichtelgeschenk einpacken",
            Lead::ThreeDays,
        )];
        assert!(!offers_type(&dinner, &[], &t), "no preparation yet");
        assert!(offers_type(&dinner, &preps, &t));

        let learned = type_from_event("t-new", &dinner, &preps);
        assert_eq!(learned.name, "Jahresabschluss-Essen");
        assert_eq!(
            learned.preparations,
            [TypePreparation::new(
                "Wichtelgeschenk einpacken",
                Lead::ThreeDays
            )]
        );
        let mut t = t;
        t.push(learned);
        assert!(!offers_type(&dinner, &preps, &t), "now it is known");

        // next year's dinner is recognised by its title
        let next = occ("dinner2", 28, "Jahresabschluss-Essen", cal("p"));
        assert_eq!(recognise(&next, &t).unwrap().0.id, "t-new");
    }

    #[test]
    fn blank_keywords_match_nothing() {
        let t = vec![EventType {
            id: "t".into(),
            name: "Alles".into(),
            cues: vec![Cue::Keyword("  ".into())],
            preparations: vec![TypePreparation::new("x", Lead::SameDay)],
        }];
        assert!(recognise(&occ("a", 17, "Irgendwas", cal("p")), &t).is_none());
    }
}
