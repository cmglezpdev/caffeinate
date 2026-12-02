use caffeinate_core::{ParseError, parse_clock, parse_duration};
use chrono::{TimeDelta, TimeZone};
use chrono_tz::America::New_York;

#[test]
fn positive_durations() {
    for (input, seconds) in [
        ("40m", 2400),
        ("1h", 3600),
        ("2h30m", 9000),
        ("90s", 90),
        ("90 seconds", 90),
        ("5s", 5),
        (" 5s ", 5),
        ("1 hour 30 minutes", 5400),
        ("1h 30m", 5400),
        ("20 MIN", 1200),
        ("2 HRS 3 mins 4 SECS", 7384),
        ("1 hr 1 minute 1 second", 3661),
        ("1 hours 2 min 3 sec", 3723),
    ] {
        assert_eq!(parse_duration(input).unwrap(), TimeDelta::seconds(seconds));
    }
}

#[test]
fn invalid_durations_are_errors() {
    for input in [
        "",
        "0s",
        "0h0m",
        "20",
        "-1m",
        "1.5h",
        "1d",
        "1m junk",
        "1m1h",
        "1m2m",
        "💤",
        "1 minute 1 hour",
        "1 hour 2 HRS",
        "18446744073709551616",
        "18446744073709551616days",
    ] {
        assert_eq!(parse_duration(input), Err(ParseError::Duration), "{input}");
    }
    for input in [
        "18446744073709551616s",
        "18446744073709551615h",
        "9223372036854775807s",
    ] {
        assert_eq!(parse_duration(input), Err(ParseError::Overflow));
    }
}

#[test]
fn clock_formats_and_next_day() {
    let now = New_York.with_ymd_and_hms(2026, 11, 29, 12, 0, 0).unwrap();
    for input in ["18:00", "6pm", "6 PM"] {
        assert_eq!(
            parse_clock(input, now).unwrap(),
            New_York.with_ymd_and_hms(2026, 11, 29, 18, 0, 0).unwrap()
        );
    }
    assert_eq!(
        parse_clock("6:30 PM", now).unwrap(),
        New_York.with_ymd_and_hms(2026, 11, 29, 18, 30, 0).unwrap()
    );
    for hour in [18, 19] {
        let later = New_York.with_ymd_and_hms(2026, 11, 29, hour, 0, 0).unwrap();
        assert_eq!(
            parse_clock("18:00", later).unwrap(),
            New_York.with_ymd_and_hms(2026, 11, 30, 18, 0, 0).unwrap()
        );
    }
    for input in ["", "25:00", "18:60", "13pm", "6", "noon", "6pm junk"] {
        assert_eq!(parse_clock(input, now), Err(ParseError::Clock), "{input}");
    }
}

#[test]
fn dst_gap_is_typed_and_overlap_uses_first_occurrence() {
    let before_gap = New_York.with_ymd_and_hms(2026, 3, 8, 1, 0, 0).unwrap();
    assert_eq!(
        parse_clock("2:30", before_gap),
        Err(ParseError::NonexistentTime)
    );
    let before_overlap = New_York.with_ymd_and_hms(2026, 11, 1, 0, 30, 0).unwrap();
    assert_eq!(
        parse_clock("1:30", before_overlap).unwrap().timestamp(),
        1793511000
    );
}
