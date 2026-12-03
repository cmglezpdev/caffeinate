use crate::{preset::Preset, settings::Settings};
use caffeinate_core::{ClockFormat, PowerAction, State, Until, format_deadline};
use chrono::{DateTime, Local, TimeDelta, Timelike};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Indefinite,
    For(Preset),
    OpenCustom,
    OpenAbout,
    Until(DateTime<Local>),
    Then(Option<PowerAction>),
    Stop,
    ToggleLaunchAtLogin,
    ToggleKeepDisplayOn,
    InstallCli,
    CheckForUpdates,
    DownloadUpdate,
    InstallUpdate,
    Quit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliTool {
    NotInstalled,
    /// The directory that holds `caff`, as people write it.
    Installed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(String),
    Downloading { version: String, percent: u8 },
    Ready(String),
    Installing(String),
}

pub struct MenuState {
    pub session: State,
    pub then: Option<PowerAction>,
    pub launch_at_login: bool,
    /// Absent where the app does not install `caff`.
    pub cli: Option<CliTool>,
    /// Absent where the app cannot replace itself.
    pub update: Option<UpdateStatus>,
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

fn disabled(label: String) -> Item {
    Item::Entry {
        label,
        action: None,
        enabled: false,
    }
}

pub fn power_action_due(deadline: DateTime<Local>, now: DateTime<Local>) -> bool {
    now >= deadline && now - deadline < TimeDelta::minutes(1)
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
            Until::At(at) => {
                let mut status = format!(
                    "Active until {} ({} left)",
                    format_deadline(at, &now, clock_format),
                    remaining_label((at.signed_duration_since(now).num_seconds().max(0) + 59) / 60)
                );
                if let Some(action) = state.then {
                    status.push_str(&format!(", then {}", action.label()));
                }
                status
            }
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
        CliTool::Installed(dir) => disabled(format!("Command Line Tool: caff in {dir}")),
    }));
    preferences.push(Item::Separator);
    preferences.push(disabled(format!("Version {}", env!("CARGO_PKG_VERSION"))));
    preferences.extend(state.update.as_ref().map(|update| match update {
        UpdateStatus::Idle | UpdateStatus::UpToDate => {
            entry("Check for Updates", Action::CheckForUpdates, true)
        }
        UpdateStatus::Checking => disabled("Checking for Updates…".into()),
        UpdateStatus::Available(version) => entry(
            format!("Download Caffeinate {version}"),
            Action::DownloadUpdate,
            true,
        ),
        UpdateStatus::Downloading { version, percent } => {
            disabled(format!("Downloading Caffeinate {version}… {percent}%"))
        }
        UpdateStatus::Ready(version) => entry(
            format!("Install Caffeinate {version} and Restart"),
            Action::InstallUpdate,
            true,
        ),
        UpdateStatus::Installing(version) => disabled(format!("Installing Caffeinate {version}…")),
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
        Item::Submenu {
            label: "When Time Ends".into(),
            items: {
                let mut items = vec![
                    Item::Check {
                        label: "Do Nothing".into(),
                        action: Action::Then(None),
                        checked: state.then.is_none(),
                    },
                    Item::Separator,
                ];
                items.extend(PowerAction::ALL.map(|action| Item::Check {
                    label: action.label().into(),
                    action: Action::Then(Some(action)),
                    checked: state.then == Some(action),
                }));
                items
            },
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
        entry("About Caffeinate", Action::OpenAbout, true),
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
