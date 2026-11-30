#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use caffeinate_core::{ClockFormat, Command, Engine, Inhibitor, Session, Until, clock_format};
use caffeinate_desktop::model::{Action, Item, MenuModel, MenuState, Settings, menu_model};
use chrono::{Local, TimeDelta};
use std::{collections::HashMap, sync::Mutex, time::Duration};
use tauri::{
    Manager,
    menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
};

struct NativeEntry {
    item: MenuItem<tauri::Wry>,
    action: Option<Action>,
}
struct Controller {
    engine: Engine<Inhibitor>,
    error: Option<String>,
    clock: ClockFormat,
    model: MenuModel,
    entries: HashMap<String, NativeEntry>,
}

fn append(
    app: &tauri::AppHandle,
    append_to: &dyn Fn(&dyn IsMenuItem<tauri::Wry>) -> tauri::Result<()>,
    items: &[Item],
    entries: &mut HashMap<String, NativeEntry>,
) -> tauri::Result<()> {
    for item in items {
        match item {
            Item::Entry {
                label,
                action,
                enabled,
            } => {
                let id = entries.len().to_string();
                let item = MenuItem::with_id(app, &id, label, *enabled, None::<&str>)?;
                append_to(&item)?;
                entries.insert(
                    id,
                    NativeEntry {
                        item,
                        action: action.clone(),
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

fn leaves(items: &[Item]) -> Vec<(&str, &Option<Action>, bool)> {
    let mut result = Vec::new();
    for item in items {
        match item {
            Item::Entry {
                label,
                action,
                enabled,
            } => result.push((label.as_str(), action, *enabled)),
            Item::Submenu { items, .. } => result.extend(leaves(items)),
            Item::Separator => {}
        }
    }
    result
}

impl Controller {
    fn refresh(&mut self, app: &tauri::AppHandle) -> tauri::Result<()> {
        let model = menu_model(
            &MenuState {
                session: self.engine.state(),
                error: self.error.clone(),
            },
            &Settings,
            Local::now(),
            self.clock,
        );
        if model == self.model {
            return Ok(());
        }
        let old = leaves(&self.model.items);
        for (index, (label, action, enabled)) in leaves(&model.items).into_iter().enumerate() {
            let entry = self
                .entries
                .get_mut(&index.to_string())
                .expect("fixed menu structure");
            if label != old[index].0 {
                entry.item.set_text(label)?;
            }
            if enabled != old[index].2 {
                entry.item.set_enabled(enabled)?;
            }
            entry.action = action.clone();
        }
        if model.active != self.model.active {
            let tray = app.tray_by_id("main").expect("tray exists");
            if cfg!(target_os = "macos") {
                tray.set_icon_templated(Some(icon(model.active)))?;
            } else {
                tray.set_icon(Some(icon(model.active)))?;
            }
        }
        self.model = model;
        Ok(())
    }

    fn dispatch(&mut self, action: Action, app: &tauri::AppHandle) {
        let now = Local::now();
        let until = match action {
            Action::Indefinite => Some(Until::Indefinite),
            Action::ForMinutes(minutes) => Some(Until::At(now + TimeDelta::minutes(minutes))),
            Action::Until(at) => Some(Until::At(at)),
            Action::Stop => None,
            Action::Quit => {
                let _ = self.engine.apply(Command::Stop, now);
                app.exit(0);
                return;
            }
        };
        self.error = self
            .engine
            .apply(
                until.map_or(Command::Stop, |until| {
                    Command::Start(Session {
                        until,
                        keep_display_on: false,
                    })
                }),
                now,
            )
            .err()
            .map(|error| error.to_string());
        if let Err(error) = self.refresh(app) {
            eprintln!("menu update failed: {error}");
        }
    }
}

fn icon(active: bool) -> tauri::image::Image<'static> {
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
    tauri::image::Image::from_bytes(bytes).expect("committed PNG icon")
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let engine = Engine::new(Inhibitor);
            let clock = clock_format();
            let model = menu_model(
                &MenuState {
                    session: engine.state(),
                    error: None,
                },
                &Settings,
                Local::now(),
                clock,
            );
            let menu = Menu::new(app)?;
            let mut entries = HashMap::new();
            append(
                app.handle(),
                &|item| menu.append(item),
                &model.items,
                &mut entries,
            )?;
            app.manage(Mutex::new(Controller {
                engine,
                error: None,
                clock,
                model,
                entries,
            }));
            let tray = TrayIconBuilder::with_id("main");
            let tray = if cfg!(target_os = "macos") {
                tray.icon_templated(icon(false))
            } else {
                tray.icon(icon(false))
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
                            let _ = controller.engine.apply(Command::Tick, Local::now());
                            if let Err(error) = controller.refresh(&app) {
                                eprintln!("menu update failed: {error}");
                            }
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
