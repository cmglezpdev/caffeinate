use caffeinate_core::{ClockFormat, PowerAction, Session, State, Until};
use caffeinate_desktop::{
    model::{Action, CliTool, Item, MenuState, UpdateStatus, menu_model, power_action_due},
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
            then: None,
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
fn only_timed_sessions_show_the_power_action() {
    for (then, suffix) in [
        (None, ""),
        (Some(PowerAction::Sleep), ", then Sleep"),
        (Some(PowerAction::Restart), ", then Restart"),
        (Some(PowerAction::ShutDown), ", then Shut Down"),
    ] {
        for (session, expected) in [
            (State::Idle, "Inactive".to_string()),
            (
                State::Active(Session {
                    until: Until::Indefinite,
                    keep_display_on: false,
                }),
                "Active indefinitely".into(),
            ),
            (
                State::Active(Session {
                    until: Until::At(now() + chrono::TimeDelta::hours(2)),
                    keep_display_on: false,
                }),
                format!("Active until 1:30 AM tomorrow (2 h left){suffix}"),
            ),
        ] {
            let m = menu_model(
                &MenuState {
                    session,
                    then,
                    launch_at_login: false,
                    cli: None,
                    update: None,
                    error: None,
                },
                &Settings::default(),
                now(),
                ClockFormat::TwelveHour,
            );
            assert_eq!(status(&m), expected);
        }
    }
}

#[test]
fn when_time_ends_checks_only_the_chosen_action() {
    for then in [
        None,
        Some(PowerAction::Sleep),
        Some(PowerAction::Restart),
        Some(PowerAction::ShutDown),
    ] {
        let m = menu_model(
            &MenuState {
                session: State::Idle,
                then,
                launch_at_login: false,
                cli: None,
                update: None,
                error: None,
            },
            &Settings::default(),
            now(),
            ClockFormat::TwelveHour,
        );
        let until = m
            .items
            .iter()
            .position(|item| matches!(item, Item::Submenu { label, .. } if label == "Until"))
            .expect("Until submenu");
        let Item::Submenu { label, items } = &m.items[until + 1] else {
            panic!("When Time Ends submenu follows Until")
        };
        assert_eq!(label, "When Time Ends");
        assert_eq!(items.len(), 5);
        assert_eq!(items[1], Item::Separator);
        let checks: Vec<_> = items
            .iter()
            .filter_map(|item| match item {
                Item::Check {
                    label,
                    action,
                    checked,
                } => Some((label.as_str(), action.clone(), *checked)),
                _ => None,
            })
            .collect();
        assert_eq!(
            checks,
            [
                ("Do Nothing", Action::Then(None), then.is_none()),
                (
                    "Sleep",
                    Action::Then(Some(PowerAction::Sleep)),
                    then == Some(PowerAction::Sleep),
                ),
                (
                    "Restart",
                    Action::Then(Some(PowerAction::Restart)),
                    then == Some(PowerAction::Restart),
                ),
                (
                    "Shut Down",
                    Action::Then(Some(PowerAction::ShutDown)),
                    then == Some(PowerAction::ShutDown),
                ),
            ]
        );
    }
}

#[test]
fn power_action_is_due_only_in_the_first_minute_after_the_deadline() {
    let deadline = now();
    for (late_milliseconds, expected) in [
        (-1, false),
        (0, true),
        (59_999, true),
        (60_000, false),
        (60_001, false),
        (3_600_000, false),
    ] {
        assert_eq!(
            power_action_due(
                deadline,
                deadline + chrono::TimeDelta::milliseconds(late_milliseconds),
            ),
            expected,
            "{late_milliseconds} ms after the deadline",
        );
    }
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
            then: None,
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
                then: None,
                launch_at_login,
                cli: None,
                update: None,
                error: None,
            },
            &Settings {
                keep_display_on,
                ..Settings::default()
            },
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
                ("Do Nothing", true),
                ("Sleep", false),
                ("Restart", false),
                ("Shut Down", false),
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
                then: None,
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

fn with_durations(minutes: &[u32]) -> caffeinate_desktop::model::MenuModel {
    menu_model(
        &MenuState {
            session: State::Idle,
            then: None,
            launch_at_login: false,
            cli: None,
            update: None,
            error: None,
        },
        &Settings {
            durations: minutes
                .iter()
                .map(|minutes| caffeinate_desktop::preset::Preset::try_from(*minutes).unwrap())
                .collect(),
            ..Settings::default()
        },
        now(),
        ClockFormat::TwelveHour,
    )
}

#[test]
fn for_menu_shows_sorted_presets_and_always_offers_custom() {
    for (minutes, labels) in [
        (vec![], vec![]),
        (
            vec![40, 60, 120, 180],
            vec!["40 minutes", "1 hour", "2 hours", "3 hours"],
        ),
        (
            vec![360, 20, 90, 20],
            vec!["20 minutes", "1 hour 30 minutes", "6 hours"],
        ),
    ] {
        let m = with_durations(&minutes);
        let Item::Submenu { label, items } = &m.items[3] else {
            panic!("For submenu")
        };
        assert_eq!(label, "For");
        let presets: Vec<_> = items
            .iter()
            .filter_map(|item| match item {
                Item::Entry {
                    label,
                    action: Some(Action::For(preset)),
                    enabled: true,
                } => Some((label.as_str(), *preset)),
                _ => None,
            })
            .collect();
        assert_eq!(
            presets.iter().map(|(label, _)| *label).collect::<Vec<_>>(),
            labels
        );
        for (label, preset) in &presets {
            assert_eq!(*label, preset.label());
        }
        assert_eq!(
            items.last(),
            Some(&Item::Entry {
                label: "Custom…".into(),
                action: Some(Action::OpenCustom),
                enabled: true
            })
        );
        assert_eq!(
            items
                .iter()
                .filter(|item| matches!(item, Item::Separator))
                .count(),
            usize::from(!labels.is_empty())
        );
        assert_eq!(
            items.len(),
            presets.len() + 1 + usize::from(!presets.is_empty())
        );
        if !presets.is_empty() {
            assert_eq!(items[items.len() - 2], Item::Separator);
        }
    }
}

fn version_line() -> Item {
    Item::Entry {
        label: format!("Version {}", env!("CARGO_PKG_VERSION")),
        action: None,
        enabled: false,
    }
}

#[test]
fn remaining_time_uses_hours_and_minutes_and_rounds_up() {
    for (seconds, expected) in [
        (0, "0 min left"),
        (1, "1 min left"),
        (42 * 60, "42 min left"),
        (3599, "1 h left"),
        (6 * 3600, "6 h left"),
        (5 * 3600 + 12 * 60, "5 h 12 min left"),
        (48 * 3600, "48 h left"),
    ] {
        let m = model(
            State::Active(Session {
                until: Until::At(now() + chrono::TimeDelta::seconds(seconds)),
                keep_display_on: false,
            }),
            ClockFormat::TwelveHour,
        );
        assert!(
            status(&m).ends_with(&format!("({expected})")),
            "{}",
            status(&m)
        );
    }
}

#[test]
fn structure_changes_only_when_item_kinds_or_nested_counts_change() {
    let original = with_durations(&[40, 60]);
    assert!(original.same_structure(&with_durations(&[20, 90])));
    assert!(!original.same_structure(&with_durations(&[])));
    assert!(!original.same_structure(&with_durations(&[40, 60, 120])));
    let active = model(
        State::Active(Session {
            until: Until::Indefinite,
            keep_display_on: false,
        }),
        ClockFormat::TwelveHour,
    );
    assert!(model(State::Idle, ClockFormat::TwelveHour).same_structure(&active));
    let mut different_kind = original.clone();
    let Item::Submenu { items, .. } = &mut different_kind.items[3] else {
        panic!("For submenu")
    };
    items[0] = Item::Separator;
    assert!(!original.same_structure(&different_kind));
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
                then: None,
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
        (
            UpdateStatus::UpToDate,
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

#[test]
fn about_opens_from_the_tray_immediately_before_quit() {
    let m = model(State::Idle, ClockFormat::TwelveHour);
    let quit = m
        .items
        .iter()
        .position(|item| {
            matches!(
                item,
                Item::Entry {
                    action: Some(Action::Quit),
                    ..
                }
            )
        })
        .expect("Quit Caffeinate item");
    assert_eq!(
        m.items[quit - 1],
        Item::Entry {
            label: "About Caffeinate".into(),
            action: Some(Action::OpenAbout),
            enabled: true,
        },
    );
}
