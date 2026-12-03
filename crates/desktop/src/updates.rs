use caffeinate_desktop::{
    install::{InstallError, is_temporary},
    model::{Action, UpdateStatus},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    time::Duration,
};
use tauri::utils::platform::{bundle_type, current_exe};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

#[derive(Default)]
pub enum Updates {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(Arc<Update>),
    Downloading(Arc<Update>, Arc<AtomicU8>),
    Ready(Arc<Update>, Arc<Vec<u8>>),
    Installing(Arc<Update>, Arc<Vec<u8>>),
}

pub enum Outcome {
    Checked(Result<Option<Arc<Update>>, String>),
    Downloaded(Result<Vec<u8>, String>),
    Installed(Result<(), String>),
}

pub enum Next {
    Nothing,
    Show(Prompt),
    Restart,
}

impl Updates {
    /// Other builds have no installer that can replace them. The updater would put the app
    /// in the directory of a `cargo run` binary.
    pub fn supported() -> bool {
        if cfg!(target_os = "macos") {
            current_exe().is_ok_and(|exe| {
                exe.parent()
                    .is_some_and(|dir| dir.ends_with("Contents/MacOS"))
            })
        } else {
            bundle_type().is_some()
        }
    }

    pub fn status(&self) -> UpdateStatus {
        match self {
            Self::Idle => UpdateStatus::Idle,
            Self::Checking => UpdateStatus::Checking,
            Self::UpToDate => UpdateStatus::UpToDate,
            Self::Available(update) => UpdateStatus::Available(update.version.clone()),
            Self::Downloading(update, percent) => UpdateStatus::Downloading {
                version: update.version.clone(),
                percent: percent.load(Ordering::Relaxed),
            },
            Self::Ready(update, _) => UpdateStatus::Ready(update.version.clone()),
            Self::Installing(update, _) => UpdateStatus::Installing(update.version.clone()),
        }
    }

    pub fn check(&mut self, app: &tauri::AppHandle, report: impl FnOnce(Outcome) + Send + 'static) {
        if !matches!(self, Self::Idle | Self::UpToDate) {
            return;
        }
        *self = Self::Checking;
        let app = app.clone();
        tauri::async_runtime::spawn(async move { report(Outcome::Checked(find(&app).await)) });
    }

    pub fn download(&mut self, report: impl FnOnce(Outcome) + Send + 'static) {
        let Self::Available(update) = self else {
            return;
        };
        let (update, percent) = (update.clone(), Arc::new(AtomicU8::new(0)));
        *self = Self::Downloading(update.clone(), percent.clone());
        tauri::async_runtime::spawn(async move {
            let mut received = 0;
            let bytes = update
                .download(
                    |length, total| {
                        received += length as u64;
                        if let Some(total) = total.filter(|total| *total > 0) {
                            percent
                                .store((received * 100 / total).min(100) as u8, Ordering::Relaxed);
                        }
                    },
                    || {},
                )
                .await;
            report(Outcome::Downloaded(
                bytes.map_err(|error| error.to_string()),
            ));
        });
    }

    /// On Windows a successful install exits the app, and the installer opens it again.
    pub fn install(&mut self, report: impl FnOnce(Outcome) + Send + 'static) {
        let Self::Ready(update, bytes) = self else {
            return;
        };
        let (update, bytes) = (update.clone(), bytes.clone());
        *self = Self::Installing(update.clone(), bytes.clone());
        std::thread::spawn(move || {
            let installed = update.install(bytes.as_slice());
            report(Outcome::Installed(
                installed.map_err(|error| error.to_string()),
            ));
        });
    }

