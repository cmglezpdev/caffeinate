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
