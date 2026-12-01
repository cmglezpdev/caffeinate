use caffeinate_core::{ClockFormat, clock_format, format_deadline};
use chrono::{TimeZone, Utc};

#[test]
fn deadline_labels_respect_clock_and_date() {
    let now = Utc.with_ymd_and_hms(2026, 11, 29, 17, 18, 0).unwrap();
    let today = Utc.with_ymd_and_hms(2026, 11, 29, 18, 0, 0).unwrap();
    let tomorrow = Utc.with_ymd_and_hms(2026, 11, 30, 0, 0, 0).unwrap();
    assert_eq!(
        format_deadline(&today, &now, ClockFormat::TwelveHour),
        "6:00 PM"
    );
    assert_eq!(
        format_deadline(&today, &now, ClockFormat::TwentyFourHour),
        "18:00"
    );
    assert_eq!(
        format_deadline(&tomorrow, &now, ClockFormat::TwelveHour),
        "12:00 AM tomorrow"
    );
    assert_eq!(
        format_deadline(&tomorrow, &now, ClockFormat::TwentyFourHour),
        "00:00 tomorrow"
    );
}

#[test]
fn system_clock_preference_is_readable() {
    assert!(matches!(
        clock_format(),
        ClockFormat::TwelveHour | ClockFormat::TwentyFourHour
    ));
}
