use caffeinate_desktop::about::LINKS;
use std::collections::HashSet;

#[test]
fn links_open_websites_or_email() {
    for link in LINKS {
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
    let labels: HashSet<_> = LINKS.iter().map(|link| link.label).collect();
    assert_eq!(labels.len(), LINKS.len());
}

#[test]
fn source_code_link_matches_the_package_repository() {
    let source = LINKS
        .iter()
        .find(|link| link.label == "Source code")
        .unwrap();
    assert_eq!(source.url, env!("CARGO_PKG_REPOSITORY"));
}

#[test]
fn about_icon_matches_the_app_icon() {
    assert_eq!(
        include_bytes!("../dist/icon.svg"),
        include_bytes!("../icons/icon.svg"),
    );
}
