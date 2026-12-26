//! Ventana principal: mostrar/ocultar, persistencia de geometría y bandeja.

use crate::config::{self, WindowState};
use crate::state::SharedState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, Window, WindowEvent};

pub struct Quitting(pub AtomicBool);

/// Estado de la ventana al arrancar (oculta por `--hidden` o por el ajuste).
pub struct UiState {
    pub start_hidden: AtomicBool,
    pub shown_once: AtomicBool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            start_hidden: AtomicBool::new(false),
            shown_once: AtomicBool::new(false),
        }
    }
}

pub fn main_window(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    app.get_webview_window("main")
}

pub fn show_main(app: &AppHandle) {
    if let Some(w) = main_window(app) {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

pub fn hide_main(app: &AppHandle) {
    if let Some(w) = main_window(app) {
        save_bounds(app, &w);
        let _ = w.hide();
    }
}

pub fn toggle_main(app: &AppHandle) {
    if let Some(w) = main_window(app) {
        if w.is_visible().unwrap_or(false) {
            hide_main(app);
        } else {
            show_main(app);
        }
    }
}

fn save_bounds(app: &AppHandle, w: &tauri::WebviewWindow) {
    let Some(shared) = app.try_state::<SharedState>() else {
        return;
    };
    let shared = Arc::clone(shared.inner());
    if w.is_minimized().unwrap_or(false) || w.is_maximized().unwrap_or(false) {
        // Keep the previous normal geometry; only persist the maximized flag.
        if w.is_maximized().unwrap_or(false) {
            if let Ok(mut guard) = shared.lock() {
                if let Some(state) = guard.config.window.as_mut() {
                    state.maximized = true;
                }
                drop(guard);
            }
        }
        return;
    }
    let Ok(pos) = w.outer_position() else { return };
    let Ok(size) = w.inner_size() else { return };
    if size.width < 400 || size.height < 300 {
        return;
    }
    let Ok(mut guard) = shared.lock() else { return };
    guard.config.window = Some(WindowState {
        x: pos.x,
        y: pos.y,
        width: size.width as i32,
        height: size.height as i32,
        maximized: false,
    });
    let _ = config::save(&guard.config);
    drop(guard);
}

pub fn restore_bounds(app: &AppHandle, w: &tauri::WebviewWindow) {
    let Some(shared) = app.try_state::<SharedState>() else {
        return;
    };
    let state = shared
        .lock()
        .ok()
        .and_then(|guard| guard.config.window.clone());
    let Some(state) = state else { return };
    if state.maximized {
        let _ = w.maximize();
        return;
    }
    if state.width < 400 || state.height < 300 {
        return;
    }
    let pos = PhysicalPosition::new(state.x, state.y);
    let size = PhysicalSize::new(state.width as u32, state.height as u32);
    let visible = w
        .available_monitors()
        .map(|monitors| {
            monitors.iter().any(|m| {
                let p = m.position();
                let s = m.size();
                pos.x + 80 > p.x
                    && pos.x < p.x + s.width as i32 - 80
                    && pos.y >= p.y - 10
                    && pos.y < p.y + s.height as i32 - 80
            })
        })
        .unwrap_or(false);
    let _ = w.set_size(size);
    if visible {
        let _ = w.set_position(pos);
    } else {
        let _ = w.center();
    }
}

pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != "main" {
        return;
    }
    let app = window.app_handle();
    let quitting = app
        .try_state::<Quitting>()
        .map(|q| q.0.load(Ordering::SeqCst))
        .unwrap_or(false);
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            if !quitting {
                api.prevent_close();
                hide_main(app);
            }
        }
        WindowEvent::Resized(_) => {
            let Some(w) = main_window(app) else { return };
            if w.is_minimized().unwrap_or(false) {
                let _ = w.unminimize();
                hide_main(app);
            }
        }
        _ => {}
    }
}
