use chrono::{DateTime, LocalResult, NaiveTime, TimeDelta, TimeZone};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("invalid duration; use a positive duration such as 40m, 2h30m, or 90s")]
    Duration,
    #[error("duration or deadline is too large")]
    Overflow,
    #[error("invalid clock time; use 18:00, 6pm, or 6:30 PM")]
    Clock,
    #[error("that local time does not exist because the clocks change on that date")]
    NonexistentTime,
}

/// Parse positive hours, minutes, and seconds, in descending unit order.
pub fn parse_duration(input: &str) -> Result<TimeDelta, ParseError> {
    let mut rest = input.trim();
    let mut seconds = 0_u64;
    let mut previous = u64::MAX;
    while !rest.is_empty() {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            return Err(ParseError::Duration);
        }
        let number = &rest[..digits];
        rest = rest[digits..].trim_start();
        let letters = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
        let unit = match rest[..letters].to_ascii_lowercase().as_str() {
            "h" | "hr" | "hrs" | "hour" | "hours" => 3600,
            "m" | "min" | "mins" | "minute" | "minutes" => 60,
            "s" | "sec" | "secs" | "second" | "seconds" => 1,
            _ => return Err(ParseError::Duration),
        };
        if unit >= previous {
            return Err(ParseError::Duration);
        }
        previous = unit;
        let n: u64 = number.parse().map_err(|_| ParseError::Overflow)?;
        seconds = seconds
            .checked_add(n.checked_mul(unit).ok_or(ParseError::Overflow)?)
            .ok_or(ParseError::Overflow)?;
        rest = rest[letters..].trim_start();
    }
    if seconds == 0 {
        return Err(ParseError::Duration);
    }
    TimeDelta::try_seconds(i64::try_from(seconds).map_err(|_| ParseError::Overflow)?)
        .ok_or(ParseError::Overflow)
}

/// Resolve a wall-clock time today, or tomorrow when it is at or before now.
/// During a fall-back overlap the first occurrence is used. Spring-forward gaps
/// return a typed error rather than silently changing the requested time.
pub fn parse_clock<Tz: TimeZone>(
    input: &str,
    now: DateTime<Tz>,
) -> Result<DateTime<Tz>, ParseError> {
    let mut normalized = input.trim().to_ascii_uppercase().replace(' ', "");
    if !normalized.contains(':') && (normalized.ends_with("AM") || normalized.ends_with("PM")) {
        normalized.insert_str(normalized.len() - 2, ":00");
    }
    let time = ["%H:%M", "%I:%M%p"]
        .iter()
        .find_map(|format| NaiveTime::parse_from_str(&normalized, format).ok())
        .ok_or(ParseError::Clock)?;
    let zone = now.timezone();
    let resolve = |date: chrono::NaiveDate| match zone.from_local_datetime(&date.and_time(time)) {
        LocalResult::Single(at) => Ok(at),
        LocalResult::Ambiguous(first, second) => Ok(first.min(second)),
        LocalResult::None => Err(ParseError::NonexistentTime),
    };
    let today = now.date_naive();
    // Comparing local clock times also handles a requested time inside today's DST gap.
    let date = if time <= now.time() {
        today.succ_opt().ok_or(ParseError::Overflow)?
    } else {
        today
    };
    let at = resolve(date)?;
    if at <= now {
        resolve(date.succ_opt().ok_or(ParseError::Overflow)?)
    } else {
        Ok(at)
    }
}
