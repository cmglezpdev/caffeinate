use caffeinate_core::{ClockFormat, Session, State, Until};
use caffeinate_desktop::{
    model::{Action, CliTool, Item, MenuState, UpdateStatus, menu_model},
    settings::Settings,
};
use chrono::{Local, TimeZone};
fn now() -> chrono::DateTime<Local> {
    Local.with_ymd_and_hms(2026, 11, 29, 23, 30, 0).unwrap()
}
fn model(state: State, format: ClockFormat) -> caffeinate_desktop::model::MenuModel {
    menu_model(
        &MenuState {
            session: state,
            launch_at_login: false,
            cli: None,
            update: None,
            error: None,
        },
        &Settings::default(),
        now(),
        format,
    )
}
fn status(model: &caffeinate_desktop::model::MenuModel) -> &str {
    match &model.items[0] {
        Item::Status { label, active } if *active == model.active => label,
        _ => panic!("status that matches the session"),
    }
}
fn flat(items: &[Item]) -> Vec<&Item> {
    items
        .iter()
        .flat_map(|item| match item {
            Item::Submenu { items, .. } => flat(items),
            _ => vec![item],
        })
        .collect()
}
fn settings_items(model: &caffeinate_desktop::model::MenuModel) -> &[Item] {
    model
        .items
        .iter()
        .find_map(|item| match item {
            Item::Submenu { label, items } if label == "Settings" => Some(items.as_slice()),
            _ => None,
        })
        .expect("Settings submenu")
}
#[test]
fn idle() {
    let m = model(State::Idle, ClockFormat::TwelveHour);
    assert_eq!(status(&m), "Inactive");
    assert!(!m.active);
}

#[test]
fn one_item_turns_the_session_on_and_off() {
    let active = |until| {
        State::Active(Session {
            until,
            keep_display_on: false,
        })
    };
    let deadline = Until::At(now() + chrono::TimeDelta::hours(1));
    for (state, label, action) in [
        (State::Idle, "Turn On", Action::Indefinite),
        (active(Until::Indefinite), "Turn Off", Action::Stop),
        (active(deadline), "Turn Off", Action::Stop),
    ] {
        let m = model(state, ClockFormat::TwelveHour);
        let switches: Vec<_> = m
            .items
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    Item::Entry {
                        action: Some(Action::Indefinite | Action::Stop),
                        ..
                    }
                )
            })
            .collect();
        assert_eq!(
            switches,
            [&Item::Entry {
                label: label.into(),
                action: Some(action),
                enabled: true,
            }]
        );
    }
}

#[test]
fn indefinite() {
    let m = model(
        State::Active(Session {
            until: Until::Indefinite,
            keep_display_on: false,
        }),
        ClockFormat::TwelveHour,
    );
    assert_eq!(status(&m), "Active indefinitely");
    assert!(m.active);
}
#[test]
fn deadline_and_clock_formats() {
    let at = now() + chrono::TimeDelta::minutes(42);
    let state = State::Active(Session {
        until: Until::At(at),
        keep_display_on: false,
    });
    assert_eq!(
        status(&model(state.clone(), ClockFormat::TwelveHour)),
        "Active until 12:12 AM tomorrow (42 min left)"
    );
    assert_eq!(
        status(&model(state, ClockFormat::TwentyFourHour)),
        "Active until 00:12 tomorrow (42 min left)"
    );
}
#[test]
fn until_crosses_midnight() {
    for (format, labels) in [
        (
            ClockFormat::TwelveHour,
            vec![
                "12:00 AM tomorrow",
                "1:00 AM tomorrow",
                "2:00 AM tomorrow",
                "3:00 AM tomorrow",
                "4:00 AM tomorrow",
                "5:00 AM tomorrow",
            ],
        ),
        (
            ClockFormat::TwentyFourHour,
            vec![
                "00:00 tomorrow",
                "01:00 tomorrow",
                "02:00 tomorrow",
                "03:00 tomorrow",
                "04:00 tomorrow",
                "05:00 tomorrow",
            ],
        ),
    ] {
        let m = model(State::Idle, format);
        let Item::Submenu { items, .. } = &m.items[4] else {
            panic!("Until submenu")
        };
        for (item, expected) in items.iter().zip(labels) {
            let Item::Entry {
                label,
                action: Some(Action::Until(at)),
                ..
            } = item
            else {
                panic!("deadline action")
            };
            assert_eq!(label, expected);
            assert!(at > &now());
        }
        assert_eq!(items.len(), 6);
    }
}
#[test]
fn acquisition_error_is_visible() {
    let m = menu_model(
        &MenuState {
            session: State::Idle,
            launch_at_login: false,
            cli: None,
            update: None,
            error: Some("could not prevent sleep: denied".into()),
        },
        &Settings::default(),
        now(),
        ClockFormat::TwelveHour,
    );
    assert!(status(&m).contains("could not prevent sleep: denied"));
}