    pub fn finish(&mut self, outcome: Outcome, current: &str, session_active: bool) -> Next {
        match (std::mem::take(self), outcome) {
            (Self::Checking, Outcome::Checked(Ok(None))) => {
                *self = Self::UpToDate;
                Next::Show(Prompt::up_to_date(current))
            }
            (Self::Checking, Outcome::Checked(Ok(Some(update)))) => {
                let prompt = Prompt::available(&update);
                *self = Self::Available(update);
                Next::Show(prompt)
            }
            (Self::Checking, Outcome::Checked(Err(error))) => {
                Next::Show(Prompt::failed("Could not check for updates", error))
            }
            (Self::Downloading(update, _), Outcome::Downloaded(Ok(bytes))) => {
                let prompt = Prompt::ready(&update, session_active);
                *self = Self::Ready(update, Arc::new(bytes));
                Next::Show(prompt)
            }
            (Self::Downloading(update, _), Outcome::Downloaded(Err(error))) => {
                *self = Self::Available(update);
                Next::Show(Prompt::failed("Could not download the update", error))
            }
            (state @ Self::Installing(..), Outcome::Installed(Ok(()))) => {
                *self = state;
                Next::Restart
            }
            (Self::Installing(update, bytes), Outcome::Installed(Err(error))) => {
                *self = Self::Ready(update, bytes);
                Next::Show(Prompt::failed("Could not install the update", error))
            }
            (state, _) => {
                *self = state;
                Next::Nothing
            }
        }
    }
}

async fn find(app: &tauri::AppHandle) -> Result<Option<Arc<Update>>, String> {
    if cfg!(target_os = "macos") && current_exe().is_ok_and(|exe| is_temporary(&exe)) {
        return Err(InstallError::Temporary.to_string());
    }
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(30))
        .configure_client(|client| {
            client
                .connect_timeout(Duration::from_secs(10))
                .read_timeout(Duration::from_secs(30))
        })
        .build()
        .map_err(|error| error.to_string())?;
    match updater.check().await {
        Ok(update) => Ok(update.map(Arc::new)),
        Err(Error::TargetsNotFound(_)) => {
            Err("the new release has no installer for this computer".into())
        }
        Err(error) => Err(error.to_string()),
    }
}

pub struct Prompt {
    title: String,
    message: String,
    kind: MessageDialogKind,
    accept: Option<(&'static str, Action)>,
}

impl Prompt {
    pub fn is_error(&self) -> bool {
        matches!(self.kind, MessageDialogKind::Error)
    }

    fn up_to_date(current: &str) -> Self {
        Self {
            title: "Caffeinate is up to date".into(),
            message: format!("{current} is the latest version."),
            kind: MessageDialogKind::Info,
            accept: None,
        }
    }

    fn available(update: &Update) -> Self {
        Self {
            title: format!("Caffeinate {} is available", update.version),
            message: format!("You have {}.", update.current_version),
            kind: MessageDialogKind::Info,
            accept: Some(("Download", Action::DownloadUpdate)),
        }
    }

    fn ready(update: &Update, session_active: bool) -> Self {
        let mut message = String::from("Caffeinate closes and opens again.");
        if session_active {
            message.push_str(" Your session ends.");
        }
        Self {
            title: format!("Caffeinate {} is ready to install", update.version),
            message,
            kind: MessageDialogKind::Info,
            accept: Some(("Install and Restart", Action::InstallUpdate)),
        }
    }

    fn failed(title: &str, error: String) -> Self {
        Self {
            title: title.into(),
            message: error,
            kind: MessageDialogKind::Error,
            accept: None,
        }
    }

    pub fn show(self, app: &tauri::AppHandle, accepted: impl FnOnce(Action) + Send + 'static) {
        let mut dialog = app
            .dialog()
            .message(self.message)
            .title(self.title)
            .kind(self.kind);
        if let Some((label, _)) = &self.accept {
            dialog = dialog.buttons(MessageDialogButtons::OkCancelCustom(
                (*label).into(),
                "Later".into(),
            ));
        }
        dialog.show(move |yes| {
            if let (true, Some((_, action))) = (yes, self.accept) {
                accepted(action);
            }
        });
    }
}
