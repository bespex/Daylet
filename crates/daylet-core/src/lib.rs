//! Domain logic of Daylet, free of any GUI, network or platform dependency.
//!
//! The behaviour is described in `app-beschreibung.md`, the technical plan in `umsetzung.md`
//! (step 2: core without network). So far: preparations with their lead time and the rule for the
//! day on which a preparation is due ([`schedule`]). Events, occurrences, shadow, sunshine, types
//! and suggestions follow.

mod model;
pub mod schedule;

pub use model::{Lead, Preparation};