#[test]
fn checkboxes_show_the_current_choices() {
    for (launch_at_login, keep_display_on) in [(true, false), (false, true)] {
        let m = menu_model(
            &MenuState {
                session: State::Idle,
                launch_at_login,
                cli: None,
                update: None,
                error: None,
            },
            &Settings { keep_display_on },
            now(),
            ClockFormat::TwelveHour,
        );
        let checks: Vec<_> = flat(&m.items)
            .into_iter()
            .filter_map(|item| match item {
                Item::Check { label, checked, .. } => Some((label.as_str(), *checked)),
                _ => None,
            })
            .collect();
        assert_eq!(
            checks,
            [
                ("Also Keep Display On", keep_display_on),
                ("Launch at Login", launch_at_login)
            ]
        );
    }
}

#[test]
fn command_line_tool_entry_follows_its_installation() {
    let entry = |cli| {
        let m = menu_model(
            &MenuState {
                session: State::Idle,
                launch_at_login: false,
                cli,
                update: None,
                error: None,
            },
            &Settings::default(),
            now(),
            ClockFormat::TwelveHour,
        );
        settings_items(&m).iter().find_map(|item| match item {
            Item::Entry { label, enabled, .. } if label.contains("Command Line Tool") => {
                Some((label.clone(), *enabled))
            }
            _ => None,
        })
    };
    assert_eq!(entry(None), None);
    assert_eq!(
        entry(Some(CliTool::NotInstalled)),
        Some(("Install Command Line Tool".into(), true))
    );
    assert_eq!(
        entry(Some(CliTool::Installed("~/.local/bin".into()))),
        Some(("Command Line Tool: caff in ~/.local/bin".into(), false))
    );
}

fn version_line() -> Item {
    Item::Entry {
        label: format!("Version {}", env!("CARGO_PKG_VERSION")),
        action: None,
        enabled: false,
    }
}

#[test]
fn settings_show_the_running_version() {
    let m = model(State::Idle, ClockFormat::TwelveHour);
    assert!(settings_items(&m).contains(&version_line()));
}

#[test]
fn update_item_offers_the_next_step() {
    let item = |update| {
        let m = menu_model(
            &MenuState {
                session: State::Idle,
                launch_at_login: false,
                cli: None,
                update,
                error: None,
            },
            &Settings::default(),
            now(),
            ClockFormat::TwelveHour,
        );
        let items = settings_items(&m);
        let version = items
            .iter()
            .position(|item| *item == version_line())
            .expect("version line");
        items.get(version + 1).cloned()
    };
    let version = || "0.2.0".to_string();
    for (status, label, action) in [
        (
            UpdateStatus::Idle,
            "Check for Updates",
            Some(Action::CheckForUpdates),
        ),
        (UpdateStatus::Checking, "Checking for Updates…", None),
        (
            UpdateStatus::Available(version()),
            "Download Caffeinate 0.2.0",
            Some(Action::DownloadUpdate),
        ),
        (
            UpdateStatus::Downloading {
                version: version(),
                percent: 45,
            },
            "Downloading Caffeinate 0.2.0… 45%",
            None,
        ),
        (
            UpdateStatus::Ready(version()),
            "Install Caffeinate 0.2.0 and Restart",
            Some(Action::InstallUpdate),
        ),
        (
            UpdateStatus::Installing(version()),
            "Installing Caffeinate 0.2.0…",
            None,
        ),
    ] {
        assert_eq!(
            item(Some(status)),
            Some(Item::Entry {
                label: label.into(),
                enabled: action.is_some(),
                action,
            })
        );
    }
    assert_eq!(item(None), None);
}
