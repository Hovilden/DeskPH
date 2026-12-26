//! Bandeja del sistema.

use crate::adb::Adb;
use crate::config;
use crate::state::SharedState;
use crate::window::{Quitting, main_window, show_main, toggle_main};
use std::sync::atomic::Ordering;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub fn quit(app: &AppHandle) {
    if let Some(q) = app.try_state::<Quitting>() {
        q.0.store(true, Ordering::SeqCst);
    }
    if let Some(shared) = app.try_state::<SharedState>() {
        let (config, adb_path) = {
            let Ok(guard) = shared.lock() else {
                app.exit(0);
                return;
            };
            (guard.config.clone(), guard.config.adb_path.clone())
        };
        let _ = config::save(&config);
        let _ = Adb::new(adb_path).sleep_screen();
    }
    app.exit(0);
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Mostrar DeskPH", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let exit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &sep, &exit])?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("DeskPH")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => {
                let _ = main_window(app).map(|w| {
                    let _ = w.show();
                });
                show_main(app);
            }
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main(tray.app_handle());
            }
        });
    let tray_icon = tauri::image::Image::from_bytes(include_bytes!("../../assets/tray-simple.png"))
        .ok()
        .or_else(|| app.default_window_icon().cloned());
    if let Some(icon) = tray_icon {
        builder = builder.icon(icon);
    }
    builder.build(app)?;
    Ok(())
}
