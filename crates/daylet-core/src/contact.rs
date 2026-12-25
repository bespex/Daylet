//! Whom an event is with, to call or to write to them (`app-beschreibung.md` §3). Daylet only offers:
//! several that fit are all named, and if the title says too little, nobody is.

use crate::place::{ContactPlace, rank, telling, words};
use crate::{Occurrence, Origin};

/// Somebody in the address book.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contact {
    /// The same as of their birthday.
    pub uid: String,
    pub name: String,
    pub organization: String,
    pub addresses: Vec<String>,
    pub phones: Vec<String>,
    pub emails: Vec<String>,
}

/// More that fit equally well say that the title means nobody in particular.
const MOST: usize = 5;

impl Contact {
    fn place(&self) -> ContactPlace {
        ContactPlace {
            name: self.name.clone(),
            organization: self.organization.clone(),
            address: String::new(),
        }
    }

    fn called(&self) -> &str {
        let name = self.name.trim();
        if name.is_empty() {
            self.organization.trim()
        } else {
            name
        }
    }

    /// The event is where they are: the same street and number, whatever stands around them.
    fn is_at(&self, place: &[String]) -> bool {
        let number = |w: &String| w.contains(|c: char| c.is_ascii_digit());
        self.addresses.iter().map(|a| words(a)).any(|a| {
            a.iter().position(number).is_some_and(|end| {
                let street = &a[..=end];
                end > 0 && place.windows(street.len()).any(|w| w == street)
            })
        })
    }

    /// Takes over how else they can be reached.
    fn join(&mut self, other: &Contact) {
        let digits = |p: &str| p.chars().filter(char::is_ascii_digit).collect::<String>();
        for p in &other.phones {
            if self.phones.iter().all(|q| digits(q) != digits(p)) {
                self.phones.push(p.clone());
            }
        }
        for e in &other.emails {
            if self.emails.iter().all(|f| !f.eq_ignore_ascii_case(e)) {
                self.emails.push(e.clone());
            }
        }
    }
}

/// Who `occ` is with, as far as they can be called or written to. The same person from two address
/// books is there once.
pub fn contacts_of(occ: &Occurrence, place: &str, contacts: &[Contact]) -> Vec<Contact> {
    let fitting = if occ.origin == Origin::Contacts {
        contacts.iter().filter(|c| c.uid == occ.key.uid).collect()
    } else {
        by_words(&occ.title, place, contacts)
    };
    let mut found: Vec<Contact> = Vec::new();
    for c in fitting {
        let mut new = Contact {
            name: c.called().into(),
            organization: c.organization.clone(),
            uid: c.uid.clone(),
            addresses: c.addresses.clone(),
            ..Contact::default()
        };
        match found
            .iter_mut()
            .find(|f| words(&f.name) == words(&new.name))
        {
            Some(same) => same.join(c),
            None => {
                new.join(c);
                found.push(new);
            }
        }
    }
    if found.len() > MOST {
        return Vec::new();
    }
    found.retain(|c| !c.name.is_empty() && !(c.phones.is_empty() && c.emails.is_empty()));
    found
}

