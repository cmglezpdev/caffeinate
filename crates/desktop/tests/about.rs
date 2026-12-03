use caffeinate_desktop::about::SECTIONS;
use std::collections::HashSet;

#[test]
fn links_open_websites_or_email() {
    for link in SECTIONS.iter().flat_map(|section| section.links) {
        assert!(
            link.url.starts_with("https://") || link.url.starts_with("mailto:"),
            "{}: {}",
            link.label,
            link.url,
        );
    }
}

#[test]
fn link_labels_are_unique() {
    let links: Vec<_> = SECTIONS.iter().flat_map(|section| section.links).collect();
    let labels: HashSet<_> = links.iter().map(|link| link.label).collect();
    assert_eq!(labels.len(), links.len());
}

#[test]
fn source_code_link_matches_the_package_repository() {
    let source = SECTIONS
        .iter()
        .flat_map(|section| section.links)
        .find(|link| link.label == "Source code")
        .unwrap();
    assert_eq!(source.url, env!("CARGO_PKG_REPOSITORY"));
}

#[test]
fn updates_offer_the_next_step_and_explain_the_current_status() {
    use caffeinate_desktop::{
        about::{Button, UpdateStep, update_view},
        model::UpdateStatus,
    };

    for (status, text, button) in [
        (
            UpdateStatus::Idle,
            "",
            Some(Button {
                label: "Check for Updates",
                step: UpdateStep::Check,
            }),
        ),
        (UpdateStatus::Checking, "Checking for updates…", None),
        (UpdateStatus::UpToDate, "Caffeinate is up to date.", None),
        (
            UpdateStatus::Available("0.6.0".into()),
            "Caffeinate 0.6.0 is available.",
            Some(Button {
                label: "Download",
                step: UpdateStep::Download,
            }),
        ),
        (
            UpdateStatus::Downloading {
                version: "0.6.0".into(),
                percent: 45,
            },
            "Downloading Caffeinate 0.6.0… 45%",
            None,
        ),
        (
            UpdateStatus::Ready("0.6.0".into()),
            "Caffeinate 0.6.0 is ready. Caffeinate closes and opens again.",
            Some(Button {
                label: "Install and Restart",
                step: UpdateStep::Install,
            }),
        ),
        (
            UpdateStatus::Installing("0.6.0".into()),
            "Installing Caffeinate 0.6.0…",
            None,
        ),
    ] {
        for session_active in [false, true] {
            let view = update_view(&status, session_active);
            let expected = if session_active && matches!(status, UpdateStatus::Ready(_)) {
                format!("{text} Your session ends.")
            } else {
                text.into()
            };
            assert_eq!(view.text, expected, "{status:?}");
            assert_eq!(view.button, button, "{status:?}");
            assert_eq!(
                serde_json::to_value(&view).unwrap(),
                serde_json::json!({
                    "text": expected,
                    "button": button.map(|Button { label, step }| serde_json::json!({ "label": label, "step": step })),
                }),
            );
        }
    }
    for (step, wire) in [
        (UpdateStep::Check, "check"),
        (UpdateStep::Download, "download"),
        (UpdateStep::Install, "install"),
    ] {
        assert_eq!(serde_json::to_value(step).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<UpdateStep>(wire.into()).unwrap(),
            step
        );
    }
}
