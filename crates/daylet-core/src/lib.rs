//! Domain logic of Daylet, free of any GUI, network or platform dependency.
//!
//! The behaviour is described in `app-beschreibung.md`, the technical plan in `umsetzung.md`
//! (step 2: core without network). So far: occurrences and preparations with their lead time, the
//! rule for the day on which a preparation is due ([`schedule`]) and the main view of a day
//! ([`day`]), its sunshine ([`sun`]), types ([`types`]) and the chip an event gets ([`chip`]), the day in the week list
//! ([`sheet`]), the outlook and the parts of the day ([`outlook`]), free time to plan with ([`openings`]), what the event sources deliver ([`sources`]) the reminders ([`notify`])
//! editing an event's time ([`edit`]), the same
//! event again later ([`follow`]), whom to call or write to ([`contact`]) and the search ([`search`]).

pub mod absence;
pub mod chip;
pub mod contact;
pub mod day;
pub mod edit;
pub mod follow;
mod model;
pub mod notify;
pub mod openings;
pub mod outlook;
pub mod people;
pub mod place;
pub mod round;
pub mod schedule;
pub mod search;
pub mod sheet;
pub mod sources;
pub mod sun;
pub mod types;

pub use absence::Absence;
pub use chip::{About, Chip, ChipAction, Said, chip};
pub use day::{AgendaEntry, AheadEntry, AheadGroup, AheadHint, DayView, DueEntry, day_view};
pub use edit::{Change, Draft, Repeat, Room, Taken, new_draft, repeat, room};
pub use model::{Lead, Occurrence, OccurrenceKey, Origin, Preparation, When};
pub use notify::{
    Daily, DayRule, Details, DetailsMap, Notice, NoticeDay, NoticeLog, NotifySettings,
    OpenPreparation, Plan, notices, plan,
};
pub use openings::{Beside, Opening, openings, whole_day_titles};
pub use outlook::{Gap, Phase, PhaseFree, Window, routine_titles};
pub use sheet::{SheetEntry, day_sheet};
pub use sources::{Birthday, with_birthdays};
pub use sun::{DayFrame, PartOfDay, Phrase, Span, SunDay, sun_day};
pub use types::{
    Cue, EventType, Reason, TypePreparation, accept, offers_type, recognise, type_from_event,
};
