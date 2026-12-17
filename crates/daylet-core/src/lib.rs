//! Domain logic of Daylet, free of any GUI, network or platform dependency.
//!
//! The behaviour is described in `app-beschreibung.md`, the technical plan in `umsetzung.md`
//! (step 2: core without network). So far: occurrences and preparations with their lead time, the
//! rule for the day on which a preparation is due ([`schedule`]) and the main view of a day
//! ([`day`]) and its sunshine ([`sun`]). Types and suggestions follow.

pub mod day;
mod model;
pub mod schedule;
pub mod sun;

pub use day::{AgendaEntry, AheadEntry, AheadGroup, AheadHint, DayView, DueEntry, day_view};
pub use model::{Lead, Occurrence, OccurrenceKey, Preparation, When};
pub use sun::{DayFrame, PartOfDay, Phrase, Span, SunDay, sun_day};
