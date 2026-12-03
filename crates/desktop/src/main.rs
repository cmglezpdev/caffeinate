#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "macos")]
mod macos;

mod updates;
mod window;

use caffeinate_core::{
    ClockFormat, Command, Engine, Inhibitor, PowerAction, Session, State, Until, clock_format,
};
use caffeinate_desktop::{
    install::{Method, directory_label, install, installed},
    model::{Action, CliTool, Item, MenuModel, MenuState, menu_model, power_action_due},
    settings::Settings,
};
use chrono::Local;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{
    Manager,
    menu::{CheckMenuItem, IconMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{TrayIcon, TrayIconBuilder},
};
use tauri_plugin_autostart::ManagerExt;
use updates::{Next, Outcome, Updates};
use window::Window;

enum NativeItem {
    Plain(MenuItem<tauri::Wry>),
    Check(CheckMenuItem<tauri::Wry>),
    Status(IconMenuItem<tauri::Wry>),
}
struct NativeEntry {
    item: NativeItem,
    action: Option<Action>,
}
struct CliSource {
    path: PathBuf,
    home: PathBuf,
    dirs: Vec<PathBuf>,
    method: Method,
}

impl CliSource {
    /// Windows users run `caff.exe` from its own download. The .deb already installs
    /// `caff` in /usr/bin.
    fn find(app: &tauri::AppHandle) -> Option<Self> {
        let method = if cfg!(target_os = "macos") {
            Method::Link
        } else if std::env::var_os("APPIMAGE").is_some() {
            Method::Copy
        } else {
            return None;
        };
        let home = app.path().home_dir().ok()?;
        Some(Self {
            path: std::env::current_exe().ok()?.with_file_name("caff"),
            dirs: vec!["/usr/local/bin".into(), home.join(".local/bin")],
            home,
            method,
        })
    }

    fn status(&self) -> CliTool {
        match installed(&self.path, &self.dirs, self.method) {
            Some(target) => CliTool::Installed(directory_label(&target, &self.home)),
            None => CliTool::NotInstalled,
        }
    }

    fn install(&self) -> Result<(), String> {
        if let Some(home_bin) = self.dirs.last() {
            std::fs::create_dir_all(home_bin).map_err(|error| error.to_string())?;
        }
        install(&self.path, &self.dirs, self.method)
            .map(drop)
            .map_err(|error| error.to_string())
    }
}

struct Controller {
    engine: Engine<Inhibitor>,
    then: Option<PowerAction>,
    settings: Settings,
    settings_path: PathBuf,
    launch_at_login: bool,
    cli_source: Option<CliSource>,
    cli: Option<CliTool>,
    updates: Option<Updates>,
    error: Option<String>,
    clock: ClockFormat,
    /// The installed menu, which `entries` mirrors.
    model: MenuModel,
    entries: HashMap<String, NativeEntry>,
    /// The cup the tray shows. It lags `model.active` while an icon update fails.
    icon_active: bool,
    opening_windows: HashSet<Window>,
    /// Dropping it stops the steam.
    steam: Option<Arc<()>>,
}

fn append(
    app: &tauri::AppHandle,
    append_to: &dyn Fn(&dyn IsMenuItem<tauri::Wry>) -> tauri::Result<()>,
    items: &[Item],
    entries: &mut HashMap<String, NativeEntry>,
) -> tauri::Result<()> {
    for item in items {
        let id = entries.len().to_string();
        match item {
            Item::Status { label, active } => {
                let item = IconMenuItem::with_id(
                    app,
                    &id,
                    label,
                    false,
                    Some(dot(*active)),
                    None::<&str>,
                )?;
                append_to(&item)?;
                entries.insert(
                    id,
                    NativeEntry {
                        item: NativeItem::Status(item),
                        action: None,
                    },
                );
            }
            Item::Entry {
                label,
                action,
                enabled,
            } => {
                let item = MenuItem::with_id(app, &id, label, *enabled, None::<&str>)?;
                append_to(&item)?;
                entries.insert(
                    id,
                    NativeEntry {
                        item: NativeItem::Plain(item),
                        action: action.clone(),
                    },
                );
            }
            Item::Check {
                label,
                action,
                checked,
            } => {
                let item = CheckMenuItem::with_id(app, &id, label, true, *checked, None::<&str>)?;
                append_to(&item)?;
                entries.insert(
                    id,
                    NativeEntry {
                        item: NativeItem::Check(item),
                        action: Some(action.clone()),
                    },
                );
            }
            Item::Separator => append_to(&PredefinedMenuItem::separator(app)?)?,
            Item::Submenu { label, items } => {
                let sub = Submenu::new(app, label, true)?;
                append(app, &|item| sub.append(item), items, entries)?;
                append_to(&sub)?;
            }
        }
    }
    Ok(())
}

fn build_menu(
    app: &tauri::AppHandle,
    model: &MenuModel,
) -> tauri::Result<(Menu<tauri::Wry>, HashMap<String, NativeEntry>)> {
    let menu = Menu::new(app)?;
    let mut entries = HashMap::new();
    append(app, &|item| menu.append(item), &model.items, &mut entries)?;
    Ok((menu, entries))
}

/// The clickable items, in the order `append` numbers them.
fn leaves(items: &[Item]) -> Vec<&Item> {
    items
        .iter()
        .flat_map(|item| match item {
            Item::Status { .. } | Item::Entry { .. } | Item::Check { .. } => vec![item],
            Item::Submenu { items, .. } => leaves(items),
            Item::Separator => vec![],
        })
        .collect()
}

impl Controller {
    fn render(&self) -> MenuModel {
        menu_model(
            &MenuState {
                session: self.engine.state(),
                then: self.then,
                launch_at_login: self.launch_at_login,
                cli: self.cli.clone(),
                update: self.updates.as_ref().map(Updates::status),
                error: self.error.clone(),
            },
            &self.settings,
            Local::now(),
            self.clock,
        )
    }

    /// A failed update is logged, and the next refresh retries it.
    fn refresh(&mut self, app: &tauri::AppHandle) {
        if let Err(error) = self.update_tray(app) {
            eprintln!("menu update failed: {error}");
        }
    }

    fn update_tray(&mut self, app: &tauri::AppHandle) -> tauri::Result<()> {
        let model = self.render();
        if model != self.model {
            self.update_menu(app, model)?;
        }
        if self.icon_active != self.model.active {
            let tray = app.tray_by_id("main").expect("tray exists");
            set_tray_icon(&tray, icon(self.model.active, 0))?;
            self.icon_active = self.model.active;
            self.steam = (self.icon_active && steam_moves()).then(|| raise_steam(app));
        }
        Ok(())
    }

    fn update_menu(&mut self, app: &tauri::AppHandle, model: MenuModel) -> tauri::Result<()> {
        if !self.model.same_structure(&model) {
            let (menu, entries) = build_menu(app, &model)?;
            app.tray_by_id("main")
                .expect("tray exists")
                .set_menu(Some(menu))?;
            self.entries = entries;
        } else {
            let old = leaves(&self.model.items);
            for (index, new) in leaves(&model.items).into_iter().enumerate() {
                if new == old[index] {
                    continue;
                }
                let entry = self
                    .entries
                    .get_mut(&index.to_string())
                    .expect("menu entry matches model");
                match (&entry.item, new) {
                    (
                        NativeItem::Plain(item),
                        Item::Entry {
                            label,
                            action,
                            enabled,
                        },
                    ) => {
                        item.set_text(label)?;
                        item.set_enabled(*enabled)?;
                        entry.action = action.clone();
                    }
                    (NativeItem::Status(item), Item::Status { label, active }) => {
                        item.set_text(label)?;
                        item.set_icon(Some(dot(*active)))?;
                    }
                    (
                        NativeItem::Check(item),
                        Item::Check {
                            label,
                            action,
                            checked,
                        },
                    ) => {
                        item.set_text(label)?;
                        item.set_checked(*checked)?;
                        entry.action = Some(action.clone());
                    }
                    _ => unreachable!("menu item kind matches model"),
                }
            }
        }
        self.model = model;
        Ok(())
    }

    /// The OS flips a check mark on click, even when the change behind it fails.
    fn restore_check_marks(&self) -> tauri::Result<()> {
        for (index, item) in leaves(&self.model.items).into_iter().enumerate() {
            if let (
                Some(NativeEntry {
                    item: NativeItem::Check(native),
                    ..
                }),
                Item::Check { checked, .. },
            ) = (self.entries.get(&index.to_string()), item)
            {
                native.set_checked(*checked)?;
            }
        }
        Ok(())
    }

    fn start(&mut self, until: Until) -> Result<(), String> {
        let session = Session {
            until,
            keep_display_on: self.settings.keep_display_on,
        };
        self.engine
            .apply(Command::Start(session), Local::now())
            .map(drop)
            .map_err(|error| error.to_string())
    }

    fn stop(&mut self) -> Result<(), String> {
        self.engine
            .apply(Command::Stop, Local::now())
            .map(drop)
            .map_err(|error| error.to_string())
    }

    fn tick(&mut self, app: &tauri::AppHandle) {
        let before = self.engine.state();
        let now = Local::now();
        let _ = self.engine.apply(Command::Tick, now);
        if let State::Active(Session {
            until: Until::At(at),
            ..
        }) = before
            && self.engine.state() == State::Idle
        {
            let action = self.then.take();
            if power_action_due(at, now)
                && let Some(action) = action
            {
                let app = app.clone();
                std::thread::spawn(move || {
                    if let Err(error) = action.run() {
                        let error = format!("could not {}: {error}", action.label().to_lowercase());
                        let handle = app.clone();
                        if let Err(error) = app.run_on_main_thread(move || {
                            let state = handle.state::<Mutex<Controller>>();
                            let mut controller = state.lock().expect("controller lock");
                            controller.error = Some(error);
                            controller.refresh(&handle);
                        }) {
                            eprintln!("power action failed: {error}");
                        }
                    }
                });
            }
        }
    }

    fn toggle_keep_display_on(&mut self) -> Result<(), String> {
        self.settings.keep_display_on = !self.settings.keep_display_on;
        let saved = self
            .settings
            .save(&self.settings_path)
            .map_err(|error| format!("could not save settings: {error}"));
        if let State::Active(session) = self.engine.state() {
            self.start(session.until)?;
        }
        saved
    }

    fn toggle_launch_at_login(&mut self, app: &tauri::AppHandle) -> Result<(), String> {
        let autostart = app.autolaunch();
        let changed = if self.launch_at_login {
            autostart.disable()
        } else {
            autostart.enable()
        };
        self.launch_at_login = autostart.is_enabled().unwrap_or(false);
        changed.map_err(|error| format!("could not change Launch at Login: {error}"))
    }

    fn install_cli(&mut self) -> Result<(), String> {
        let Some(source) = &self.cli_source else {
            return Ok(());
        };
        let result = source.install();
        self.cli = Some(source.status());
        result
    }

    fn update(&mut self, step: impl FnOnce(&mut Updates)) -> Result<(), String> {
        self.updates.as_mut().map(step);
        Ok(())
    }

    fn finish_update(&mut self, outcome: Outcome, app: &tauri::AppHandle) -> Next {
        let Some(updates) = &mut self.updates else {
            return Next::Nothing;
        };
        let current = app.package_info().version.to_string();
        let next = updates.finish(outcome, &current, self.model.active);
        if matches!(next, Next::Restart) {
            let _ = self.stop();
        }
        self.refresh(app);
        next
    }

    fn dispatch(&mut self, action: Action, app: &tauri::AppHandle) {
        let now = Local::now();
        let result = match action {
            Action::Indefinite => self.start(Until::Indefinite),
            Action::For(preset) => self.start(Until::At(now + preset.delta())),
            Action::OpenCustom => self.open_window(app, Window::Custom),
            Action::OpenAbout => self.open_window(app, Window::About),
            Action::Until(at) => self.start(Until::At(at)),
            Action::Then(action) => {
                self.then = action;
                Ok(())
            }
            Action::Stop => {
                self.then = None;
                self.stop()
            }
            Action::ToggleLaunchAtLogin => self.toggle_launch_at_login(app),
            Action::ToggleKeepDisplayOn => self.toggle_keep_display_on(),
            Action::InstallCli => self.install_cli(),
            Action::CheckForUpdates => self.update(|updates| updates.check(app, report(app))),
            Action::DownloadUpdate => self.update(|updates| updates.download(report(app))),
            Action::InstallUpdate => {
                self.then = None;
                self.update(|updates| updates.install(report(app)))
            }
            Action::Quit => {
                let _ = self.stop();
                app.exit(0);
                return;
            }
        };
        self.error = result.err();
        self.refresh(app);
        if let Err(error) = self.restore_check_marks() {
            eprintln!("menu update failed: {error}");
        }
    }
}

fn finish_update(app: &tauri::AppHandle, outcome: Outcome) {
    let handle = app.clone();
    let queued = app.run_on_main_thread(move || {
        let next = handle
            .state::<Mutex<Controller>>()
            .lock()
            .expect("controller lock")
            .finish_update(outcome, &handle);
        match next {
            Next::Nothing => {}
            Next::Show(prompt) => {
                if !prompt.is_error() && handle.get_webview_window("about").is_some() {
                    return;
                }
                let app = handle.clone();
                prompt.show(&handle, move |action| {
                    let handle = app.clone();
                    let _ = app.run_on_main_thread(move || {
                        let state = handle.state::<Mutex<Controller>>();
                        let mut controller = state.lock().expect("controller lock");
                        controller.dispatch(action, &handle);
                    });
                });
            }
            Next::Restart => handle.request_restart(),
        }
    });
    if let Err(error) = queued {
        eprintln!("update failed: {error}");
    }
}

fn report(app: &tauri::AppHandle) -> impl FnOnce(Outcome) + Send + 'static {
    let app = app.clone();
    move |outcome| finish_update(&app, outcome)
}

