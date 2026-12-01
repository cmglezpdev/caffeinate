use caffeinate_desktop::{custom::InputError, preset::Preset};
use chrono::TimeDelta;

#[test]
fn labels_and_parsing_round_trip_for_every_valid_preset() {
    for minutes in 1..=1440 {
        let preset = Preset::try_from(minutes).unwrap();
        assert_eq!(Preset::parse(&preset.label()), Ok(preset));
        assert_eq!(preset.delta(), TimeDelta::minutes(i64::from(minutes)));
        assert_eq!(
            serde_json::from_str::<Preset>(&serde_json::to_string(&preset).unwrap()).unwrap(),
            preset
        );
    }
    for (input, label) in [
        ("1m", "1 minute"),
        ("40m", "40 minutes"),
        ("60m", "1 hour"),
        ("90m", "1 hour 30 minutes"),
        ("2h", "2 hours"),
        ("60s", "1 minute"),
    ] {
        assert_eq!(Preset::parse(input).unwrap().label(), label);
    }
}

#[test]
fn invalid_presets_cannot_enter_through_parsing_or_deserialization() {
    for (input, error) in [
        ("6pm", InputError::Duration),
        ("0m", InputError::Duration),
        ("90s", InputError::WholeMinutes),
        ("25h", InputError::TooLong),
        ("18446744073709551615h", InputError::Overflow),
    ] {
        assert_eq!(Preset::parse(input), Err(error));
    }
    for json in ["0", "1441", "-1", "1.5", "4294967296", "null", "\"40\""] {
        assert!(serde_json::from_str::<Preset>(json).is_err(), "{json}");
    }
    assert!(Preset::try_from(0).is_err());
    assert!(Preset::try_from(1441).is_err());
}
