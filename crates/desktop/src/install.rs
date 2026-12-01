//! Puts the bundled `caff` in a directory that shells search.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// The bundle stays where it is, so a link follows app updates.
    Link,
    /// An AppImage mounts its bundle only while it runs.
    Copy,
}

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error("the app does not contain caff")]
    Missing,
    #[error("move Caffeinate to Applications first")]
    Temporary,
    #[error("{0} already exists and was not installed by Caffeinate")]
    Occupied(PathBuf),
    #[error("could not install caff: {0}")]
    Io(#[from] io::Error),
}

pub fn installed(source: &Path, dirs: &[PathBuf], method: Method) -> Option<PathBuf> {
    dirs.iter()
        .map(|dir| dir.join("caff"))
        .find(|target| match method {
            Method::Link => fs::read_link(target).is_ok_and(|to| to == source),
            Method::Copy => {
                matches!((fs::read(target), fs::read(source)), (Ok(a), Ok(b)) if a == b)
            }
        })
}

/// The directory of `target`, with the home directory written as `~`.
pub fn directory_label(target: &Path, home: &Path) -> String {
    let dir = target.parent().unwrap_or(target);
    match dir.strip_prefix(home) {
        Ok(rest) => Path::new("~").join(rest).display().to_string(),
        Err(_) => dir.display().to_string(),
    }
}

/// Whether macOS runs the app from a disk image or a quarantine path.
pub fn is_temporary(path: &Path) -> bool {
    let text = path.to_string_lossy();
    text.starts_with("/Volumes/") || text.contains("/AppTranslocation/")
}

/// Install into the first of `dirs` that accepts the file.
pub fn install(source: &Path, dirs: &[PathBuf], method: Method) -> Result<PathBuf, InstallError> {
    if !source.is_file() {
        return Err(InstallError::Missing);
    }
    if method == Method::Link && is_temporary(source) {
        return Err(InstallError::Temporary);
    }
    if let Some(target) = installed(source, dirs, method) {
        return Ok(target);
    }
    let mut last = InstallError::Io(io::ErrorKind::NotFound.into());
    for dir in dirs {
        let target = dir.join("caff");
        match fs::read_link(&target) {
            Ok(to) if to.ends_with("Caffeinate.app/Contents/MacOS/caff") => {
                if let Err(error) = fs::remove_file(&target) {
                    last = error.into();
                    continue;
                }
            }
            _ if fs::symlink_metadata(&target).is_ok() => {
                return Err(InstallError::Occupied(target));
            }
            _ => {}
        }
        match place(source, &target, method) {
            Ok(()) => return Ok(target),
            Err(error) => last = error.into(),
        }
    }
    Err(last)
}

fn place(source: &Path, target: &Path, method: Method) -> io::Result<()> {
    match method {
        Method::Copy => fs::copy(source, target).map(drop),
        #[cfg(unix)]
        Method::Link => std::os::unix::fs::symlink(source, target),
        #[cfg(not(unix))]
        Method::Link => Err(io::ErrorKind::Unsupported.into()),
    }
}