/// A full cup's PNG is a strip of this many frames. The steam rests on the first.
const STEAM_FRAMES: usize = 8;
const STEAM_LOOPS: usize = 4;
const STEAM_FRAME_TIME: Duration = Duration::from_millis(150);

fn icon(active: bool, frame: usize) -> tauri::image::Image<'static> {
    let bytes: &[u8] = if cfg!(target_os = "macos") {
        if active {
            include_bytes!("../icons/full-template.png")
        } else {
            include_bytes!("../icons/empty-template.png")
        }
    } else if active {
        include_bytes!("../icons/full.png")
    } else {
        include_bytes!("../icons/empty.png")
    };
    let strip = tauri::image::Image::from_bytes(bytes).expect("committed PNG icon");
    let side = strip.width();
    let length = (side * side * 4) as usize;
    let pixels = &strip.rgba()[frame * length..][..length];
    tauri::image::Image::new_owned(pixels.to_vec(), side, side)
}

fn set_tray_icon(tray: &TrayIcon, image: tauri::image::Image<'_>) -> tauri::Result<()> {
    if cfg!(target_os = "macos") {
        tray.set_icon_templated(Some(image))
    } else {
        tray.set_icon(Some(image))
    }
}

/// Linux trays may flicker when the icon changes, so the steam stays still there.
fn steam_moves() -> bool {
    #[cfg(target_os = "macos")]
    return !macos::reduce_motion();
    #[cfg(not(target_os = "macos"))]
    return cfg!(windows);
}

