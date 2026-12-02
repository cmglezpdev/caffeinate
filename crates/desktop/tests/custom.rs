use caffeinate_core::ClockFormat;
use caffeinate_desktop::custom::{InputError, parse_until};
use chrono::{Local, TimeDelta, TimeZone};

#[test]
fn accepts_durations_without_a_day_limit_and_clock_times() {
    let now = Local.with_ymd_and_hms(2026, 11, 30, 12, 0, 0).unwrap();
    for (input, delta) in [
        ("1 hour 30 minutes", TimeDelta::minutes(90)),
        ("48h", TimeDelta::hours(48)),
        ("90s", TimeDelta::seconds(90)),
        ("6:30 PM", TimeDelta::minutes(390)),
        ("18:30", TimeDelta::minutes(390)),
        ("11:00", TimeDelta::hours(23)),
    ] {
        assert_eq!(
            parse_until(input, now, ClockFormat::TwelveHour).unwrap(),
            now + delta
        );
    }
}

#[test]
fn invalid_input_has_a_message_for_each_clock_format() {
    for (format, example) in [
        (ClockFormat::TwelveHour, "6:30 PM"),
        (ClockFormat::TwentyFourHour, "18:30"),
    ] {
        assert_eq!(
            parse_until("noon", Local::now(), format)
                .unwrap_err()
                .to_string(),
            format!("Enter a duration such as 1h30m, or a time such as {example}.")
        );
    }
}

#[test]
fn overflow_is_reported_without_panicking() {
    assert_eq!(
        parse_until(
            "18446744073709551615h",
            Local::now(),
            ClockFormat::TwelveHour
        ),
        Err(InputError::Overflow)
    );
    assert_eq!(
        parse_until("9223372036854775s", Local::now(), ClockFormat::TwelveHour),
        Err(InputError::Overflow)
    );
}
