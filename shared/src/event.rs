use serde::{Deserialize, Serialize};

use chrono::{Duration, NaiveDate};

/// An event as the backend returns it.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "backend", derive(Serialize))]
#[cfg_attr(feature = "frontend", derive(Deserialize))]
pub struct Event {
    pub id: String,
    pub name: String,
    pub duration: Duration,
    pub time_frame: TimeFrame,
}

/// Body of `POST /api/event`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "backend", derive(Deserialize))]
#[cfg_attr(feature = "frontend", derive(Serialize))]
pub struct NewEvent {
    pub name: String,
    /// Estimated length of the event. Serialized by chrono as `[secs, nanos]`.
    pub duration: Duration,
    pub time_frame: TimeFrame,
}

/// Inclusive range of calendar days the event may happen in. Serialized as
/// `"YYYY-MM-DD"`. Dates instead of `DateTime<Utc>`, so a picked day can't
/// shift to the day before or after through a time zone conversion.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(any(feature = "backend", feature = "frontend"), derive(Serialize, Deserialize))]
pub struct TimeFrame {
    pub start: NaiveDate,
    pub end: NaiveDate,
}