/// Raises the steam for a few seconds, or until the returned handle is dropped.
fn raise_steam(app: &tauri::AppHandle) -> Arc<()> {
    let steam = Arc::new(());
    let running = Arc::downgrade(&steam);
    let app = app.clone();
    std::thread::spawn(move || {
        for step in 1..=STEAM_FRAMES * STEAM_LOOPS {
            std::thread::sleep(STEAM_FRAME_TIME);
            if running.strong_count() == 0 {
                break;
            }
            let (handle, running) = (app.clone(), running.clone());
            let queued = app.run_on_main_thread(move || {
                // The handle is dropped on this thread, so a stopped steam cannot draw.
                if running.strong_count() == 0 {
                    return;
                }
                let tray = handle.tray_by_id("main").expect("tray exists");
                if let Err(error) = set_tray_icon(&tray, icon(true, step % STEAM_FRAMES)) {
                    eprintln!("icon update failed: {error}");
                }
            });
            if queued.is_err() {
                break;
            }
        }
    });
    steam
}

fn dot(active: bool) -> tauri::image::Image<'static> {
    let bytes: &[u8] = if active {
        include_bytes!("../icons/dot-active.png")
    } else {
        include_bytes!("../icons/dot-idle.png")
    };
    tauri::image::Image::from_bytes(bytes).expect("committed PNG icon")
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_, _, _| {}))
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            window::custom_view,
            window::start_custom,
            window::add_duration,
            window::remove_duration,
            window::close_window,
            window::about_view,
            window::about_update,
            window::update,
            window::open_link,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
                macos::show_menu_images();
            }
            let settings_path = app.path().app_config_dir()?.join("settings.json");
            let cli_source = CliSource::find(app.handle());
            let mut controller = Controller {
                engine: Engine::new(Inhibitor),
                then: None,
                settings: Settings::load(&settings_path),
                settings_path,
                launch_at_login: app.autolaunch().is_enabled().unwrap_or(false),
                cli: cli_source.as_ref().map(CliSource::status),
                cli_source,
                updates: Updates::supported().then(Updates::default),
                error: None,
                clock: clock_format(),
                model: MenuModel::default(),
                entries: HashMap::new(),
                icon_active: false,
                opening_windows: HashSet::new(),
                steam: None,
            };
            controller.model = controller.render();
            let (menu, entries) = build_menu(app.handle(), &controller.model)?;
            controller.entries = entries;
            app.manage(Mutex::new(controller));
            let tray = TrayIconBuilder::with_id("main");
            let tray = if cfg!(target_os = "macos") {
                tray.icon_templated(icon(false, 0))
            } else {
                tray.icon(icon(false, 0))
            };
            tray.tooltip("Caffeinate")
                .menu(&menu)
                .on_menu_event(|app, event| {
                    let state = app.state::<Mutex<Controller>>();
                    let mut controller = state.lock().expect("controller lock");
                    let action = controller
                        .entries
                        .get(event.id().as_ref())
                        .and_then(|entry| entry.action.clone());
                    if let Some(action) = action {
                        controller.dispatch(action, app);
                    }
                })
                .build(app)?;
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                    let app = handle.clone();
                    if handle
                        .run_on_main_thread(move || {
                            let state = app.state::<Mutex<Controller>>();
                            let mut controller = state.lock().expect("controller lock");
                            controller.tick(&app);
                            controller.refresh(&app);
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("start Caffeinate")
        .run(|_, event| {
            if let tauri::RunEvent::ExitRequested {
                api, code: None, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}
