mod adb;
mod actions;
mod agents;
mod audio_meter;
mod autostart;
mod bridge;
mod commands;
mod config;
pub mod cpu_temp;
mod obs;
mod preview;
mod process_icons;
mod state;
mod telemetry;
mod tray;
mod window;
mod windows_media;

use commands::History;
use state::{Shared, SharedState};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::Manager;
use window::{Quitting, UiState};

pub fn run() {
    let config = config::load();
    let shared: SharedState = Arc::new(Mutex::new(Shared::new(config)));
    let (config_tx, config_rx) = crossbeam_channel::unbounded();
    let (live_tx, live_rx) = crossbeam_channel::unbounded();
    bridge::spawn(Arc::clone(&shared), config_rx, live_rx);
    bridge::spawn_collector(Arc::clone(&shared));
    obs::spawn(Arc::clone(&shared));
    audio_meter::spawn();

    let hidden_flag = std::env::args().any(|arg| arg == "--hidden");
    let show_flag = std::env::args().any(|arg| arg == "--show");
    let start_minimized = shared
        .lock()
        .map(|guard| guard.config.start_minimized)
        .unwrap_or(false);
    let autostart_enabled = autostart::enabled();
    if let Ok(mut guard) = shared.lock() {
        guard.autostart = autostart_enabled;
    }

    let shared_setup = Arc::clone(&shared);
    let app = tauri::Builder::default()
        .manage(Arc::clone(&shared))
        .manage(config_tx)
        .manage(live_tx)
        .manage(History::default())
        .manage(Quitting(AtomicBool::new(false)))
        .manage(UiState {
            start_hidden: AtomicBool::new(hidden_flag || (start_minimized && !show_flag)),
            shown_once: AtomicBool::new(false),
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::get_background,
            commands::save_config,
            commands::send_config,
            commands::set_autostart,
            commands::set_start_minimized,
            commands::set_accent,
            commands::set_dim_minutes,
            commands::set_animations,
            commands::set_language,
            commands::set_process_icons,
            commands::set_show_top_bar,
            commands::set_disconnect_mode,
            commands::set_widget_scale,
            commands::set_grid,
            commands::set_brightness,
            commands::set_brightness_live,
            commands::get_audio_peak,
            commands::set_theme_profile,
            commands::set_widget_opacity,
            commands::set_ui_brightness,
            commands::set_theme_mode,
            commands::set_rounded_frame,
            commands::set_bg_image_enabled,
            commands::set_bg_translucent_enabled,
            commands::set_bg_image_brightness,
            commands::set_bg_card_transparency,
            commands::set_bg_card_blur,
            commands::set_bg_translucent_perf,
            commands::get_editor_background,
            commands::pick_editor_background,
            commands::clear_editor_background,
            commands::open_external,
            commands::set_widget_options,
            commands::set_device_serial,
            commands::set_wifi_address,
            commands::refresh_devices,
            commands::connect_wifi,
            commands::enable_wifi,
            commands::add_page,
            commands::duplicate_page,
            commands::delete_page,
            commands::rename_page,
            commands::add_widget,
            commands::delete_widget,
            commands::duplicate_widget,
            commands::update_widget,
            commands::set_widget_action,
            commands::move_widget,
            commands::resize_widget,
            commands::test_action,
            commands::undo,
            commands::redo,
            commands::pick_background,
            commands::reset_background,
            commands::pick_disconnect_image,
            commands::clear_disconnect_image,
            commands::pick_widget_image,
            commands::clear_widget_image,
            commands::save_widget_image,
            commands::scan_apps,
            commands::extract_app_icon,
            commands::apply_app,
            commands::pick_custom_icon,
            commands::clear_custom_icon,
            commands::backfill_app_icons,
            commands::activate_cpu_temp,
            commands::set_obs_settings,
            commands::obs_refresh,
            commands::obs_set_scene,
            commands::obs_toggle_stream,
            commands::obs_toggle_record,
            commands::obs_toggle_virtual_cam,
            commands::window_minimize,
            commands::window_close,
            commands::window_maximize,
            commands::frontend_ready,
            commands::quit_app,
        ])
        .on_window_event(window::on_window_event)
        .setup(move |app| {
            let handle = app.handle().clone();
            autostart::clean_legacy_shortcuts();
            #[cfg(windows)]
            {
                use std::ffi::c_void;
                use windows::core::w;
                use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
                use windows::Win32::System::Threading::{
                    CreateEventW, WaitForSingleObject, INFINITE,
                };
                if let Ok(event) =
                    unsafe { CreateEventW(None, false, false, w!("DeskPH_ShowEvent")) }
                {
                    let raw = event.0 as usize;
                    let show_handle = handle.clone();
                    std::thread::spawn(move || {
                        let event = HANDLE(raw as *mut c_void);
                        loop {
                            if unsafe { WaitForSingleObject(event, INFINITE) } == WAIT_OBJECT_0 {
                                window::show_main(&show_handle);
                            }
                        }
                    });
                }
            }
            if let Some(window) = window::main_window(&handle) {
                window::restore_bounds(&handle, &window);
                // La ventana nunca debe quedar por encima del resto de apps.
                let _ = window.set_always_on_top(false);
                if let Ok(icon) =
                    tauri::image::Image::from_bytes(include_bytes!("../../assets/icon.png"))
                {
                    let _ = window.set_icon(icon);
                }
            }
            tray::create(&handle)?;

            // Si el WebView no avisa, mostrar igualmente salvo arranque oculto.
            let fallback = handle.clone();
            tauri::async_runtime::spawn_blocking(move || {
                std::thread::sleep(Duration::from_secs(6));
                let ui = fallback.state::<UiState>();
                if !ui.start_hidden.load(Ordering::SeqCst)
                    && !ui.shown_once.swap(true, Ordering::SeqCst)
                {
                    window::show_main(&fallback);
                }
            });

            // Autoguardado en disco (1 s), preservando ediciones concurrentes.
            let autosave_shared = Arc::clone(&shared_setup);
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(1));
                let (config, revision) = {
                    let Ok(guard) = autosave_shared.lock() else {
                        continue;
                    };
                    if !guard.dirty {
                        continue;
                    }
                    (guard.config.clone(), guard.revision)
                };
                let result = config::save(&config);
                if let Ok(mut guard) = autosave_shared.lock() {
                    match result {
                        Ok(()) => guard.dirty = guard.revision != revision,
                        Err(error) => guard.app_status = format!("No se pudo guardar: {error}"),
                    }
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error al construir DeskPH");

    app.run(|app_handle, event| {
        if let tauri::RunEvent::ExitRequested { code, api, .. } = event {
            let quitting = app_handle
                .state::<Quitting>()
                .0
                .load(Ordering::SeqCst);
            if code.is_none() && !quitting {
                api.prevent_exit();
            }
        }
    });
}
