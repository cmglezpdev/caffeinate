use caffeinate_core::{ClockFormat, ParseError, parse_clock, parse_duration};
use chrono::{DateTime, Local};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InputError {
    #[error("Enter a duration such as 1h30m, or a time such as {0}.")]
    DurationOrTime(&'static str),
    #[error("Enter a duration such as 45m or 1h30m.")]
    Duration,
    #[error("Use whole minutes.")]
    WholeMinutes,
    #[error("Use 24 hours or less.")]
    TooLong,
    #[error("That is too far away.")]
    Overflow,
    #[error("That time does not exist because the clocks change.")]
    NonexistentTime,
}

pub fn time_example(format: ClockFormat) -> &'static str {
    match format {
        ClockFormat::TwelveHour => "6:30 PM",
        ClockFormat::TwentyFourHour => "18:30",
    }
}

impl InputError {
    pub fn message(&self, format: ClockFormat) -> String {
        match self {
            Self::DurationOrTime(_) => Self::DurationOrTime(time_example(format)).to_string(),
            _ => self.to_string(),
        }
    }
}

pub fn parse_until(input: &str, now: DateTime<Local>) -> Result<DateTime<Local>, InputError> {
    match parse_duration(input) {
        Ok(delta) => now.checked_add_signed(delta).ok_or(InputError::Overflow),
        Err(ParseError::Duration) => parse_clock(input, now).map_err(|error| match error {
            ParseError::NonexistentTime => InputError::NonexistentTime,
            ParseError::Overflow => InputError::Overflow,
            _ => InputError::DurationOrTime("6:30 PM"),
        }),
        Err(_) => Err(InputError::Overflow),
    }
}
