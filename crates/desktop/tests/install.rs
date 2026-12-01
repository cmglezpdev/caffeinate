#![cfg(unix)]
use caffeinate_desktop::install::{InstallError, Method, directory_label, install, installed};
use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

struct Fixture {
    source: PathBuf,
    dirs: Vec<PathBuf>,
}

fn fixture(name: &str) -> Fixture {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("install-{name}"));
    let _ = fs::remove_dir_all(&root);
    let bundle = root.join("Caffeinate.app/Contents/MacOS");
    let bin = root.join("bin");
    fs::create_dir_all(&bundle).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let source = bundle.join("caff");
    fs::write(&source, "new caff").unwrap();
    Fixture {
        source,
        dirs: vec![root.join("absent"), bin],
    }
}

#[test]
fn link_runs_the_bundled_tool_and_repeats_safely() {
    let f = fixture("link");
    assert_eq!(installed(&f.source, &f.dirs, Method::Link), None);
    let target = install(&f.source, &f.dirs, Method::Link).unwrap();
    assert_eq!(target, f.dirs[1].join("caff"));
    assert_eq!(fs::read_to_string(&target).unwrap(), "new caff");
    assert_eq!(
        installed(&f.source, &f.dirs, Method::Link),
        Some(target.clone())
    );
    assert_eq!(install(&f.source, &f.dirs, Method::Link).unwrap(), target);
}

#[test]
fn copy_survives_the_bundle_disappearing() {
    let f = fixture("copy");
    let target = install(&f.source, &f.dirs, Method::Copy).unwrap();
    assert_eq!(
        installed(&f.source, &f.dirs, Method::Copy),
        Some(target.clone())
    );
    fs::remove_file(&f.source).unwrap();
    assert_eq!(fs::read_to_string(target).unwrap(), "new caff");
}

#[test]
fn a_link_to_a_moved_app_is_replaced() {
    let f = fixture("stale");
    let target = f.dirs[1].join("caff");
    symlink("/gone/Caffeinate.app/Contents/MacOS/caff", &target).unwrap();
    install(&f.source, &f.dirs, Method::Link).unwrap();
    assert_eq!(fs::read_to_string(target).unwrap(), "new caff");
}

#[test]
fn files_and_links_from_elsewhere_are_kept() {
    let f = fixture("occupied");
    let target = f.dirs[1].join("caff");
    for method in [Method::Link, Method::Copy] {
        fs::write(&target, "mine").unwrap();
        assert!(matches!(
            install(&f.source, &f.dirs, method),
            Err(InstallError::Occupied(path)) if path == target
        ));
        assert_eq!(fs::read_to_string(&target).unwrap(), "mine");
        fs::remove_file(&target).unwrap();
        symlink("/opt/other/caff", &target).unwrap();
        assert!(matches!(
            install(&f.source, &f.dirs, method),
            Err(InstallError::Occupied(_))
        ));
        assert_eq!(
            fs::read_link(&target).unwrap(),
            PathBuf::from("/opt/other/caff")
        );
        fs::remove_file(&target).unwrap();
    }
}

#[test]
fn missing_tool_and_missing_directories_are_errors() {
    let f = fixture("missing");
    assert!(matches!(
        install(&f.source, &f.dirs[..1], Method::Link),
        Err(InstallError::Io(_))
    ));
    fs::remove_file(&f.source).unwrap();
    assert!(matches!(
        install(&f.source, &f.dirs, Method::Link),
        Err(InstallError::Missing)
    ));
}

#[test]
fn an_app_opened_from_a_quarantine_path_is_refused() {
    let f = fixture("AppTranslocation");
    let moved = f.dirs[1].join("AppTranslocation/Caffeinate.app/Contents/MacOS");
    fs::create_dir_all(&moved).unwrap();
    let source = moved.join("caff");
    fs::write(&source, "new caff").unwrap();
    assert!(matches!(
        install(&source, &f.dirs, Method::Link),
        Err(InstallError::Temporary)
    ));
    assert!(!f.dirs[1].join("caff").exists());
}

#[test]
fn directory_labels_shorten_only_the_home_directory() {
    let home = Path::new("/Users/me");
    for (target, label) in [
        ("/Users/me/.local/bin/caff", "~/.local/bin"),
        ("/usr/local/bin/caff", "/usr/local/bin"),
        ("/Users/meg/bin/caff", "/Users/meg/bin"),
    ] {
        assert_eq!(directory_label(Path::new(target), home), label);
    }
}
