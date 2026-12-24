//! Names of the contacts to finish what is being typed: the title of an event („Kaffee mit Le“) or
//! who has answered (`benutzerfuehrung.md`, *Namen vorschlagen*). Only an offer; it is worked out
//! on the device.

use crate::place::{COMMON, words};

/// A name, and the text with it in the place of what was typed of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameOffer {
    pub name: String,
    pub text: String,
}

pub const MAX_OFFERS: usize = 3;
/// How many words at the end of a title may belong to a name.
const LONGEST: usize = 3;

/// Names for the end of a title; nothing once its last word is finished with a space.
pub fn for_title(title: &str, contacts: &[String]) -> Vec<NameOffer> {
    if title.ends_with(char::is_whitespace) {
        return Vec::new();
    }
    let starts: Vec<usize> = title
        .char_indices()
        .filter(|(i, c)| {
            !c.is_whitespace() && title[..*i].chars().last().is_none_or(char::is_whitespace)
        })
        .map(|(i, _)| i)
        .collect();
    // the most words that are a name: „Anna Me“ rather than any „Me…“
    let first = starts.len().saturating_sub(LONGEST);
    for start in &starts[first..] {
        let typed = &title[*start..];
        let wanted = words(typed);
        if wanted.iter().any(|w| COMMON.contains(&w.as_str())) {
            continue;
        }
        let found = matching(typed, contacts);
        if !found.is_empty() {
            let offer = |name: &str| NameOffer {
                name: name.into(),
                text: format!("{}{name}", &title[..*start]),
            };
            return found.into_iter().map(offer).collect();
        }
        // written out already
        if contacts.iter().any(|c| words(c) == wanted) {
            return Vec::new();
        }
    }
    Vec::new()
}

/// Names for a field that holds nothing else.
pub fn for_name(typed: &str, contacts: &[String]) -> Vec<NameOffer> {
    let offer = |name: &str| NameOffer {
        name: name.into(),
        text: name.into(),
    };
    matching(typed, contacts).into_iter().map(offer).collect()
}

/// Names that go on where `typed` ends: its words begin words of the name, in their order. Those that
/// begin with it come first, then as the address book has them.
fn matching<'a>(typed: &str, contacts: &'a [String]) -> Vec<&'a str> {
    let wanted = words(typed);
    if wanted.iter().map(|w| w.chars().count()).sum::<usize>() < 2 {
        return Vec::new();
    }
    let mut found: Vec<(usize, &str)> = Vec::new();
    for name in contacts.iter().map(|c| c.trim()) {
        let there = words(name);
        if there == wanted || name.contains('@') || found.iter().any(|(_, n)| *n == name) {
            continue;
        }
        let mut rest = there.iter().enumerate();
        let places: Option<Vec<usize>> = wanted
            .iter()
            .map(|w| {
                rest.find(|(_, n)| n.starts_with(w.as_str()))
                    .map(|(i, _)| i)
            })
            .collect();
        if let Some(first) = places.and_then(|p| p.first().copied()) {
            found.push((first, name));
        }
    }
    found.sort_by_key(|(first, _)| *first);
    found.truncate(MAX_OFFERS);
    found.into_iter().map(|(_, n)| n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> Vec<String> {
        [
            "Anna Meyer",
            "Dr. Kai Müller",
            "Lea Brandt",
            "Lea Winter",
            "Leander Kaiser",
            "lea@example.org",
            "Brandt Bau",
            "Tom",
        ]
        .map(String::from)
        .to_vec()
    }

    fn texts(offers: Vec<NameOffer>) -> Vec<String> {
        offers.into_iter().map(|o| o.text).collect()
    }

    #[test]
    fn the_end_of_a_title_becomes_a_name() {
        let title = |t: &str| texts(for_title(t, &book()));
        assert_eq!(
            title("Kaffee mit Le"),
            [
                "Kaffee mit Lea Brandt",
                "Kaffee mit Lea Winter",
                "Kaffee mit Leander Kaiser"
            ]
        );
        assert_eq!(title("Kaffee mit  lea w"), ["Kaffee mit  Lea Winter"]);
        // a last name too, however it is written, but first names come first
        assert_eq!(title("Termin bei Mueller"), ["Termin bei Dr. Kai Müller"]);
        assert_eq!(title("bei Brandt"), ["bei Brandt Bau", "bei Lea Brandt"]);
        assert_eq!(title("Übergabe an Ann"), ["Übergabe an Anna Meyer"]);
    }

    #[test]
    fn a_title_without_a_name_is_left_alone() {
        for t in [
            "",
            "L",
            "Kaffee mit L",
            "Kaffee mit Lea ",
            "Kaffee mit Lea Brandt",
            "Kaffee mit Tom",
            "Steuer",
            "Lea Brandt anrufen",
            "–",
        ] {
            assert_eq!(for_title(t, &book()), [], "{t:?}");
        }
        // „mit“, „der“ and the like begin no name
        let odd = ["Mitra Kaya".to_string(), "Derya".to_string()];
        assert_eq!(for_title("Kaffee mit", &odd), []);
        assert_eq!(
            texts(for_title("Kaffee mit Mitr", &odd)),
            ["Kaffee mit Mitra Kaya"]
        );
    }

    #[test]
    fn who_has_answered_is_only_a_name() {
        let name = |t: &str| texts(for_name(t, &book()));
        assert_eq!(name(" lea b"), ["Lea Brandt"]);
        assert_eq!(name("Tom"), [""; 0]);
        assert_eq!(name("Kaffee mit Le"), [""; 0]);
    }
}
