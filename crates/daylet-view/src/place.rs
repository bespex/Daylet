//! Where an event could be ([`daylet_core::place`]), for the frontends as JSON.

use chrono::NaiveDate;
use daylet_core::place::{ContactPlace, PastPlace, place_offers};
use serde::{Deserialize, Serialize};

/// What the device knows about places: earlier events and the addresses of the contacts.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct KnownPlaces {
    #[serde(default)]
    pub past: Vec<PastDto>,
    #[serde(default)]
    pub contacts: Vec<ContactDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PastDto {
    pub title: String,
    pub place: String,
    pub date: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ContactDto {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub organization: String,
    pub address: String,
}

#[derive(Debug, Serialize)]
pub struct PlacesDto {
    pub offers: Vec<PlaceDto>,
    /// The first one stands out; otherwise the user has to choose.
    pub sure: bool,
}

#[derive(Debug, Serialize)]
pub struct PlaceDto {
    pub place: String,
    /// Whose address it is; `null`: an event of this title was there before.
    pub contact: Option<String>,
}

impl KnownPlaces {
    pub fn offers(self, title: &str) -> PlacesDto {
        let past: Vec<PastPlace> = self
            .past
            .into_iter()
            .map(|p| PastPlace {
                title: p.title,
                place: p.place,
                day: p.date,
            })
            .collect();
        let contacts: Vec<ContactPlace> = self
            .contacts
            .into_iter()
            .map(|c| ContactPlace {
                name: c.name,
                organization: c.organization,
                address: c.address,
            })
            .collect();
        let found = place_offers(title, &past, &contacts);
        PlacesDto {
            sure: found.sure,
            offers: found
                .offers
                .into_iter()
                .map(|o| PlaceDto {
                    place: o.place,
                    contact: o.contact,
                })
                .collect(),
        }
    }
}
