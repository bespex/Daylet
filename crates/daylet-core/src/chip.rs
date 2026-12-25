//! The chip on an event (`app-beschreibung.md` §3): it says that Daylet has something to offer here,
//! at most one per event and none where there is nothing special to do.
//!
//! Open, it asks: Daylet recognised a type and never takes it for granted, or it cannot know whether
//! the user is free or away. Settled, it offers what goes with the event.

use std::collections::HashMap;

use chrono::{Days, NaiveDate};

use crate::absence::{ASK_AHEAD, can_answer, worth_asking};
use crate::types::recognise;
use crate::{Absence, Cue, EventType, Occurrence, OccurrenceKey, Reason, TypePreparation, When};

/// What the user has said so far, and what Daylet knows about types.
pub struct Said<'a> {
    pub types: &'a [EventType],
    pub answers: &'a HashMap<OccurrenceKey, Absence>,
    /// Whether the recognised type fits; missing: not said.
    pub fits: &'a HashMap<OccurrenceKey, bool>,
}

/// What an event has of its own that the chip depends on.
#[derive(Debug, Clone, Copy, Default)]
pub struct About<'a> {
    pub place: &'a str,
    /// The user has declined the invitation: nothing to ask.
    pub declined: bool,
    /// It has preparations: someone has thought of it already.
    pub prepared: bool,
    /// One of a series: the next time is set already.
    pub series: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipAction {
    /// What else is on in its time.
    During,
    /// The calendars that rest while the user is free.
    Resting,
    Route,
    /// Find a free time around the birthday.
    Celebrate,
    /// The same again some time later ([`crate::follow`]).
    Follow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chip<'a> {
    /// The type it was recognised as, and why; `None` if only free and away are asked.
    pub kind: Option<(&'a EventType, Reason)>,
    /// Free and away belong to it.
    pub places: bool,
    /// Free and away are still to be said.
    pub asks_absence: bool,
    /// The type is still to be confirmed, with these preparations to choose from.
    pub offers: &'a [TypePreparation],
    pub actions: Vec<ChipAction>,
}

impl Chip<'_> {
    pub fn is_open(&self) -> bool {
        self.asks_absence || !self.offers.is_empty()
    }

    /// Whether its question has come up by `day`: the longest lead of the type has begun, or the
    /// entry begins within [`ASK_AHEAD`] days.
    pub fn is_due(&self, occ: &Occurrence, day: NaiveDate) -> bool {
        let within = |days| {
            day.checked_add_days(Days::new(days))
                .is_none_or(|until| occ.day() <= until)
        };
        let lead = self.offers.iter().map(|p| p.lead.days()).max();
        self.asks_absence && within(ASK_AHEAD) || lead.is_some_and(within)
    }
}

/// The chip of `occ`, if it gets one.
pub fn chip<'a>(
    occ: &Occurrence,
    about: About,
    today: NaiveDate,
    said: &Said<'a>,
) -> Option<Chip<'a>> {
    let over = occ.last_day() < today;
    let answer = said.answers.get(&occ.key).filter(|_| can_answer(occ));
    let fits = said.fits.get(&occ.key).copied();
    let kind = recognise(occ, said.types).filter(|_| fits != Some(false));

    let asks_absence = answer.is_none() && !over && !about.declined && worth_asking(occ);
    let places = answer.is_some() || asks_absence;
    let asks_type =
        fits.is_none() && occ.day() >= today && !occ.paused && !about.declined && !about.prepared;
    let offers = match &kind {
        Some((t, _)) if asks_type => t.preparations.as_slice(),
        _ => &[],
    };

    let mut actions = Vec::new();
    if places && !over {
        actions.push(ChipAction::During);
        if answer.is_some_and(|a| a.free) {
            actions.push(ChipAction::Resting);
        }
    }
    // a link is a video call, there is no way to it
    let place = !about.place.trim().is_empty() && !about.place.contains("://");
    if kind.is_some() && place && !over {
        actions.push(ChipAction::Route);
    }
    let birthday = |t: &EventType| t.cues.contains(&Cue::Birthday);
    if kind.as_ref().is_some_and(|(t, _)| birthday(t)) && !over {
        actions.push(ChipAction::Celebrate);
    }

    // an appointment with somebody; whole days and nights away (bin collection, a trip) are none
    let appointment = matches!(occ.when, When::Timed { .. }) && !occ.is_long();
    let single = !about.series && !about.declined;
    if kind.as_ref().is_some_and(|(t, _)| !birthday(t)) && appointment && single {
        actions.push(ChipAction::Follow);
    }

    let chip = Chip {
        kind,
        places,
        asks_absence,
        offers,
        actions,
    };
    let told = answer.is_some_and(|a| a.free || a.away);
    let of_use = chip.kind.is_some() && !chip.actions.is_empty();
    (chip.is_open() || told || of_use).then_some(chip)
}

