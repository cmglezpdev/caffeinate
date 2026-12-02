use caffeinate_desktop::settings::Settings;
use std::{fs, path::PathBuf};

fn path(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    dir.join("config").join("settings.json")
}

#[test]
fn missing_file_means_the_display_may_sleep() {
    assert!(!Settings::load(&path("missing")).keep_display_on);
}

#[test]
fn corrupt_file_means_the_display_may_sleep() {
    let path = path("corrupt");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    for bytes in ["", "{", "[]", "{\"keep_display_on\": \"yes\"}"] {
        fs::write(&path, bytes).unwrap();
        assert!(!Settings::load(&path).keep_display_on, "{bytes}");
    }
}

#[test]
fn saved_choice_survives_a_reload_in_both_directions() {
    let path = path("saved");
    for keep_display_on in [true, false] {
        Settings {
            keep_display_on,
            ..Settings::default()
        }
        .save(&path)
        .unwrap();
        assert_eq!(Settings::load(&path).keep_display_on, keep_display_on);
    }
}

#[test]
fn unwritable_location_is_an_error() {
    let file = path("blocked");
    fs::create_dir_all(file.parent().unwrap().parent().unwrap()).unwrap();
    fs::write(file.parent().unwrap(), "not a directory").unwrap();
    assert!(Settings::default().save(&file).is_err());
}

#[test]
fn old_settings_get_defaults_and_an_empty_list_stays_empty() {
    let defaults = Settings::default().durations;
    assert_eq!(
        defaults.iter().copied().map(u32::from).collect::<Vec<_>>(),
        [40, 60, 120, 180]
    );
    let old: Settings = serde_json::from_str(r#"{"keep_display_on":true}"#).unwrap();
    assert!(old.keep_display_on);
    assert_eq!(old.durations, defaults);
    let empty: Settings = serde_json::from_str(r#"{"durations":[]}"#).unwrap();
    assert!(empty.durations.is_empty());
    assert_eq!(
        serde_json::from_str::<Settings>(&serde_json::to_string(&empty).unwrap()).unwrap(),
        empty
    );
}

#[test]
fn duration_lists_are_sorted_unique_and_survive_saving() {
    let settings: Settings = serde_json::from_str(r#"{"durations":[360,20,60,20]}"#).unwrap();
    assert_eq!(
        serde_json::to_value(&settings).unwrap()["durations"],
        serde_json::json!([20, 60, 360])
    );
    let file = path("durations");
    settings.save(&file).unwrap();
    assert_eq!(Settings::load(&file), settings);
}
