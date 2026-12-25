//! Where an event without a place could be: where it was the last time, else the address of the
//! person or business its title names (`benutzerfuehrung.md`, *Ort vorschlagen*). Only an offer;
//! it is worked out on the device and never written by itself.

use chrono::NaiveDate;

/// An earlier event and where it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastPlace {
    pub title: String,
    pub place: String,
    pub day: NaiveDate,
}

/// An address from the contacts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactPlace {
    pub name: String,
    /// Company or practice; may be empty.
    pub organization: String,
    pub address: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceOffer {
    pub place: String,
    /// Whose address it is; `None`: an event of this title was there before.
    pub contact: Option<String>,
}

/// What fits, best first, at most [`MAX_OFFERS`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlaceOffers {
    pub offers: Vec<PlaceOffer>,
    /// The first one stands out; otherwise the user has to choose.
    pub sure: bool,
}

pub const MAX_OFFERS: usize = 5;

/// Words that name no person and no business.
pub(crate) const COMMON: [&str; 50] = [
    "termin",
    "besuch",
    "treffen",
    "feier",
    "geburtstag",
    "geburtstagsfeier",
    "geburtstagsparty",
    "party",
    "essen",
    "abendessen",
    "mittagessen",
    "fruhstuck",
    "brunch",
    "kaffee",
    "kochen",
    "urlaub",
    "reise",
    "arbeit",
    "meeting",
    "besprechung",
    "telefonat",
    "telefon",
    "anruf",
    "call",
    "probe",
    "training",
    "kurs",
    "praxis",
    "gmbh",
    "bei",
    "mit",
    "von",
    "und",
    "der",
    "die",
    "das",
    "den",
    "dem",
    "fur",
    "zum",
    "zur",
    "hat",
    "ist",
    "herr",
    "frau",
    "dr",
    "prof",
    "med",
    "dent",
    "dipl",
];

/// The words of a text, without case and umlauts; „ue“ is written like „ü“.
pub(crate) fn words(text: &str) -> Vec<String> {
    let mut folded = String::new();
    for c in text.to_lowercase().chars() {
        match c {
            'ä' => folded.push('a'),
            'ö' => folded.push('o'),
            'ü' => folded.push('u'),
            'ß' => folded.push_str("ss"),
            'é' | 'è' | 'ê' => folded.push('e'),
            'á' | 'à' | 'â' => folded.push('a'),
            c if c.is_alphanumeric() => folded.push(c),
            _ => folded.push(' '),
        }
    }
    for (a, b) in [("ae", "a"), ("oe", "o"), ("ue", "u")] {
        folded = folded.replace(a, b);
    }
    folded.split_whitespace().map(str::to_string).collect()
}

/// The company without where it is: „Praxis am Markt“ has nothing to do with going to the market.
fn company(c: &ContactPlace) -> String {
    let words: Vec<&str> = c.organization.split_whitespace().collect();
    let end = words
        .iter()
        .position(|w| ["am", "an", "im", "in"].contains(w))
        .unwrap_or(words.len());
    words[..end].join(" ")
}

pub(crate) fn telling(text: &str) -> Vec<String> {
    words(text)
        .into_iter()
        .filter(|w| w.chars().count() > 1 && !COMMON.contains(&w.as_str()))
        .collect()
}

/// „Meyer“ in „bei Meyers“.
fn names(title_word: &str, name: &str) -> bool {
    title_word == name || title_word.strip_suffix('s') == Some(name)
}

/// How well a contact fits, smaller is better: 0 the whole name, 1 its trade or company, 2 one name.
pub(crate) fn rank(title: &[String], c: &ContactPlace) -> Option<u8> {
    let name = telling(&c.name);
    let said = |n: &String| title.iter().any(|t| names(t, n));
    if let (Some(first), Some(last)) = (name.first(), name.last())
        && name.len() > 1
        && said(first)
        && said(last)
    {
        return Some(0);
    }
    let long = |w: &str| w.chars().count() >= 5;
    let trade = telling(&format!("{} {}", company(c), c.name));
    // „Zahnarzt“ in „Zahnarztpraxis“, and the other way round in „Zahnarzttermin“
    if title.iter().any(|t| {
        trade.iter().any(|w| {
            long(t) && w.contains(t.as_str()) && w != t
                || long(w) && t.starts_with(w.as_str()) && !name.contains(w)
        })
    }) || telling(&company(c)).iter().any(|w| title.contains(w))
    {
        return Some(1);
    }
    name.iter().any(said).then_some(2)
}

/// A link to a video call is no place to go to.
fn is_place(text: &str) -> bool {
    !text.trim().is_empty() && !text.contains("://")
}