/// What else is on in the time of `occ` and not over: what may have to be put off. What rests
/// meanwhile is no trouble.
pub fn during<'a>(
    occ: &Occurrence,
    occurrences: &'a [Occurrence],
    today: NaiveDate,
) -> Vec<&'a Occurrence> {
    let mut found: Vec<&Occurrence> = occurrences
        .iter()
        .filter(|o| o.key != occ.key && !o.paused && o.last_day() >= today)
        .filter(|o| o.starts_at() < occ.ends_at() && o.ends_at() > occ.starts_at())
        .collect();
    found.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Lead, Origin};
    use chrono::NaiveTime;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn occ(title: &str, day: u32, hours: Option<(u32, u32)>) -> Occurrence {
        let t = |h| NaiveTime::from_hms_opt(h, 0, 0).unwrap();
        Occurrence::new(
            OccurrenceKey::new(title, d(day)),
            title,
            match hours {
                None => When::AllDay,
                Some((a, b)) => When::Timed {
                    start: t(a),
                    end: t(b),
                },
            },
            Origin::Calendar("privat".into()),
        )
    }

    fn trip() -> Occurrence {
        let mut o = occ("Reise nach Hamburg", 28, None);
        o.ends = Some((d(30), NaiveTime::MIN));
        o
    }

    fn lea() -> Occurrence {
        let mut o = occ("Lea hat Geburtstag", 19, None);
        o.origin = Origin::Contacts;
        o
    }

    fn types() -> Vec<EventType> {
        let ty = |name: &str, cue, preparations| EventType {
            id: name.into(),
            name: name.into(),
            cues: vec![cue],
            preparations,
        };
        let word = |w: &str| Cue::Keyword(w.into());
        vec![
            ty(
                "Reise",
                word("Reise"),
                vec![
                    TypePreparation::new("Tickets prüfen", Lead::ThreeDays),
                    TypePreparation::new("Koffer packen", Lead::DayBefore),
                ],
            ),
            ty(
                "Arzttermin",
                word("Arzt"),
                vec![TypePreparation::new("Karte einstecken", Lead::SameDay)],
            ),
            ty(
                "Geburtstag",
                Cue::Birthday,
                vec![TypePreparation::new("Geschenk besorgen", Lead::OneWeek)],
            ),
            ty("Leer", word("Leer"), vec![]),
        ]
    }

    #[derive(Default)]
    struct Case<'a> {
        about: About<'a>,
        answer: Option<Absence>,
        fits: Option<bool>,
    }

    /// Whether it is open, the name of its type, how many preparations it offers, its actions.
    type Seen = Option<(bool, Option<String>, usize, Vec<ChipAction>)>;

    fn see(o: &Occurrence, today: u32, case: Case) -> Seen {
        let types = types();
        let answers = case
            .answer
            .map(|a| (o.key.clone(), a))
            .into_iter()
            .collect();
        let fits = case.fits.map(|f| (o.key.clone(), f)).into_iter().collect();
        let said = Said {
            types: &types,
            answers: &answers,
            fits: &fits,
        };
        chip(o, case.about, d(today), &said).map(|c| {
            (
                c.is_open(),
                c.kind.as_ref().map(|(t, _)| t.name.clone()),
                c.offers.len(),
                c.actions.clone(),
            )
        })
    }

    fn said(free: bool, away: bool) -> Option<Absence> {
        Some(Absence { free, away })
    }

    #[test]
    fn a_trip_asks_everything_at_once_and_then_helps() {
        let name = Some("Reise".to_string());
        let open = see(&trip(), 16, Case::default()).unwrap();
        assert_eq!((open.0, open.1, open.2), (true, name.clone(), 2));

        let settled = Case {
            answer: said(true, true),
            fits: Some(true),
            about: About {
                place: "Hamburg",
                ..About::default()
            },
        };
        let actions = vec![ChipAction::During, ChipAction::Resting, ChipAction::Route];
        assert_eq!(
            see(&trip(), 16, settled),
            Some((false, name.clone(), 0, actions))
        );
        // the type is settled, free and away are not
        let half = Case {
            fits: Some(true),
            ..Case::default()
        };
        let half = see(&trip(), 16, half).unwrap();
        assert_eq!((half.0, half.1, half.2), (true, name, 0));
    }

    #[test]
    fn it_does_not_insist() {
        let no = |answer| Case {
            answer,
            fits: Some(false),
            ..Case::default()
        };
        // no journey, neither free nor away
        assert_eq!(see(&trip(), 16, no(said(false, false))), None);
        // no journey, but free: that can still be changed
        let free = see(&trip(), 16, no(said(true, false))).unwrap();
        assert_eq!((free.0, free.1), (false, None));
        let declined = Case {
            about: About {
                declined: true,
                ..About::default()
            },
            ..Case::default()
        };
        assert_eq!(see(&trip(), 16, declined), None);
    }

    #[test]
    fn an_appointment_can_come_again_unless_it_does_so_anyway() {
        let visit = occ("Leerlauf", 17, Some((9, 10)));
        // also when it is over: that is when the next one is made
        for day in [16, 20] {
            let seen = see(&visit, day, Case::default()).unwrap();
            assert_eq!(seen.3, [ChipAction::Follow]);
        }
        let series = Case {
            about: About {
                series: true,
                ..About::default()
            },
            ..Case::default()
        };
        assert_eq!(see(&visit, 16, series), None);
    }

    #[test]
    fn no_chip_without_anything_special_to_do() {
        assert_eq!(
            see(&occ("Telefonat", 17, Some((9, 10))), 16, Case::default()),
            None
        );
        // of a type with nothing to prepare, but a whole day: nothing to repeat either
        assert_eq!(see(&occ("Leerlauf", 17, None), 16, Case::default()), None);
        let doctor = occ("Zahnarzt", 18, Some((9, 10)));
        assert!(see(&doctor, 16, Case::default()).unwrap().0);
        let with = |place| Case {
            about: About {
                place,
                prepared: true,
                ..About::default()
            },
            ..Case::default()
        };
        // prepared: nothing to ask; the way there is of use, a video call is none
        for place in ["", "https://meet.example"] {
            let seen = see(&doctor, 16, with(place)).unwrap();
            assert_eq!((seen.0, seen.3), (false, vec![ChipAction::Follow]));
        }
        let way = see(&doctor, 16, with("Praxis Weber")).unwrap();
        assert_eq!(
            (way.0, way.3),
            (false, vec![ChipAction::Route, ChipAction::Follow])
        );
        // over: no way there any more
        let over = see(&doctor, 19, with("Praxis Weber")).unwrap();
        assert_eq!(over.3, [ChipAction::Follow]);
    }

    #[test]
    fn what_is_over_keeps_only_its_answer() {
        let mut o = occ("Urlaub", 14, None);
        o.ends = Some((d(15), NaiveTime::MIN));
        assert_eq!(see(&o, 16, Case::default()), None);
        let answered = Case {
            answer: said(true, false),
            ..Case::default()
        };
        assert_eq!(see(&o, 16, answered), Some((false, None, 0, vec![])));
    }

    #[test]
    fn a_question_comes_up_in_time() {
        let types = types();
        let (answers, fits) = (HashMap::new(), HashMap::new());
        let said = Said {
            types: &types,
            answers: &answers,
            fits: &fits,
        };
        let due = |o: &Occurrence, day| {
            chip(o, About::default(), d(day), &said)
                .unwrap()
                .is_due(o, d(day))
        };
        // free and away two weeks before
        assert!(!due(&trip(), 13) && due(&trip(), 14));
        // a type once its longest lead has begun
        assert!(!due(&lea(), 11) && due(&lea(), 12));
        let doctor = occ("Zahnarzt", 18, Some((9, 10)));
        assert!(!due(&doctor, 17) && due(&doctor, 18));
    }

    #[test]
    fn single_days_are_asked_about_by_their_title_only() {
        let asks = |o: &Occurrence| see(o, 16, Case::default()).is_some();
        assert!(asks(&occ("Sommerurlaub", 18, None)));
        assert!(!asks(&occ("Müllabfuhr", 18, None)));
        assert!(!asks(&occ("Urlaub planen", 18, Some((9, 10)))));
        // a party past midnight is no stay
        let mut party = occ("Feier", 18, Some((20, 23)));
        party.ends = Some((d(19), NaiveTime::from_hms_opt(2, 0, 0).unwrap()));
        assert!(!asks(&party));
    }

    #[test]
    fn a_birthday_can_be_celebrated() {
        let case = Case {
            fits: Some(true),
            ..Case::default()
        };
        let seen = see(&lea(), 16, case).unwrap();
        assert_eq!((seen.0, seen.3), (false, vec![ChipAction::Celebrate]));
    }

    #[test]
    fn what_is_on_during_it() {
        let mut rests = occ("Jour fixe", 29, Some((9, 10)));
        rests.paused = true;
        let all = [
            occ("danach", 31, Some((9, 10))),
            trip(),
            occ("Friseur", 29, Some((14, 15))),
            occ("Müllabfuhr", 28, None),
            rests,
        ];
        let titles = |today| -> Vec<&str> {
            during(&trip(), &all, d(today))
                .iter()
                .map(|o| o.title.as_str())
                .collect()
        };
        assert_eq!(titles(16), ["Müllabfuhr", "Friseur"]);
        assert_eq!(titles(29), ["Friseur"]);
    }
}
