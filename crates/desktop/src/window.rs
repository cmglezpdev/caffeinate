use crate::Controller;
use caffeinate_core::{State, Until};
use caffeinate_desktop::{
    about::{self, UpdateStep, UpdateView},
    custom::{parse_until, time_example},
    model::Action,
    preset::Preset,
};
use chrono::{Datelike, Local};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Window {
    Custom,
    About,
}

impl Window {
    fn label(self) -> &'static str {
        match self {
            Self::Custom => "custom",
            Self::About => "about",
        }
    }

    fn page(self) -> &'static str {
        match self {
            Self::Custom => "index.html",
            Self::About => "about.html",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Custom => "Caffeinate",
            Self::About => "About Caffeinate",
        }
    }

    fn size(self) -> (f64, f64) {
        match self {
            Self::Custom => (320.0, 400.0),
            Self::About => (340.0, 620.0),
        }
    }
}

#[derive(Serialize)]
pub(crate) struct DurationView {
    minutes: u32,
    label: String,
}

#[derive(Serialize)]
pub(crate) struct View {
    durations: Vec<DurationView>,
    time_example: &'static str,
}

impl Controller {
    fn custom_view(&self) -> View {
        View {
            durations: self
                .settings
                .durations
                .iter()
                .map(|preset| DurationView {
                    minutes: (*preset).into(),
                    label: preset.label(),
                })
                .collect(),
            time_example: time_example(self.clock),
        }
    }

    fn edit_durations(
        &mut self,
        app: &tauri::AppHandle,
        preset: Preset,
        add: bool,
    ) -> Result<View, String> {
        let old = self.settings.durations.clone();
        let changed = if add {
            self.settings.durations.insert(preset)
        } else {
            self.settings.durations.remove(&preset)
        };
        if changed {
            if let Err(error) = self.settings.save(&self.settings_path) {
                self.settings.durations = old;
                return Err(format!("Could not save settings: {error}"));
            }
            self.refresh(app);
        }
        Ok(self.custom_view())
    }

    pub(crate) fn open_window(
        &mut self,
        app: &tauri::AppHandle,
        window: Window,
    ) -> Result<(), String> {
        if let Some(window) = app.get_webview_window(window.label()) {
            return window.set_focus().map_err(|error| error.to_string());
        }
        if !self.opening_windows.insert(window) {
            return Ok(());
        }
        let app = app.clone();
        // Building a window inside a menu handler deadlocks on Windows.
        std::thread::spawn(move || {
            let (width, height) = window.size();
            let built = WebviewWindowBuilder::new(
                &app,
                window.label(),
                WebviewUrl::App(window.page().into()),
            )
            .title(window.title())
            .inner_size(width, height)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .center()
            .build()
            // An app without a Dock icon opens its window behind the others.
            .and_then(|window| window.set_focus());
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                let state = handle.state::<Mutex<Controller>>();
                let mut controller = state.lock().expect("controller lock");
                controller.opening_windows.remove(&window);
                if let Err(error) = built {
                    controller.error = Some(format!("could not open the window: {error}"));
                    controller.refresh(&handle);
                }
            });
        });
        Ok(())
    }
}

#[tauri::command]
pub(crate) fn custom_view(state: tauri::State<'_, Mutex<Controller>>) -> View {
    state.lock().expect("controller lock").custom_view()
}

#[tauri::command]
pub(crate) fn start_custom(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Mutex<Controller>>,
    input: String,
) -> Result<(), String> {
    {
        let mut controller = state.lock().expect("controller lock");
        let at = parse_until(&input, Local::now(), controller.clock)
            .map_err(|error| error.to_string())?;
        controller.start(Until::At(at))?;
        controller.error = None;
        controller.refresh(&app);
    }
    close_window(window)
}

#[tauri::command]
pub(crate) fn add_duration(
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<Controller>>,
    input: String,
) -> Result<View, String> {
    let preset = Preset::parse(&input).map_err(|error| error.to_string())?;
    state
        .lock()
        .expect("controller lock")
        .edit_durations(&app, preset, true)
}

#[tauri::command]
pub(crate) fn remove_duration(
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<Controller>>,
    preset: Preset,
) -> Result<View, String> {
    state
        .lock()
        .expect("controller lock")
        .edit_durations(&app, preset, false)
}

#[tauri::command]
pub(crate) fn close_window(window: tauri::WebviewWindow) -> Result<(), String> {
    window.close().map_err(|error| error.to_string())
}

#[derive(Serialize)]
pub(crate) struct AboutLinkView {
    label: &'static str,
    icon: &'static str,
}

#[derive(Serialize)]
pub(crate) struct AboutSectionView {
    title: &'static str,
    links: Vec<AboutLinkView>,
}

#[derive(Serialize)]
pub(crate) struct AboutView {
    name: String,
    icon: &'static str,
    version: String,
    tagline: &'static str,
    copyright: String,
    sections: Vec<AboutSectionView>,
}

#[tauri::command]
pub(crate) fn about_view(app: tauri::AppHandle) -> AboutView {
    AboutView {
        name: app.package_info().name.clone(),
        icon: include_str!("../icons/icon.svg"),
        version: app.package_info().version.to_string(),
        tagline: env!("CARGO_PKG_DESCRIPTION"),
        copyright: format!("© {} {}", Local::now().year(), about::AUTHOR),
        sections: about::SECTIONS
            .iter()
            .map(|section| AboutSectionView {
                title: section.title,
                links: section
                    .links
                    .iter()
                    .map(|link| AboutLinkView {
                        label: link.label,
                        icon: link.icon,
                    })
                    .collect(),
            })
            .collect(),
    }
}

#[tauri::command]
pub(crate) fn open_link(app: tauri::AppHandle, section: usize, link: usize) -> Result<(), String> {
    let link = about::SECTIONS
        .get(section)
        .and_then(|section| section.links.get(link))
        .ok_or_else(|| "Unknown link".to_string())?;
    app.opener()
        .open_url(link.url, None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn about_update(state: tauri::State<'_, Mutex<Controller>>) -> Option<UpdateView> {
    let controller = state.lock().expect("controller lock");
    controller.updates.as_ref().map(|updates| {
        about::update_view(
            &updates.status(),
            matches!(controller.engine.state(), State::Active(_)),
        )
    })
}

#[tauri::command]
pub(crate) fn update(
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<Controller>>,
    step: UpdateStep,
) {
    let action = match step {
        UpdateStep::Check => Action::CheckForUpdates,
        UpdateStep::Download => Action::DownloadUpdate,
        UpdateStep::Install => Action::InstallUpdate,
    };
    state
        .lock()
        .expect("controller lock")
        .dispatch(action, &app);
}
