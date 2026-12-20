use serde::{Deserialize, Serialize};

use chrono::{Duration, DateTime, Utc};


#[cfg_attr(feature = "backend", derive(Deserialize))]
#[cfg_attr(feature = "frontend", derive(Serialize))]
pub struct Event {
    pub id: String,
    pub name: String,
    pub duration: Duration,
    pub time_frame: TimeFrame,
}


#[cfg_attr(feature = "backend", derive(Deserialize))]
#[cfg_attr(feature = "frontend", derive(Serialize))]
pub struct NewEvent {
    pub name: String,
    pub duration: Duration,
    pub time_frame: TimeFrame,
}

#[cfg_attr(feature = "backend", derive(Deserialize))]
#[cfg_attr(feature = "frontend", derive(Serialize))]
pub struct TimeFrame {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>
}