use crate::custom::InputError;
use caffeinate_core::{ParseError, parse_duration};
use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct Preset(NonZeroU32);

impl TryFrom<u32> for Preset {
    type Error = InputError;

    fn try_from(minutes: u32) -> Result<Self, Self::Error> {
        if minutes > 1440 {
            return Err(InputError::TooLong);
        }
        NonZeroU32::new(minutes)
            .map(Self)
            .ok_or(InputError::Duration)
    }
}

impl From<Preset> for u32 {
    fn from(preset: Preset) -> Self {
        preset.0.get()
    }
}

impl Preset {
    pub fn parse(input: &str) -> Result<Self, InputError> {
        let delta = parse_duration(input).map_err(|error| match error {
            ParseError::Overflow => InputError::Overflow,
            _ => InputError::Duration,
        })?;
        if delta.num_seconds() % 60 != 0 {
            return Err(InputError::WholeMinutes);
        }
        if delta > TimeDelta::hours(24) {
            return Err(InputError::TooLong);
        }
        Self::try_from(delta.num_minutes() as u32)
    }

    pub fn label(self) -> String {
        let minutes = self.0.get();
        let hours = minutes / 60;
        let remainder = minutes % 60;
        let unit = |value, name| format!("{value} {name}{}", if value == 1 { "" } else { "s" });
        match (hours, remainder) {
            (0, _) => unit(remainder, "minute"),
            (_, 0) => unit(hours, "hour"),
            _ => format!("{} {}", unit(hours, "hour"), unit(remainder, "minute")),
        }
    }

    pub fn delta(self) -> TimeDelta {
        TimeDelta::minutes(i64::from(self.0.get()))
    }
}
