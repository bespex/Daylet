//! Names to finish what is being typed ([`daylet_core::people`]), for the frontends as JSON.

use daylet_core::people::{for_name, for_title};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct NameDto {
    pub name: String,
    /// The whole text with the name in it.
    pub text: String,
}

/// `title`: the text is the title of an event; otherwise it is only a name.
pub fn name_offers(text: &str, contacts: &[String], title: bool) -> Vec<NameDto> {
    let found = if title {
        for_title(text, contacts)
    } else {
        for_name(text, contacts)
    };
    let dto = |o: daylet_core::people::NameOffer| NameDto {
        name: o.name,
        text: o.text,
    };
    found.into_iter().map(dto).collect()
}
