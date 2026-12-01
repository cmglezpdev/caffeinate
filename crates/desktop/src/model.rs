use caffeinate_core::{ClockFormat, State, Until, format_deadline};
use chrono::{DateTime, Local, TimeDelta, Timelike};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Indefinite,
    ForMinutes(i64),
    Until(DateTime<Local>),
    Stop,
    Quit,
}

#[derive(Default)]
pub struct Settings;

pub struct MenuState {
    pub session: State,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Entry {
        label: String,
        action: Option<Action>,
        enabled: bool,
    },
    Submenu {
        label: String,
        items: Vec<Item>,
    },
    Separator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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
    _settings: &Settings,
    now: DateTime<Local>,
    clock_format: ClockFormat,
) -> MenuModel {
    let active = matches!(state.session, State::Active(_));
    let status = match &state.session {
        State::Idle => "Inactive".into(),
        State::Active(session) => match &session.until {
            Until::Indefinite => "Active indefinitely".into(),
            Until::At(at) => format!(
                "Active until {} ({} min left)",
                format_deadline(at, &now, clock_format),
                (at.signed_duration_since(now).num_seconds().max(0) + 59) / 60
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
    MenuModel {
        active,
        items: vec![
            Item::Entry {
                label: status,
                action: None,
                enabled: false,
            },
            Item::Separator,
            entry("Keep Awake Indefinitely", Action::Indefinite, true),
            Item::Submenu {
                label: "For".into(),
                items: [
                    (40, "40 minutes"),
                    (60, "1 hour"),
                    (120, "2 hours"),
                    (180, "3 hours"),
                ]
                .into_iter()
                .map(|(minutes, label)| entry(label, Action::ForMinutes(minutes), true))
                .collect(),
            },
            Item::Submenu {
                label: "Until".into(),
                items: until,
            },
            entry("Turn Off", Action::Stop, active),
            Item::Separator,
            entry("Quit", Action::Quit, true),
        ],
    }
}