/// The places to offer for an event called `title`.
pub fn place_offers(title: &str, past: &[PastPlace], contacts: &[ContactPlace]) -> PlaceOffers {
    let all = words(title);
    let telling = telling(title);
    if all.is_empty() {
        return PlaceOffers::default();
    }
    let mut offers: Vec<PlaceOffer> = Vec::new();
    let mut add = |place: &str, contact: Option<&str>| {
        let key = words(place);
        if is_place(place) && offers.iter().all(|o| words(&o.place) != key) {
            offers.push(PlaceOffer {
                place: place.trim().into(),
                contact: contact.map(str::to_string),
            });
        }
        offers.len()
    };

    let mut before: Vec<&PastPlace> = past
        .iter()
        .filter(|p| is_place(&p.place) && words(&p.title) == all)
        .collect();
    before.sort_by_key(|p| std::cmp::Reverse(p.day));
    let mut sure = 0;
    for p in before {
        sure = add(&p.place, None);
    }
    // always somewhere else: the title says nothing about the place
    if sure > 3 {
        return PlaceOffers::default();
    }
    let known = sure;

    let ranked: Vec<(u8, &ContactPlace)> = contacts
        .iter()
        .filter(|c| is_place(&c.address))
        .filter_map(|c| Some((rank(&telling, c)?, c)))
        .collect();
    if let Some(best) = ranked.iter().map(|(r, _)| *r).min() {
        let fitting: Vec<_> = ranked.iter().filter(|(r, _)| *r == best).collect();
        // one name out of many says too little
        if best < 2 || fitting.len() <= 3 {
            for (_, c) in fitting {
                let who = if c.name.trim().is_empty() {
                    &c.organization
                } else {
                    &c.name
                };
                sure = add(&c.address, Some(who.trim()));
            }
        }
    }
    offers.truncate(MAX_OFFERS);
    PlaceOffers {
        sure: known == 1 || known == 0 && sure == 1,
        offers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contact(name: &str, organization: &str, address: &str) -> ContactPlace {
        ContactPlace {
            name: name.into(),
            organization: organization.into(),
            address: address.into(),
        }
    }

    fn past(title: &str, place: &str, day: u32) -> PastPlace {
        PastPlace {
            title: title.into(),
            place: place.into(),
            day: NaiveDate::from_ymd_opt(2026, 11, day).unwrap(),
        }
    }

    fn book() -> Vec<ContactPlace> {
        vec![
            contact("Hans Müller", "", "Lindenweg 3"),
            contact("Petra Müller", "", "Am Ring 8"),
            contact("Dr. Eva Sommer", "Zahnarztpraxis am Markt", "Marktplatz 1"),
            contact("Autohaus Krug", "", "Industriestr. 5"),
            contact("Lea Brandt", "", "Seestr. 12"),
        ]
    }

    fn found(title: &str) -> (Vec<String>, bool) {
        let o = place_offers(title, &[], &book());
        (o.offers.into_iter().map(|o| o.place).collect(), o.sure)
    }

    #[test]
    fn a_person_is_found_by_name() {
        let one = |p: &str| (vec![p.to_string()], true);
        assert_eq!(found("Geburtstagsfeier Hans Müller"), one("Lindenweg 3"));
        assert_eq!(found("Essen bei Petra Mueller"), one("Am Ring 8"));
        assert_eq!(found("Leas Geburtstag"), one("Seestr. 12"));
        // two of that name: the user chooses
        let (places, sure) = found("Abendessen bei Müllers");
        assert_eq!((places.len(), sure), (2, false));
    }

    #[test]
    fn a_business_is_found_by_its_trade() {
        let one = |p: &str| (vec![p.to_string()], true);
        assert_eq!(found("Zahnarzt"), one("Marktplatz 1"));
        assert_eq!(found("Autohaus: Reifen"), one("Industriestr. 5"));
    }

    #[test]
    fn common_words_find_nobody() {
        for title in [
            "Essen",
            "Termin",
            "Praxis",
            "Sommerfest",
            "",
            "Markt",
            "Yoga",
        ] {
            assert!(found(title).0.is_empty(), "{title}: {:?}", found(title));
        }
    }

    #[test]
    fn where_it_was_before_comes_first() {
        let before = [
            past("Zahnarzt", "Altstadt 4", 3),
            past("Zahnarzt", "Altstadt 4", 20),
            past("Yoga", "https://video.example/1", 4),
        ];
        let o = place_offers("zahnarzt", &before, &book());
        assert!(o.sure);
        assert_eq!(o.offers[0].place, "Altstadt 4");
        assert_eq!(o.offers[0].contact, None);
        assert_eq!(o.offers[1].contact.as_deref(), Some("Dr. Eva Sommer"));
        assert!(place_offers("Yoga", &before, &[]).offers.is_empty());
        // always somewhere else
        let moving: Vec<_> = (1..6)
            .map(|i| past("Chor", &format!("Saal {i}"), i))
            .collect();
        assert!(place_offers("Chor", &moving, &[]).offers.is_empty());
    }
}
