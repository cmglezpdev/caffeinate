use crate::model::UpdateStatus;
use serde::{Deserialize, Serialize, Serializer};

pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
    pub icon: &'static str,
}

pub struct Section {
    pub title: &'static str,
    pub links: &'static [Link],
}

pub const SECTIONS: [Section; 2] = [
    Section {
        title: "Caffeinate",
        links: &[
            Link {
                label: "Source code",
                url: "https://github.com/cmglezpdev/caffeinate",
                icon: "code",
            },
            Link {
                label: "Website",
                url: "https://caffeinate.cmglezp.dev",
                icon: "globe",
            },
        ],
    },
    Section {
        title: "Author",
        links: &[
            Link {
                label: "GitHub",
                url: "https://github.com/cmglezpdev",
                icon: "github",
            },
            Link {
                label: "LinkedIn",
                url: "https://www.linkedin.com/in/cmglezpdev/",
                icon: "linkedin",
            },
            Link {
                label: "X",
                url: "https://x.com/cmglezpdev",
                icon: "x",
            },
            Link {
                label: "Portfolio",
                url: "https://cmglezp.dev",
                icon: "user",
            },
        ],
    },
];

pub const COPYRIGHT: &str = "© 2026 Carlos Manuel Gonzalez Peña";

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum UpdateStep {
    Check,
    Download,
    Install,
}

#[derive(Serialize)]
pub struct UpdateView {
    pub text: String,
    #[serde(serialize_with = "serialize_button")]
    pub button: Option<(&'static str, UpdateStep)>,
}

fn serialize_button<S: Serializer>(
    button: &Option<(&'static str, UpdateStep)>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Button {
        label: &'static str,
        step: UpdateStep,
    }
    button
        .map(|(label, step)| Button { label, step })
        .serialize(serializer)
}

pub fn update_view(status: &UpdateStatus, session_active: bool) -> UpdateView {
    let (text, button) = match status {
        UpdateStatus::Idle => (
            String::new(),
            Some(("Check for Updates", UpdateStep::Check)),
        ),
        UpdateStatus::Checking => ("Checking for updates…".into(), None),
        UpdateStatus::UpToDate => ("Caffeinate is up to date.".into(), None),
        UpdateStatus::Available(version) => (
            format!("Caffeinate {version} is available."),
            Some(("Download", UpdateStep::Download)),
        ),
        UpdateStatus::Downloading { version, percent } => (
            format!("Downloading Caffeinate {version}… {percent}%"),
            None,
        ),
        UpdateStatus::Ready(version) => {
            let mut text =
                format!("Caffeinate {version} is ready. Caffeinate closes and opens again.");
            if session_active {
                text.push_str(" Your session ends.");
            }
            (text, Some(("Install and Restart", UpdateStep::Install)))
        }
        UpdateStatus::Installing(version) => (format!("Installing Caffeinate {version}…"), None),
    };
    UpdateView { text, button }
}