fn by_words<'a>(title: &str, place: &str, contacts: &'a [Contact]) -> Vec<&'a Contact> {
    let best = |text: &str| -> Vec<&'a Contact> {
        let said = telling(text);
        let ranked: Vec<(u8, &Contact)> = contacts
            .iter()
            .filter_map(|c| Some((rank(&said, &c.place())?, c)))
            .collect();
        let best = ranked.iter().map(|(r, _)| *r).min();
        ranked
            .into_iter()
            .filter(|(r, _)| Some(*r) == best)
            .map(|(_, c)| c)
            .collect()
    };
    let by_title = best(title);
    let address = words(place);
    let there: Vec<&Contact> = contacts.iter().filter(|c| c.is_at(&address)).collect();
    if by_title.is_empty() {
        if !there.is_empty() {
            return there;
        }
        // „Praxis Dr. Berg, Marktplatz 1“: who it is stands before the street
        let name = place.split([',', '\n']).next().unwrap_or_default();
        return if name.contains(|c: char| c.is_ascii_digit()) {
            Vec::new()
        } else {
            best(name)
        };
    }
    // of several Leas the one who lives there
    let both: Vec<&Contact> = by_title
        .iter()
        .copied()
        .filter(|c| there.contains(c))
        .collect();
    if both.is_empty() { by_title } else { both }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{OccurrenceKey, When};

    fn contact(name: &str, organization: &str, address: &str, phone: &str) -> Contact {
        let some = |s: &str| (!s.is_empty()).then(|| s.to_string());
        Contact {
            uid: format!("{name}{organization}"),
            name: name.into(),
            organization: organization.into(),
            addresses: some(address).into_iter().collect(),
            phones: some(phone).into_iter().collect(),
            emails: Vec::new(),
        }
    }

    fn book() -> Vec<Contact> {
        vec![
            contact("Lea Brandt", "", "Am Wall 7, 28195 Bremen", "0170 1"),
            contact("Lea Winter", "", "", "0170 2"),
            contact(
                "Dr. Kai Berg",
                "Zahnarztpraxis Berg",
                "Marktplatz 1, 28195 Bremen",
                "0421 3",
            ),
            contact("Tom Kaya", "", "", ""),
            contact("Physio am Park", "", "Parkallee 12, 28209 Bremen", "0421 4"),
        ]
    }

    fn event(title: &str) -> Occurrence {
        let day = "2027-01-12".parse().unwrap();
        let key = OccurrenceKey::new("x", day);
        Occurrence::new(key, title, When::AllDay, Origin::default())
    }

    fn names(title: &str, place: &str) -> Vec<String> {
        let found = contacts_of(&event(title), place, &book());
        found.into_iter().map(|c| c.name).collect()
    }

    #[test]
    fn the_title_says_who() {
        assert_eq!(names("Zahnarzt", ""), ["Dr. Kai Berg"]);
        assert_eq!(names("Kontrolle bei Dr. Berg", ""), ["Dr. Kai Berg"]);
        assert_eq!(names("Essen mit Lea Winter", ""), ["Lea Winter"]);
        // several: the user chooses
        assert_eq!(names("Essen mit Lea", ""), ["Lea Brandt", "Lea Winter"]);
    }

    #[test]
    fn the_place_helps() {
        assert_eq!(names("Essen mit Lea", "Am Wall 7"), ["Lea Brandt"]);
        assert_eq!(
            names("Behandlung", "Parkallee 12, Bremen"),
            ["Physio am Park"]
        );
        assert_eq!(
            names("Kontrolle", "Praxis Dr. Berg, Marktplatz 1"),
            ["Dr. Kai Berg"]
        );
        // the same town or street is not the same door
        assert!(names("Behandlung", "Bremen").is_empty());
        assert!(names("Behandlung", "Marktplatz 11").is_empty());
    }

    #[test]
    fn nobody_is_better_than_a_guess() {
        assert!(names("Impfung", "").is_empty());
        // known, but no way to reach them
        assert!(names("Essen mit Tom Kaya", "").is_empty());
        let many: Vec<Contact> = (0..6)
            .map(|i| contact(&format!("Lea {i}{i}"), "", "", "1"))
            .collect();
        assert!(contacts_of(&event("Essen mit Lea"), "", &many).is_empty());
    }

    #[test]
    fn a_birthday_belongs_to_one_contact() {
        let mut o = event("Lea Winter hat Geburtstag");
        o.origin = Origin::Contacts;
        o.key.uid = "Lea Brandt".into();
        let found = contacts_of(&o, "", &book());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].phones, ["0170 1"]);
    }

    #[test]
    fn a_person_in_two_address_books_is_there_once() {
        let mut twice = book();
        let mut again = contact("lea winter", "", "", "+49 170 5");
        again.phones.push("0170-2".into());
        again.emails.push("lea@example.org".into());
        twice.push(again);
        let found = contacts_of(&event("Lea Winter"), "", &twice);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].phones, ["0170 2", "+49 170 5"]);
        assert_eq!(found[0].emails, ["lea@example.org"]);
    }
}
