use crate::{preset::Preset, settings::Settings};
use caffeinate_core::{ClockFormat, State, Until, format_deadline};
use chrono::{DateTime, Local, TimeDelta, Timelike};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Indefinite,
    For(Preset),
    OpenCustom,
    Until(DateTime<Local>),
    Stop,
    ToggleLaunchAtLogin,
    ToggleKeepDisplayOn,
    InstallCli,
    Quit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliTool {
    NotInstalled,
    /// The directory that holds `caff`, as people write it.
    Installed(String),
}

pub struct MenuState {
    pub session: State,
    pub launch_at_login: bool,
    /// Absent where the app does not install `caff`.
    pub cli: Option<CliTool>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Status {
        label: String,
        active: bool,
    },
    Entry {
        label: String,
        action: Option<Action>,
        enabled: bool,
    },
    Check {
        label: String,
        action: Action,
        checked: bool,
    },
    Submenu {
        label: String,
        items: Vec<Item>,
    },
    Separator,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuModel {
    pub active: bool,
    pub items: Vec<Item>,
}

fn entry(label: impl Into<String>, action: Action, enabled: bool) -> Item {
    Item::Entry {
        label: label.into(),
        action: Some(action),
        enabled,
    }
}

pub fn menu_model(
    state: &MenuState,
    settings: &Settings,
    now: DateTime<Local>,
    clock_format: ClockFormat,
) -> MenuModel {
    let active = matches!(state.session, State::Active(_));
    let status = match &state.session {
        State::Idle => "Inactive".into(),
        State::Active(session) => match &session.until {
            Until::Indefinite => "Active indefinitely".into(),
            Until::At(at) => format!(
                "Active until {} ({} left)",
                format_deadline(at, &now, clock_format),
                remaining_label((at.signed_duration_since(now).num_seconds().max(0) + 59) / 60)
            ),
        },
    };
    let status = match &state.error {
        Some(error) => format!("{status} · {error}"),
        None => status,
    };
    let first = now
        .with_minute(0)
        .unwrap()
        .with_second(0)
        .unwrap()
        .with_nanosecond(0)
        .unwrap()
        + TimeDelta::hours(1);
    let until = (0..6)
        .map(|hour| {
            let at = first + TimeDelta::hours(hour);
            entry(
                format_deadline(&at, &now, clock_format),
                Action::Until(at),
                true,
            )
        })
        .collect();
    let mut preferences = vec![Item::Check {
        label: "Launch at Login".into(),
        action: Action::ToggleLaunchAtLogin,
        checked: state.launch_at_login,
    }];
    preferences.extend(state.cli.as_ref().map(|cli| match cli {
        CliTool::NotInstalled => entry("Install Command Line Tool", Action::InstallCli, true),
        CliTool::Installed(dir) => Item::Entry {
            label: format!("Command Line Tool: caff in {dir}"),
            action: None,
            enabled: false,
        },
    }));
    let items = vec![
        Item::Status {
            label: status,
            active,
        },
        Item::Separator,
        if active {
            entry("Turn Off", Action::Stop, true)
        } else {
            entry("Turn On", Action::Indefinite, true)
        },
        Item::Submenu {
            label: "For".into(),
            items: {
                let mut items: Vec<_> = settings
                    .durations
                    .iter()
                    .map(|preset| entry(preset.label(), Action::For(*preset), true))
                    .collect();
                if !items.is_empty() {
                    items.push(Item::Separator);
                }
                items.push(entry("Custom…", Action::OpenCustom, true));
                items
            },
        },
        Item::Submenu {
            label: "Until".into(),
            items: until,
        },
        Item::Check {
            label: "Also Keep Display On".into(),
            action: Action::ToggleKeepDisplayOn,
            checked: settings.keep_display_on,
        },
        Item::Separator,
        Item::Submenu {
            label: "Settings".into(),
            items: preferences,
        },
        entry("Quit Caffeinate", Action::Quit, true),
    ];
    MenuModel { active, items }
}

fn remaining_label(minutes: i64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, _) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, remainder) => format!("{hours} h {remainder} min"),
    }
}

impl MenuModel {
    pub fn same_structure(&self, other: &Self) -> bool {
        fn same(first: &[Item], second: &[Item]) -> bool {
            first.len() == second.len()
                && first.iter().zip(second).all(|(a, b)| match (a, b) {
                    (Item::Submenu { items: a, .. }, Item::Submenu { items: b, .. }) => same(a, b),
                    _ => std::mem::discriminant(a) == std::mem::discriminant(b),
                })
        }
        same(&self.items, &other.items)
    }
}
