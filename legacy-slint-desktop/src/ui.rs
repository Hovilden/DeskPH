use crate::adb::Adb;
use crate::config::{self, Action, Config, Page, Widget};
use crate::startup;
use crate::state::SharedState;
use crate::telemetry::Telemetry;
use base64::Engine;
use crossbeam_channel::Sender;
use slint::{
    ComponentHandle, Image, Model, ModelRc, PhysicalPosition, Rgba8Pixel, SharedPixelBuffer,
    Timer, TimerMode, VecModel,
};
use std::cell::{Cell, RefCell};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

slint::include_modules!();

type Selection = Rc<RefCell<Option<String>>>;

thread_local! {
    static LAST_SELECTED: RefCell<String> = RefCell::new(String::new());
    static LAST_BG_HASH: RefCell<Option<u64>> = RefCell::new(None);
    static WINDOW_DRAG: RefCell<Option<((i32, i32), (i32, i32))>> = RefCell::new(None);
    static UNDO: RefCell<Vec<Config>> = RefCell::new(Vec::new());
    static REDO: RefCell<Vec<Config>> = RefCell::new(Vec::new());
    static LAST_SNAPSHOT: Cell<u64> = Cell::new(0);
}

const ACCENTS: [&str; 8] = [
    "#E53955", "#FF7A45", "#F2C14E", "#54D38A", "#37C4D9", "#4D8DFF", "#9B6BFF", "#F06BB5",
];

fn parse_hex_color(hex: &str) -> slint::Color {
    let h = hex.trim_start_matches('#');
    if h.len() == 6 {
        if let Ok(v) = u32::from_str_radix(h, 16) {
            return slint::Color::from_rgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8);
        }
    }
    slint::Color::from_rgb_u8(0xe5, 0x39, 0x55)
}

fn hex_to_rgb(hex: &str) -> (u8, u8, u8) {
    let h = hex.trim_start_matches('#');
    if h.len() == 6 {
        if let Ok(v) = u32::from_str_radix(h, 16) {
            return ((v >> 16) as u8, (v >> 8) as u8, v as u8);
        }
    }
    (0xe5, 0x39, 0x55)
}

fn rgb_to_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn history_swap(shared: &SharedState, from_undo: bool) -> bool {
    let mut guard = shared.lock().unwrap();
    let previous = if from_undo {
        UNDO.with(|u| u.borrow_mut().pop())
    } else {
        REDO.with(|r| r.borrow_mut().pop())
    };
    let Some(target) = previous else {
        return false;
    };
    let current = std::mem::replace(&mut guard.config, target);
    if from_undo {
        REDO.with(|r| r.borrow_mut().push(current));
    } else {
        UNDO.with(|u| u.borrow_mut().push(current));
    }
    LAST_SNAPSHOT.with(|c| c.set(0));
    guard.revision = guard.revision.wrapping_add(1);
    guard.dirty = true;
    guard.pending_send = true;
    true
}

/// Tracks whether the editor is visible, so the 1 s UI refresh can be skipped
/// while the app lives in the tray.
static WINDOW_VISIBLE: AtomicBool = AtomicBool::new(true);

thread_local! {
    static LAST_PAGE: RefCell<String> = RefCell::new(String::new());
}

fn background_hash(value: &Option<String>) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn decode_background(data: &str) -> Option<Image> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(data).ok()?;
    let image = image::load_from_memory(&bytes).ok()?;
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    let buffer =
        SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(rgba.as_raw(), width, height);
    Some(Image::from_rgba8(buffer))
}

fn apply_background(window: &AppWindow, background: &Option<String>) {
    if let Some(data) = background {
        if let Some(image) = decode_background(data) {
            window.set_custom_bg(image);
            window.set_has_custom_bg(true);
            return;
        }
    }
    window.set_has_custom_bg(false);
}

#[cfg(any(windows, target_os = "linux"))]
fn pick_image_file() -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Imágenes", &["png", "jpg", "jpeg"])
        .pick_file()
}

#[cfg(not(any(windows, target_os = "linux")))]
fn pick_image_file() -> Option<std::path::PathBuf> {
    None
}

pub fn run(shared: SharedState, config_tx: Sender<Config>) -> Result<(), slint::PlatformError> {
    let window = AppWindow::new()?;
    window.set_borderless(cfg!(windows));
    window.set_autostart_label(startup::label().into());
    window.set_start_minimized(
        shared
            .lock()
            .map(|guard| guard.config.start_minimized)
            .unwrap_or(false),
    );
    window.set_widgets(ModelRc::new(VecModel::from(Vec::<WidgetData>::new())));
    window.set_pages(ModelRc::new(VecModel::from(Vec::<PageData>::new())));
    let selected_page: Selection = Rc::new(RefCell::new(
        shared
            .lock()
            .ok()
            .and_then(|guard| guard.config.pages.first().map(|page| page.id.clone())),
    ));
    let selected_widget: Selection = Rc::new(RefCell::new(None));
    let view_landscape = Rc::new(Cell::new(true));

    let weak = window.as_weak();
    let shared_select_page = Arc::clone(&shared);
    let page_select = Rc::clone(&selected_page);
    let widget_select_page = Rc::clone(&selected_widget);
    window.on_select_page(move |id| {
        *page_select.borrow_mut() = Some(id.to_string());
        *widget_select_page.borrow_mut() = None;
        if let Some(window) = weak.upgrade() {
            window.set_confirm_page_delete(false);
            window.set_confirm_widget_delete(false);
            refresh(
                &window,
                &shared_select_page,
                &page_select.borrow().clone(),
                &widget_select_page.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_select_widget = Arc::clone(&shared);
    let page_select_widget = Rc::clone(&selected_page);
    let widget_select = Rc::clone(&selected_widget);
    window.on_select_widget(move |id| {
        *widget_select.borrow_mut() = Some(id.to_string());
        if let Some(window) = weak.upgrade() {
            window.set_confirm_widget_delete(false);
            refresh(
                &window,
                &shared_select_widget,
                &page_select_widget.borrow().clone(),
                &widget_select.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_add_page = Arc::clone(&shared);
    let config_tx_add_page = config_tx.clone();
    let page_add = Rc::clone(&selected_page);
    let widget_add_page = Rc::clone(&selected_widget);
    window.on_add_page(move || {
        let id = next_id("page");
        let name = format!(
            "Página {}",
            shared_add_page
                .lock()
                .map(|guard| guard.config.pages.len() + 1)
                .unwrap_or(1)
        );
        mutate_config(&shared_add_page, &config_tx_add_page, |config| {
            config.pages.push(Page::new(&id, &name));
        });
        *page_add.borrow_mut() = Some(id);
        *widget_add_page.borrow_mut() = None;
        if let Some(window) = weak.upgrade() {
            window.set_confirm_page_delete(false);
            window.set_confirm_widget_delete(false);
            refresh(
                &window,
                &shared_add_page,
                &page_add.borrow().clone(),
                &None,
            );
        }
    });

    let weak = window.as_weak();
    let shared_dup_page = Arc::clone(&shared);
    let config_tx_dup_page = config_tx.clone();
    let page_dup = Rc::clone(&selected_page);
    let widget_dup_page = Rc::clone(&selected_widget);
    window.on_duplicate_page(move || {
        let current = page_dup.borrow().clone();
        let new_id = next_id("page");
        mutate_config(&shared_dup_page, &config_tx_dup_page, |config| {
            let index = config
                .pages
                .iter()
                .position(|page| Some(page.id.as_str()) == current.as_deref())
                .unwrap_or(0);
            let Some(source) = config.pages.get(index).cloned() else {
                return;
            };
            let mut copy = source;
            copy.id = new_id.clone();
            copy.name = format!("{} copia", copy.name);
            for widget in copy.portrait.iter_mut().chain(copy.landscape.iter_mut()) {
                widget.id = next_id("w");
            }
            config.pages.insert(index + 1, copy);
        });
        *page_dup.borrow_mut() = Some(new_id);
        *widget_dup_page.borrow_mut() = None;
        if let Some(window) = weak.upgrade() {
            window.set_confirm_page_delete(false);
            window.set_confirm_widget_delete(false);
            refresh(&window, &shared_dup_page, &page_dup.borrow().clone(), &None);
        }
    });

    let weak = window.as_weak();
    let shared_del_page = Arc::clone(&shared);
    let page_del = Rc::clone(&selected_page);
    let widget_del_page = Rc::clone(&selected_widget);
    window.on_delete_page(move || {
        let current = page_del.borrow().clone();
        let next_page = {
            let mut guard = shared_del_page.lock().unwrap();
            if guard.config.pages.len() <= 1 {
                return;
            }
            let index = guard
                .config
                .pages
                .iter()
                .position(|page| Some(page.id.as_str()) == current.as_deref())
                .unwrap_or(0);
            guard.config.pages.remove(index);
            guard.dirty = true;
            guard.pending_send = true;
            guard.config.pages.first().map(|page| page.id.clone())
        };
        *page_del.borrow_mut() = next_page;
        *widget_del_page.borrow_mut() = None;
        if let Some(window) = weak.upgrade() {
            window.set_confirm_page_delete(false);
            window.set_confirm_widget_delete(false);
            refresh(&window, &shared_del_page, &page_del.borrow().clone(), &None);
        }
    });

    let weak = window.as_weak();
    let shared_rename_page = Arc::clone(&shared);
    let config_tx_rename_page = config_tx.clone();
    let page_rename = Rc::clone(&selected_page);
    let widget_rename_page = Rc::clone(&selected_widget);
    window.on_rename_page(move |id, name| {
        let id = id.to_string();
        let name = name.to_string();
        mutate_config(&shared_rename_page, &config_tx_rename_page, |config| {
            if let Some(page) = config.pages.iter_mut().find(|page| page.id == id) {
                page.name = name;
            }
        });
        if let Some(window) = weak.upgrade() {
            refresh(
                &window,
                &shared_rename_page,
                &page_rename.borrow().clone(),
                &widget_rename_page.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_add_widget = Arc::clone(&shared);
    let config_tx_add_widget = config_tx.clone();
    let page_add_widget = Rc::clone(&selected_page);
    let widget_add = Rc::clone(&selected_widget);
    let view_add_widget = Rc::clone(&view_landscape);
    window.on_add_widget(move |kind| {
        let Some(window) = weak.upgrade() else { return };
        let landscape = view_add_widget.get();
        let request = kind.to_string();
        let template = widget_template(&request);
        let id = next_id("w");
        let page_id = page_add_widget.borrow().clone();
        let mut target_page = page_id.clone();
        mutate_config(&shared_add_widget, &config_tx_add_widget, |config| {
            let index = config
                .pages
                .iter()
                .position(|page| Some(page.id.as_str()) == page_id.as_deref())
                .unwrap_or(0);
            let slot = config
                .pages
                .get(index)
                .and_then(|page| free_slot(page, landscape, template.4, template.5));

            let (index, position) = match slot {
                Some(position) => (index, position),
                None => {
                    let extra_id = next_id("page");
                    target_page = Some(extra_id.clone());
                    config.pages.push(Page::new(&extra_id, "Extra"));
                    (config.pages.len() - 1, (0, 0))
                }
            };

            let Some(page) = config.pages.get_mut(index) else {
                return;
            };
            let (x, y) = position;
            page.widgets_mut(landscape).push(Widget {
                id: id.clone(),
                kind: template.0.into(),
                x,
                y,
                w: template.4,
                h: template.5,
                label: template.1.into(),
                icon: Some(template.2.into()),
                metric: template.3.map(str::to_string),
                color: None,
                action: None,
                options: template
                    .6
                    .map(|value| serde_json::Value::String(value.into()))
                    .unwrap_or(serde_json::Value::Null),
            });
        });
        *page_add_widget.borrow_mut() = target_page.clone();
        *widget_add.borrow_mut() = Some(id);
        window.set_confirm_widget_delete(false);
        refresh(
            &window,
            &shared_add_widget,
            &target_page,
            &widget_add.borrow().clone(),
        );
    });

    let weak = window.as_weak();
    let shared_del_widget = Arc::clone(&shared);
    let config_tx_del_widget = config_tx.clone();
    let page_del_widget = Rc::clone(&selected_page);
    let widget_del = Rc::clone(&selected_widget);
    let view_del_widget = Rc::clone(&view_landscape);
    window.on_delete_widget(move |id| {
        let id = id.to_string();
        let landscape = view_del_widget.get();
        let page_id = page_del_widget.borrow().clone();
        mutate_config(&shared_del_widget, &config_tx_del_widget, |config| {
            if let Some(page) = config
                .pages
                .iter_mut()
                .find(|page| Some(page.id.as_str()) == page_id.as_deref())
            {
                page.widgets_mut(landscape).retain(|widget| widget.id != id);
            }
        });
        *widget_del.borrow_mut() = None;
        if let Some(window) = weak.upgrade() {
            window.set_confirm_widget_delete(false);
            refresh(&window, &shared_del_widget, &page_id, &None);
        }
    });

    macro_rules! widget_editor {
        ($handler:ident, $field:ident, $transform:expr) => {{
            let weak = window.as_weak();
            let shared_edit = Arc::clone(&shared);
            let config_tx_edit = config_tx.clone();
            let page_edit = Rc::clone(&selected_page);
            let widget_edit = Rc::clone(&selected_widget);
            let view_edit = Rc::clone(&view_landscape);
            window.$handler(move |id, value| {
                let id = id.to_string();
                let value = value.to_string();
                let landscape = view_edit.get();
                let page_id = page_edit.borrow().clone();
                mutate_config(&shared_edit, &config_tx_edit, |config| {
                    if let Some(page) = config
                        .pages
                        .iter_mut()
                        .find(|page| Some(page.id.as_str()) == page_id.as_deref())
                    {
                        if let Some(widget) =
                            page.widgets_mut(landscape).iter_mut().find(|widget| widget.id == id)
                        {
                            let apply: fn(&mut Widget, String) = $transform;
                            apply(widget, value);
                        }
                    }
                });
                if let Some(window) = weak.upgrade() {
                    refresh(
                        &window,
                        &shared_edit,
                        &page_id,
                        &widget_edit.borrow().clone(),
                    );
                }
            });
        }};
    }

    widget_editor!(on_update_widget_label, label, |widget, value| {
        widget.label = value;
    });
    widget_editor!(on_update_widget_icon, icon, |widget, value| {
        let value = value.trim().to_string();
        widget.icon = if value.is_empty() { None } else { Some(value) };
    });
    widget_editor!(on_update_widget_metric, metric, |widget, value| {
        let value = value.trim().to_string();
        widget.metric = if value.is_empty() { None } else { Some(value) };
    });
    widget_editor!(on_update_widget_options, options, |widget, value| {
        widget.options = serde_json::Value::String(value);
    });

    let weak = window.as_weak();
    let shared_action = Arc::clone(&shared);
    let config_tx_action = config_tx.clone();
    let page_action = Rc::clone(&selected_page);
    let widget_action = Rc::clone(&selected_widget);
    let view_action = Rc::clone(&view_landscape);
    window.on_update_widget_action(move |id, kind, target, args| {
        let id = id.to_string();
        let kind = kind.to_string();
        let target = target.to_string();
        let args = split_args(&args);
        let landscape = view_action.get();
        let page_id = page_action.borrow().clone();
        mutate_config(&shared_action, &config_tx_action, |config| {
            if let Some(page) = config
                .pages
                .iter_mut()
                .find(|page| Some(page.id.as_str()) == page_id.as_deref())
            {
                if let Some(widget) = page
                    .widgets_mut(landscape)
                    .iter_mut()
                    .find(|widget| widget.id == id)
                {
                    widget.action = Some(build_action(&kind, &target, args));
                }
            }
        });
        if let Some(window) = weak.upgrade() {
            refresh(
                &window,
                &shared_action,
                &page_id,
                &widget_action.borrow().clone(),
            );
        }
    });

    let shared_test_action = Arc::clone(&shared);
    window.on_test_widget_action(move |id| {
        let id = id.to_string();
        let config = shared_test_action.lock().unwrap().config.clone();
        // Media control and app launches can block for a while; run the test
        // off the UI thread and let the 500 ms refresh pick up the status.
        let shared_test_action = Arc::clone(&shared_test_action);
        std::thread::spawn(move || {
            let result = crate::actions::execute(&id, &config);
            if let Ok(mut guard) = shared_test_action.lock() {
                guard.app_status = match result {
                    Ok(()) => format!("Acción probada: {id}"),
                    Err(error) => format!("No se pudo ejecutar {id}: {error}"),
                };
            }
        });
    });

    let weak = window.as_weak();
    let shared_move = Arc::clone(&shared);
    let config_tx_move = config_tx.clone();
    let page_move = Rc::clone(&selected_page);
    let widget_move = Rc::clone(&selected_widget);
    let view_move = Rc::clone(&view_landscape);
    window.on_move_widget(move |id, dx, dy| {
        let id = id.to_string();
        let landscape = view_move.get();
        let (columns, rows) = grid_size(landscape);
        let page_id = page_move.borrow().clone();
        mutate_config(&shared_move, &config_tx_move, |config| {
            if let Some(page) = config
                .pages
                .iter_mut()
                .find(|page| Some(page.id.as_str()) == page_id.as_deref())
            {
                if let Some(widget) = page
                    .widgets_mut(landscape)
                    .iter_mut()
                    .find(|widget| widget.id == id)
                {
                    widget.x = (widget.x + dx).clamp(0, (columns - widget.w).max(0));
                    widget.y = (widget.y + dy).clamp(0, (rows - widget.h).max(0));
                }
            }
        });
        if let Some(window) = weak.upgrade() {
            refresh(
                &window,
                &shared_move,
                &page_id,
                &widget_move.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_resize = Arc::clone(&shared);
    let config_tx_resize = config_tx.clone();
    let page_resize = Rc::clone(&selected_page);
    let widget_resize = Rc::clone(&selected_widget);
    let view_resize = Rc::clone(&view_landscape);
    window.on_resize_widget(move |id, dx, dy| {
        let id = id.to_string();
        let landscape = view_resize.get();
        let (columns, rows) = grid_size(landscape);
        let page_id = page_resize.borrow().clone();
        mutate_config(&shared_resize, &config_tx_resize, |config| {
            if let Some(page) = config
                .pages
                .iter_mut()
                .find(|page| Some(page.id.as_str()) == page_id.as_deref())
            {
                if let Some(widget) = page
                    .widgets_mut(landscape)
                    .iter_mut()
                    .find(|widget| widget.id == id)
                {
                    widget.w = (widget.w + dx).clamp(1, (columns - widget.x).max(1));
                    widget.h = (widget.h + dy).clamp(1, (rows - widget.y).max(1));
                }
            }
        });
        if let Some(window) = weak.upgrade() {
            refresh(
                &window,
                &shared_resize,
                &page_id,
                &widget_resize.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_orientation = Arc::clone(&shared);
    let page_orientation = Rc::clone(&selected_page);
    let widget_orientation = Rc::clone(&selected_widget);
    let view_orientation = Rc::clone(&view_landscape);
    window.on_set_orientation(move |landscape| {
        view_orientation.set(landscape);
        if let Some(window) = weak.upgrade() {
            window.set_landscape(landscape);
            refresh(
                &window,
                &shared_orientation,
                &page_orientation.borrow().clone(),
                &widget_orientation.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_save = Arc::clone(&shared);
    let config_tx_save = config_tx.clone();
    let page_save = Rc::clone(&selected_page);
    let widget_save = Rc::clone(&selected_widget);
    window.on_save(move || {
        let (config, revision) = {
            let guard = shared_save.lock().unwrap();
            (guard.config.clone(), guard.revision)
        };
        let connected = shared_save
            .lock()
            .map(|guard| guard.app_connected)
            .unwrap_or(false);
        let result = config::save(&config);
        let failed = result.is_err();
        let _ = config_tx_save.send(config);
        if let Ok(mut guard) = shared_save.lock() {
            guard.dirty = failed || guard.revision != revision;
            guard.pending_send = failed || !connected;
            guard.app_status = match result {
                Ok(()) if connected => "Configuración guardada y enviada".into(),
                Ok(()) => "Guardada; se enviará al conectar".into(),
                Err(error) => format!("No se pudo guardar: {error}"),
            };
        }
        if let Some(window) = weak.upgrade() {
            refresh(
                &window,
                &shared_save,
                &page_save.borrow().clone(),
                &widget_save.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_send = Arc::clone(&shared);
    let config_tx_send = config_tx.clone();
    let page_send = Rc::clone(&selected_page);
    let widget_send = Rc::clone(&selected_widget);
    window.on_send(move || {
        let (config, revision) = {
            let guard = shared_send.lock().unwrap();
            (guard.config.clone(), guard.revision)
        };
        let connected = shared_send
            .lock()
            .map(|guard| guard.app_connected)
            .unwrap_or(false);
        let result = config::save(&config);
        let failed = result.is_err();
        let _ = config_tx_send.send(config);
        if let Ok(mut guard) = shared_send.lock() {
            guard.dirty = failed || guard.revision != revision;
            guard.pending_send = failed || !connected;
            guard.app_status = match result {
                Ok(()) if connected => "Configuración enviada al móvil".into(),
                Ok(()) => "En cola; se enviará al conectar".into(),
                Err(error) => format!("Enviada, pero no se pudo guardar: {error}"),
            };
        }
        if let Some(window) = weak.upgrade() {
            refresh(
                &window,
                &shared_send,
                &page_send.borrow().clone(),
                &widget_send.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_undo = Arc::clone(&shared);
    let page_undo = Rc::clone(&selected_page);
    let widget_undo = Rc::clone(&selected_widget);
    window.on_undo(move || {
        if history_swap(&shared_undo, true) {
            if let Some(window) = weak.upgrade() {
                refresh(
                    &window,
                    &shared_undo,
                    &page_undo.borrow().clone(),
                    &widget_undo.borrow().clone(),
                );
            }
        }
    });

    let weak = window.as_weak();
    let shared_redo = Arc::clone(&shared);
    let page_redo = Rc::clone(&selected_page);
    let widget_redo = Rc::clone(&selected_widget);
    window.on_redo(move || {
        if history_swap(&shared_redo, false) {
            if let Some(window) = weak.upgrade() {
                refresh(
                    &window,
                    &shared_redo,
                    &page_redo.borrow().clone(),
                    &widget_redo.borrow().clone(),
                );
            }
        }
    });

    let weak = window.as_weak();
    let shared_accent = Arc::clone(&shared);
    let config_tx_accent = config_tx.clone();
    let page_accent = Rc::clone(&selected_page);
    let widget_accent = Rc::clone(&selected_widget);
    window.on_pick_accent(move |index| {
        let Some(color) = ACCENTS.get(index.max(0) as usize) else {
            return;
        };
        mutate_config(&shared_accent, &config_tx_accent, |config| {
            config.settings.accent = (*color).to_string();
        });
        if let Some(window) = weak.upgrade() {
            refresh(
                &window,
                &shared_accent,
                &page_accent.borrow().clone(),
                &widget_accent.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_dim = Arc::clone(&shared);
    let config_tx_dim = config_tx.clone();
    let page_dim = Rc::clone(&selected_page);
    let widget_dim = Rc::clone(&selected_widget);
    window.on_set_dim_minutes(move |value| {
        let minutes = value.to_string().trim().parse::<u32>().unwrap_or(0).min(60);
        mutate_config(&shared_dim, &config_tx_dim, |config| {
            config.settings.dim_minutes = minutes;
        });
        if let Some(window) = weak.upgrade() {
            refresh(
                &window,
                &shared_dim,
                &page_dim.borrow().clone(),
                &widget_dim.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_settings = Arc::clone(&shared);
    window.on_open_settings(move || {
        let (accent, animations, icons) = shared_settings
            .lock()
            .map(|guard| {
                (
                    guard.config.settings.accent.clone(),
                    guard.config.settings.animations,
                    guard.config.settings.process_icons,
                )
            })
            .unwrap_or_else(|_| ("#E53955".into(), true, true));
        let (r, g, b) = hex_to_rgb(&accent);
        if let Some(window) = weak.upgrade() {
            window.set_settings_open(true);
            window.set_custom_r(r as f32);
            window.set_custom_g(g as f32);
            window.set_custom_b(b as f32);
            window.set_custom_accent(parse_hex_color(&accent));
            window.set_animations_enabled(animations);
            window.set_process_icons_enabled(icons);
        }
    });

    let weak = window.as_weak();
    window.on_close_settings(move || {
        if let Some(window) = weak.upgrade() {
            window.set_settings_open(false);
        }
    });

    let weak = window.as_weak();
    let shared_animations = Arc::clone(&shared);
    let config_tx_animations = config_tx.clone();
    let page_animations = Rc::clone(&selected_page);
    let widget_animations = Rc::clone(&selected_widget);
    window.on_set_animations(move |enabled| {
        mutate_config(&shared_animations, &config_tx_animations, |config| {
            config.settings.animations = enabled;
        });
        if let Some(window) = weak.upgrade() {
            window.set_animations_enabled(enabled);
            refresh(
                &window,
                &shared_animations,
                &page_animations.borrow().clone(),
                &widget_animations.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_process_icons = Arc::clone(&shared);
    let config_tx_process_icons = config_tx.clone();
    let page_process_icons = Rc::clone(&selected_page);
    let widget_process_icons = Rc::clone(&selected_widget);
    window.on_set_process_icons(move |enabled| {
        mutate_config(&shared_process_icons, &config_tx_process_icons, |config| {
            config.settings.process_icons = enabled;
        });
        if let Some(window) = weak.upgrade() {
            window.set_process_icons_enabled(enabled);
            refresh(
                &window,
                &shared_process_icons,
                &page_process_icons.borrow().clone(),
                &widget_process_icons.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    window.on_preview_accent(move |r, g, b| {
        if let Some(window) = weak.upgrade() {
            window.set_custom_accent(slint::Color::from_rgb_u8(
                r.round() as u8,
                g.round() as u8,
                b.round() as u8,
            ));
        }
    });

    let weak = window.as_weak();
    let shared_custom_accent = Arc::clone(&shared);
    let config_tx_custom_accent = config_tx.clone();
    let page_custom_accent = Rc::clone(&selected_page);
    let widget_custom_accent = Rc::clone(&selected_widget);
    window.on_apply_custom_accent(move |r, g, b| {
        let hex = rgb_to_hex(r.round() as u8, g.round() as u8, b.round() as u8);
        mutate_config(&shared_custom_accent, &config_tx_custom_accent, |config| {
            config.settings.accent = hex.clone();
        });
        if let Some(window) = weak.upgrade() {
            window.set_custom_accent(parse_hex_color(&hex));
            refresh(
                &window,
                &shared_custom_accent,
                &page_custom_accent.borrow().clone(),
                &widget_custom_accent.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_dup_widget = Arc::clone(&shared);
    let config_tx_dup_widget = config_tx.clone();
    let page_dup_widget = Rc::clone(&selected_page);
    let widget_dup_widget = Rc::clone(&selected_widget);
    let view_dup_widget = Rc::clone(&view_landscape);
    window.on_duplicate_widget(move |id| {
        let id = id.to_string();
        let landscape = view_dup_widget.get();
        let (columns, rows) = grid_size(landscape);
        let page_id = page_dup_widget.borrow().clone();
        let new_id = next_id("w");
        let mut created = false;
        mutate_config(&shared_dup_widget, &config_tx_dup_widget, |config| {
            let Some(page) = config
                .pages
                .iter_mut()
                .find(|page| Some(page.id.as_str()) == page_id.as_deref())
            else {
                return;
            };
            let widgets = page.widgets_mut(landscape);
            let Some(source) = widgets.iter().find(|w| w.id == id).cloned() else {
                return;
            };
            let mut copy = source;
            copy.id = new_id.clone();
            copy.x = (copy.x + 1).min((columns - copy.w).max(0));
            copy.y = (copy.y + 1).min((rows - copy.h).max(0));
            widgets.push(copy);
            created = true;
        });
        if created {
            *widget_dup_widget.borrow_mut() = Some(new_id);
        }
        if let Some(window) = weak.upgrade() {
            refresh(&window, &shared_dup_widget, &page_id, &widget_dup_widget.borrow().clone());
        }
    });

    let weak = window.as_weak();
    let shared_pick_bg = Arc::clone(&shared);
    let config_tx_pick_bg = config_tx.clone();
    let page_pick_bg = Rc::clone(&selected_page);
    window.on_pick_background(move || {
        let Some(path) = pick_image_file() else { return };
        let result = (|| -> Result<String, String> {
            let image = image::open(&path).map_err(|error| error.to_string())?;
            let thumb = image.thumbnail(1280, 1280);
            let rgb = thumb.to_rgb8();
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 82)
                .encode(
                    rgb.as_raw(),
                    rgb.width(),
                    rgb.height(),
                    image::ExtendedColorType::Rgb8,
                )
                .map_err(|error| error.to_string())?;
            Ok(base64::engine::general_purpose::STANDARD.encode(jpeg))
        })();
        match result {
            Ok(data) => {
                if let Some(window) = weak.upgrade() {
                    if let Some(image) = decode_background(&data) {
                        window.set_custom_bg(image);
                        window.set_has_custom_bg(true);
                    }
                }
                let (config, revision) = {
                    let mut guard = shared_pick_bg.lock().unwrap();
                    guard.config.settings.background_image = Some(data);
                    guard.dirty = true;
                    guard.pending_send = true;
                    guard.revision = guard.revision.wrapping_add(1);
                    let revision = guard.revision;
                    (guard.config.clone(), revision)
                };
                let saved = config::save(&config);
                let connected = shared_pick_bg
                    .lock()
                    .map(|guard| guard.app_connected)
                    .unwrap_or(false);
                let _ = config_tx_pick_bg.send(config);
                if let Ok(mut guard) = shared_pick_bg.lock() {
                    guard.dirty = saved.is_err() || guard.revision != revision;
                    guard.pending_send = saved.is_err() || !connected;
                    guard.app_status = match saved {
                        Ok(()) if connected => "Fondo actualizado y enviado".into(),
                        Ok(()) => "Fondo guardado; se enviará al conectar".into(),
                        Err(error) => format!("Fondo guardado en memoria, error al guardar: {error}"),
                    };
                }
            }
            Err(error) => {
                if let Ok(mut guard) = shared_pick_bg.lock() {
                    guard.app_status = format!("No se pudo abrir la imagen: {error}");
                }
            }
        }
        if let Some(window) = weak.upgrade() {
            refresh(&window, &shared_pick_bg, &page_pick_bg.borrow(), &None);
        }
    });

    let weak = window.as_weak();
    let shared_reset_bg = Arc::clone(&shared);
    let config_tx_reset_bg = config_tx.clone();
    let page_reset_bg = Rc::clone(&selected_page);
    window.on_reset_background(move || {
        if let Some(window) = weak.upgrade() {
            window.set_has_custom_bg(false);
        }
        let (config, revision) = {
            let mut guard = shared_reset_bg.lock().unwrap();
            guard.config.settings.background_image = None;
            guard.dirty = true;
            guard.pending_send = true;
            guard.revision = guard.revision.wrapping_add(1);
            let revision = guard.revision;
            (guard.config.clone(), revision)
        };
        let saved = config::save(&config);
        let connected = shared_reset_bg
            .lock()
            .map(|guard| guard.app_connected)
            .unwrap_or(false);
        let _ = config_tx_reset_bg.send(config);
        if let Ok(mut guard) = shared_reset_bg.lock() {
            guard.dirty = saved.is_err() || guard.revision != revision;
            guard.pending_send = saved.is_err() || !connected;
            guard.app_status = match saved {
                Ok(()) if connected => "Fondo original restaurado".into(),
                Ok(()) => "Fondo restaurado; se enviará al conectar".into(),
                Err(error) => format!("No se pudo guardar el fondo: {error}"),
            };
        }
        if let Some(window) = weak.upgrade() {
            refresh(&window, &shared_reset_bg, &page_reset_bg.borrow(), &None);
        }
    });

    let weak_begin_drag = window.as_weak();
    window.on_begin_window_drag(move || {
        if let Some(window) = weak_begin_drag.upgrade() {
            begin_window_drag(&window.window());
        }
    });
    let weak_drag = window.as_weak();
    window.on_drag_window(move || {
        if let Some(window) = weak_drag.upgrade() {
            drag_window(&window.window());
        }
    });
    window.on_end_window_drag(end_window_drag);

    let weak = window.as_weak();
    let shared_cpu_temp = Arc::clone(&shared);
    let page_cpu_temp = Rc::clone(&selected_page);
    window.on_activate_cpu_temp(move || {
        let result = activate_cpu_temperature();
        if let Ok(mut guard) = shared_cpu_temp.lock() {
            guard.app_status = match result {
                Ok(()) => "Monitor de temperatura iniciado. Acepta PawnIO si LHM lo pide.".into(),
                Err(error) => format!("No se pudo activar la temperatura: {error}"),
            };
        }
        if let Some(window) = weak.upgrade() {
            refresh(
                &window,
                &shared_cpu_temp,
                &page_cpu_temp.borrow(),
                &None,
            );
        }
    });

    let weak_minimize = window.as_weak();
    window.on_minimize_window(move || {
        // Minimizar también oculta a la bandeja, como cerrar la ventana.
        if let Some(window) = weak_minimize.upgrade() {
            let _ = window.hide();
        }
        WINDOW_VISIBLE.store(false, Ordering::Relaxed);
        hide_to_tray();
    });
    window.on_maximize_window(|| toggle_maximize_window());
    window.on_close_window(|| request_close());

    let shared_autostart = Arc::clone(&shared);
    window.on_set_autostart(move |enabled| {
        let result = startup::set(enabled);
        AUTOSTART_CACHE.with(|slot| *slot.borrow_mut() = None);
        if let Ok(mut guard) = shared_autostart.lock() {
            guard.app_status = match result {
                Ok(()) => {
                    if enabled {
                        format!("{} activado", startup::label())
                    } else {
                        format!("{} desactivado", startup::label())
                    }
                }
                Err(error) => format!("No se pudo cambiar el arranque: {error}"),
            };
        }
    });

    let weak = window.as_weak();
    let shared_start_min = Arc::clone(&shared);
    window.on_set_start_minimized(move |enabled| {
        mutate_config(&shared_start_min, &config_tx, |config| {
            config.start_minimized = enabled;
        });
        if let Some(window) = weak.upgrade() {
            window.set_start_minimized(enabled);
        }
        if let Ok(mut guard) = shared_start_min.lock() {
            guard.app_status = if enabled {
                "Se abrirá oculto en la bandeja".into()
            } else {
                "Se abrirá con la ventana visible".into()
            };
        }
    });

    let tray_slot: Rc<RefCell<Option<tray_icon::TrayIcon>>> = Rc::new(RefCell::new(create_tray()));
    let tray_available = tray_slot.borrow().is_some();
    let shared_close = Arc::clone(&shared);
    let weak_hide = window.as_weak();
    window.window().on_close_requested(move || {
        if tray_available {
            // Remember geometry before hiding so the next launch restores it.
            save_window_state(&shared_close);
            if let Some(window) = weak_hide.upgrade() {
                let _ = window.hide();
            }
            WINDOW_VISIBLE.store(false, Ordering::Relaxed);
            hide_window();
            slint::CloseRequestResponse::KeepWindowShown
        } else {
            sleep_phone(&shared_close);
            save_window_state(&shared_close);
            if let Ok(guard) = shared_close.lock() {
                let _ = config::save(&guard.config);
            }
            let _ = slint::quit_event_loop();
            slint::CloseRequestResponse::HideWindow
        }
    });

    let weak = window.as_weak();
    let shared_autosave = Arc::clone(&shared);
    let page_autosave = Rc::clone(&selected_page);
    let widget_autosave = Rc::clone(&selected_widget);
    let autosave_timer = Timer::default();
    autosave_timer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
        let (config, revision) = {
            let guard = shared_autosave.lock().unwrap();
            if !guard.dirty {
                return;
            }
            (guard.config.clone(), guard.revision)
        };
        let result = config::save(&config);
        if let Ok(mut guard) = shared_autosave.lock() {
            match result {
                Ok(()) => {
                    // Keep dirty when the user edited while the file was
                    // being written; the next tick saves those changes too.
                    guard.dirty = guard.revision != revision;
                    guard.app_status = "Cambios guardados (sin enviar)".into();
                }
                Err(error) => {
                    guard.app_status = format!("No se pudo guardar: {error}");
                }
            }
        }
        if let Some(window) = weak.upgrade() {
            refresh(
                &window,
                &shared_autosave,
                &page_autosave.borrow().clone(),
                &widget_autosave.borrow().clone(),
            );
        }
    });

    let weak = window.as_weak();
    let shared_timer = Arc::clone(&shared);
    let page_timer = Rc::clone(&selected_page);
    let widget_timer = Rc::clone(&selected_widget);
    let refresh_timer = Timer::default();
    refresh_timer.start(
        TimerMode::Repeated,
        Duration::from_millis(1000),
        move || {
            let Some(window) = weak.upgrade() else { return };
            // Hidden in the tray: keep telemetry/bridge running but skip the
            // expensive UI model rebuild until the window is shown again.
            if !WINDOW_VISIBLE.load(Ordering::Relaxed) {
                return;
            }
            refresh(
                &window,
                &shared_timer,
                &page_timer.borrow().clone(),
                &widget_timer.borrow().clone(),
            );
        },
    );

    let weak = window.as_weak();
    let tray_slot_timer = Rc::clone(&tray_slot);
    let shared_tray_quit = Arc::clone(&shared);
    let tray_timer = Timer::default();
    tray_timer.start(TimerMode::Repeated, Duration::from_millis(140), move || {
        while let Ok(event) = tray_icon::menu::MenuEvent::receiver().try_recv() {
            match event.id.0.as_str() {
                "show" => {
                    if let Some(window) = weak.upgrade() {
                        let _ = window.show();
                    }
                    WINDOW_VISIBLE.store(true, Ordering::Relaxed);
                    apply_borderless_window();
                    restore_window_state(&shared_tray_quit);
                    fit_window_to_work_area();
                    show_window();
                }
                "quit" => {
                    sleep_phone(&shared_tray_quit);
                    save_window_state(&shared_tray_quit);
                    if let Ok(guard) = shared_tray_quit.lock() {
                        let _ = config::save(&guard.config);
                    }
                    tray_slot_timer.borrow_mut().take();
                    let _ = slint::quit_event_loop();
                }
                _ => {}
            }
        }
        while let Ok(event) = tray_icon::TrayIconEvent::receiver().try_recv() {
            if let tray_icon::TrayIconEvent::DoubleClick { .. } = event {
                if let Some(window) = weak.upgrade() {
                    let _ = window.show();
                }
                WINDOW_VISIBLE.store(true, Ordering::Relaxed);
                apply_borderless_window();
                restore_window_state(&shared_tray_quit);
                fit_window_to_work_area();
                show_window();
            }
        }
    });

    let page = selected_page.borrow().clone();
    refresh(&window, &shared, &page, &None);

    let start_minimized = shared
        .lock()
        .map(|guard| guard.config.start_minimized)
        .unwrap_or(false);
    if start_minimized && tray_available {
        // `window.run()` shows the window unconditionally; use the bare event
        // loop so the app really starts hidden in the tray.
        WINDOW_VISIBLE.store(false, Ordering::Relaxed);
        if let Ok(mut guard) = shared.lock() {
            guard.app_status = "Iniciado en la bandeja; doble clic para mostrar".into();
        }
        slint::run_event_loop()?;
    } else {
        if start_minimized {
            eprintln!("[startup] no hay bandeja; se muestra la ventana");
        }
        window.show()?;
        WINDOW_VISIBLE.store(true, Ordering::Relaxed);
        apply_borderless_window();
        restore_window_state(&shared);
        fit_window_to_work_area();
        let fit_timer = Timer::default();
        fit_timer.start(TimerMode::SingleShot, Duration::from_millis(600), || {
            apply_borderless_window();
            fit_window_to_work_area();
        });
        window.run()?;
    }
    Ok(())
}

fn next_id(prefix: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    format!(
        "{prefix}_{}_{}",
        crate::telemetry::now_ms(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

fn grid_size(landscape: bool) -> (i32, i32) {
    if landscape {
        (6, 4)
    } else {
        (4, 6)
    }
}

fn canvas_size(landscape: bool) -> (f32, f32) {
    if landscape {
        (900.0, 506.0)
    } else {
        (360.0, 540.0)
    }
}

fn widget_template(kind: &str) -> (&'static str, &'static str, &'static str, Option<&'static str>, i32, i32, Option<&'static str>) {
    match kind {
        "clock" => ("clock", "Reloj", "H", None, 2, 1, None),
        "cpu" => ("stat", "CPU", "C", Some("cpu.load"), 1, 1, None),
        "gpu" => ("stat", "GPU", "G", Some("gpu.load"), 1, 1, None),
        "ram" => ("stat", "RAM", "R", Some("mem.used"), 1, 1, None),
        "disk" => ("stat", "Disco", "D", Some("disk.used"), 1, 1, None),
        "weather" => ("stat", "Clima", "W", Some("weather.temp"), 1, 1, None),
        "uptime" => ("stat", "Uptime", "U", Some("uptime"), 1, 1, None),
        "network" => ("stat", "Red", "N", Some("network.rx"), 1, 1, None),
        "cpu_temp" => ("stat", "Temp CPU", "T", Some("cpu.temp"), 1, 1, None),
        "gpu_temp" => ("stat", "Temp GPU", "T", Some("gpu.temp"), 1, 1, None),
        "gpu_mem" => ("stat", "VRAM", "V", Some("gpu.mem"), 1, 1, None),
        "humidity" => ("stat", "Humedad", "H", Some("weather.humidity"), 1, 1, None),
        "wind" => ("stat", "Viento", "V", Some("weather.wind"), 1, 1, None),
        "battery" => ("stat", "Batería", "B", Some("phone.battery"), 1, 1, None),
        "tokens_in" => ("stat", "Tokens IN", "I", Some("opencode.tokens_input"), 1, 1, None),
        "tokens_out" => ("stat", "Tokens OUT", "O", Some("opencode.tokens_output"), 1, 1, None),
        "model" => ("stat", "Modelo", "M", Some("opencode.model"), 2, 1, None),
        "volume" => ("stat", "Volumen", "V", Some("media.volume"), 1, 1, None),
        "chart_cpu" => ("chart", "CPU", "C", Some("cpu.load"), 3, 2, None),
        "chart_gpu" => ("chart", "GPU", "G", Some("gpu.load"), 3, 2, None),
        "media" => ("media", "Música", "M", None, 3, 2, None),
        "opencode" => ("opencode", "OpenCode", "OC", None, 3, 2, None),
        "controls" => ("controls", "Controles", "C", None, 2, 2, None),
        "app" => ("app", "App", "A", None, 1, 1, None),
        "notes" => (
            "notes",
            "Notas",
            "N",
            None,
            2,
            2,
            Some("Escribe una nota desde el editor."),
        ),
        "timer" => ("timer", "Timer", "T", None, 2, 1, Some("5")),
        "checklist" => (
            "checklist",
            "Checklist",
            "✓",
            None,
            2,
            2,
            Some("Leche|Pan|Huevos"),
        ),
        "pomodoro" => ("pomodoro", "Pomodoro", "P", None, 2, 2, Some("25|5")),
        "processes" => ("processes", "Procesos", "P", None, 3, 2, None),
        "text" => ("text", "Texto", "T", None, 2, 1, Some("Texto")),
        _ => ("stat", "Dato", "?", None, 1, 1, None),
    }
}

fn free_slot(page: &Page, landscape: bool, w: i32, h: i32) -> Option<(i32, i32)> {
    let (columns, rows) = grid_size(landscape);
    let widgets = page.widgets(landscape);
    for y in 0..=(rows - h).max(0) {
        for x in 0..=(columns - w).max(0) {
            let overlaps = widgets.iter().any(|widget| {
                x < widget.x + widget.w
                    && x + w > widget.x
                    && y < widget.y + widget.h
                    && y + h > widget.y
            });
            if !overlaps {
                return Some((x, y));
            }
        }
    }
    None
}

fn mutate_config(
    shared: &SharedState,
    _config_tx: &Sender<Config>,
    update: impl FnOnce(&mut Config),
) {
    let mut guard = shared.lock().unwrap();
    let now = crate::telemetry::now_ms();
    if now.saturating_sub(LAST_SNAPSHOT.with(|c| c.get())) > 700 {
        let snapshot = guard.config.clone();
        UNDO.with(|u| {
            let mut u = u.borrow_mut();
            u.push(snapshot);
            if u.len() > 40 {
                u.remove(0);
            }
        });
    }
    LAST_SNAPSHOT.with(|c| c.set(now));
    REDO.with(|r| r.borrow_mut().clear());
    update(&mut guard.config);
    guard.revision = guard.revision.wrapping_add(1);
    guard.dirty = true;
    guard.pending_send = true;
}

fn build_action(kind: &str, target: &str, args: Vec<String>) -> Action {
    if kind == "shell" {
        Action {
            kind: "shell".into(),
            command: Some(target.to_string()),
            ..Default::default()
        }
    } else {
        Action {
            kind: kind.to_string(),
            target: Some(target.to_string()),
            args,
            ..Default::default()
        }
    }
}

fn split_args(value: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut chars = value.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '"' => quoted = !quoted,
            '\\' if chars.peek() == Some(&'"') => {
                current.push('"');
                chars.next();
            }
            ' ' | '\t' if !quoted => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(character),
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

fn join_args(args: &[String]) -> String {
    args.iter()
        .map(|arg| {
            if arg.contains(' ') {
                format!("\"{arg}\"")
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn refresh(
    window: &AppWindow,
    shared: &SharedState,
    selected_page: &Option<String>,
    selected_widget: &Option<String>,
) {
    let guard = shared.lock().unwrap();
    let config = &guard.config;
    let telemetry = &guard.telemetry;
    let battery_level = guard.battery.as_ref().and_then(|battery| battery.level);

    let landscape = window.get_landscape();
    let (columns, rows) = grid_size(landscape);
    let (canvas_width, canvas_height) = canvas_size(landscape);

    let page = config
        .pages
        .iter()
        .find(|page| Some(page.id.as_str()) == selected_page.as_deref())
        .or_else(|| config.pages.first());
    let page_id = page.map(|page| page.id.clone()).unwrap_or_default();
    let page_name = page
        .map(|page| page.name.clone())
        .unwrap_or_else(|| "Sin página".into());

    let pages: Vec<PageData> = config
        .pages
        .iter()
        .map(|page| PageData {
            id: page.id.clone().into(),
            name: page.name.clone().into(),
            selected: page.id == page_id,
        })
        .collect();

    let widgets: Vec<WidgetData> = page
        .map(|page| {
            page.widgets(landscape)
                .iter()
                .map(|widget| {
                    widget_data(
                        widget,
                        telemetry,
                        battery_level,
                        selected_widget.as_deref() == Some(widget.id.as_str()),
                        landscape,
                    )
                })
                .collect()
        })
        .unwrap_or_default();

    let selected = page.and_then(|page| {
        page.widgets(landscape)
            .iter()
            .find(|widget| selected_widget.as_deref() == Some(widget.id.as_str()))
            .map(|widget| widget_data(widget, telemetry, battery_level, true, landscape))
    });

    let opencode = &telemetry.opencode;
    let opencode_text = if opencode.ok {
        match (&opencode.model, &opencode.title) {
            (Some(model), Some(title)) => format!("OpenCode · {model} · {title}"),
            (Some(model), None) => format!("OpenCode · {model}"),
            _ => "OpenCode".to_string(),
        }
    } else {
        "OpenCode sin conexión".to_string()
    };
    let status_text = if guard.app_connected {
        "PC EN LÍNEA"
    } else if guard.device_connected {
        "MÓVIL CONECTADO"
    } else {
        "PC DESCONECTADO"
    };
    let battery = guard
        .battery
        .as_ref()
        .map(|battery| {
            let level = battery
                .level
                .map(|level| format!("{level}%"))
                .unwrap_or_else(|| "--".into());
            if battery.charging == Some(true) {
                format!("CHG {level}")
            } else {
                format!("BAT {level}")
            }
        })
        .unwrap_or_else(|| "BAT --".into());
    let app_status = guard.app_status.clone();
    let pending_send = guard.pending_send;
    let start_minimized = guard.config.start_minimized;
    let cpu_temp = guard.telemetry.system.cpu.temp_c;
    let cpu_temp_source = guard.telemetry.system.cpu.temp_source.clone();
    let cpu_temp_text = match cpu_temp {
        Some(value) => format!(
            "{value:.0} °C{}",
            cpu_temp_source
                .as_deref()
                .map(|source| format!(" · {source}"))
                .unwrap_or_default()
        ),
        None => "n/d".to_string(),
    };
    let bg_hash = background_hash(&guard.config.settings.background_image);
    let bg_changed = LAST_BG_HASH.with(|slot| {
        let mut slot = slot.borrow_mut();
        if *slot != Some(bg_hash) {
            *slot = Some(bg_hash);
            true
        } else {
            false
        }
    });
    let background = if bg_changed {
        guard.config.settings.background_image.clone()
    } else {
        None
    };
    window
        .global::<Theme>()
        .set_accent(parse_hex_color(&guard.config.settings.accent));
    window.set_accent_index(
        ACCENTS
            .iter()
            .position(|a| a.eq_ignore_ascii_case(&guard.config.settings.accent))
            .map(|i| i as i32)
            .unwrap_or(-1),
    );
    window.set_dim_minutes_text(guard.config.settings.dim_minutes.to_string().into());
    window.set_animations_enabled(guard.config.settings.animations);
    window.set_process_icons_enabled(guard.config.settings.process_icons);
    if !window.get_settings_open() {
        window.set_custom_accent(parse_hex_color(&guard.config.settings.accent));
    }
    window.set_can_undo(UNDO.with(|u| !u.borrow().is_empty()));
    window.set_can_redo(REDO.with(|r| !r.borrow().is_empty()));
    let animations = guard.config.settings.animations;
    let page_changed = LAST_PAGE.with(|last| {
        let mut last = last.borrow_mut();
        if *last != page_id {
            *last = page_id.clone();
            true
        } else {
            false
        }
    });
    drop(guard);

    if page_changed && animations && !page_id.is_empty() {
        window.set_page_fade(0.55);
        let weak = window.as_weak();
        slint::Timer::single_shot(Duration::from_millis(20), move || {
            if let Some(window) = weak.upgrade() {
                window.set_page_fade(1.0);
            }
        });
    }

    if bg_changed {
        apply_background(window, &background);
    }

    sync_pages(window, pages);
    sync_widgets(window, widgets);
    window.set_current_page_id(page_id.into());
    if window.get_current_page_name().as_str() != page_name {
        window.set_current_page_name(page_name.into());
    }
    window.set_landscape(landscape);
    window.set_columns(columns);
    window.set_rows(rows);
    window.set_canvas_width(canvas_width);
    window.set_canvas_height(canvas_height);
    window.set_has_widget(selected.is_some());
    if let Some(data) = selected {
        let signature = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            data.id,
            data.kind,
            data.label,
            data.icon,
            data.metric,
            data.selected,
            data.x,
            data.y,
            data.w,
            data.h,
            data.action_type,
            data.action_target,
            data.action_args,
            data.options_text,
            data.preview_x,
            data.preview_y,
            data.preview_w,
            data.preview_h,
        );
        let changed = LAST_SELECTED.with(|slot| {
            let mut slot = slot.borrow_mut();
            if *slot != signature {
                *slot = signature;
                true
            } else {
                false
            }
        });
        if changed {
            window.set_selected_widget_data(data);
        }
    }
    window.set_clock(chrono::Local::now().format("%H:%M").to_string().into());
    window.set_battery(battery.into());
    window.set_connected(is_connected(shared));
    window.set_pending(pending_send);
    window.set_status_text(status_text.into());
    window.set_opencode_status(opencode_text.into());
    window.set_app_status(app_status.into());
    window.set_autostart(autostart_cached());
    window.set_start_minimized(start_minimized);
    window.set_cpu_temp_text(cpu_temp_text.into());
    window.set_cpu_temp_available(cpu_temp.is_some());
}

thread_local! {
    static AUTOSTART_CACHE: RefCell<Option<(Instant, bool)>> = const { RefCell::new(None) };
}

/// `startup::enabled()` touches the filesystem; cache it for a few seconds so
/// the 500 ms refresh loop does not stat the Startup folder constantly.
fn autostart_cached() -> bool {
    AUTOSTART_CACHE.with(|slot| {
        let mut slot = slot.borrow_mut();
        if let Some((at, value)) = *slot {
            if at.elapsed() < Duration::from_secs(5) {
                return value;
            }
        }
        let value = startup::enabled();
        *slot = Some((Instant::now(), value));
        value
    })
}

fn is_connected(shared: &SharedState) -> bool {
    shared.lock().map(|guard| guard.app_connected).unwrap_or(false)
}

fn sync_pages(window: &AppWindow, pages: Vec<PageData>) {
    let model = window.get_pages();
    if let Some(vec_model) = model.as_any().downcast_ref::<VecModel<PageData>>() {
        while vec_model.row_count() > pages.len() {
            vec_model.remove(vec_model.row_count() - 1);
        }
        for (index, data) in pages.into_iter().enumerate() {
            match vec_model.row_data(index) {
                Some(old) if page_data_eq(&old, &data) => {}
                Some(_) => vec_model.set_row_data(index, data),
                None => vec_model.push(data),
            }
        }
    } else {
        window.set_pages(ModelRc::new(VecModel::from(pages)));
    }
}

fn sync_widgets(window: &AppWindow, widgets: Vec<WidgetData>) {
    let model = window.get_widgets();
    if let Some(vec_model) = model.as_any().downcast_ref::<VecModel<WidgetData>>() {
        while vec_model.row_count() > widgets.len() {
            vec_model.remove(vec_model.row_count() - 1);
        }
        for (index, data) in widgets.into_iter().enumerate() {
            match vec_model.row_data(index) {
                Some(old) if widget_data_eq(&old, &data) => {}
                Some(_) => vec_model.set_row_data(index, data),
                None => vec_model.push(data),
            }
        }
    } else {
        window.set_widgets(ModelRc::new(VecModel::from(widgets)));
    }
}

fn page_data_eq(a: &PageData, b: &PageData) -> bool {
    a.id == b.id && a.name == b.name && a.selected == b.selected
}

fn widget_data_eq(a: &WidgetData, b: &WidgetData) -> bool {
    a.id == b.id
        && a.kind == b.kind
        && a.label == b.label
        && a.icon == b.icon
        && a.value == b.value
        && a.detail == b.detail
        && a.metric == b.metric
        && a.selected == b.selected
        && a.x == b.x
        && a.y == b.y
        && a.w == b.w
        && a.h == b.h
        && a.action_type == b.action_type
        && a.action_target == b.action_target
        && a.action_args == b.action_args
        && a.options_text == b.options_text
        && a.preview_x == b.preview_x
        && a.preview_y == b.preview_y
        && a.preview_w == b.preview_w
        && a.preview_h == b.preview_h
}

fn widget_data(
    widget: &Widget,
    telemetry: &Telemetry,
    battery_level: Option<i32>,
    selected: bool,
    landscape: bool,
) -> WidgetData {
    let (value, detail) = value_for(widget, telemetry, battery_level);
    let (action_type, action_target, action_args) = action_fields(widget);
    let (canvas_width, canvas_height) = canvas_size(landscape);
    let (columns, rows) = grid_size(landscape);
    let cell_width = canvas_width / columns as f32;
    let cell_height = canvas_height / rows as f32;
    let padding = 3.0;
    let x = widget.x as f32 * cell_width + padding;
    let y = widget.y as f32 * cell_height + padding;
    let width = (widget.w as f32 * cell_width - padding * 2.0).max(0.0);
    let height = (widget.h as f32 * cell_height - padding * 2.0).max(0.0);

    WidgetData {
        id: widget.id.clone().into(),
        kind: widget.kind.clone().into(),
        label: widget.label.clone().into(),
        icon: widget.icon.clone().unwrap_or_default().into(),
        value: value.into(),
        detail: detail.into(),
        checklist: ModelRc::new(VecModel::from(
            checklist_items(&widget.options)
                .into_iter()
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>(),
        )),
        metric: widget.metric.clone().unwrap_or_default().into(),
        selected,
        x: widget.x,
        y: widget.y,
        w: widget.w,
        h: widget.h,
        action_type: action_type.into(),
        action_target: action_target.into(),
        action_args: action_args.into(),
        options_text: options_text(&widget.options).into(),
        preview_x: x,
        preview_y: y,
        preview_w: width,
        preview_h: height,
    }
}

fn action_fields(widget: &Widget) -> (String, String, String) {
    widget
        .action
        .as_ref()
        .map(|action| {
            (
                action.kind.clone(),
                action
                    .target
                    .clone()
                    .or_else(|| action.command.clone())
                    .unwrap_or_default(),
                join_args(&action.args),
            )
        })
        .unwrap_or_else(|| (String::new(), String::new(), String::new()))
}

fn options_text(value: &serde_json::Value) -> String {
    if let Some(text) = value.as_str() {
        return text.to_string();
    }
    value
        .get("text")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_string()
}

fn checklist_items(value: &serde_json::Value) -> Vec<String> {
    let items: Vec<String> = if let Some(list) = value.get("items").and_then(|value| value.as_array()) {
        list.iter()
            .filter_map(|item| item.as_str())
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_string)
            .collect()
    } else {
        options_text(value)
            .split(|character| character == '\n' || character == '|')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_string)
            .collect()
    };

    items.into_iter().take(12).collect()
}

fn pomodoro_durations(value: &serde_json::Value) -> (u32, u32) {
    let text = options_text(value);
    let mut parts = text
        .split(|character| character == '|' || character == '/' || character == ',')
        .map(|part| part.trim().parse::<u32>().ok());
    let work = parts.next().flatten().unwrap_or(25).clamp(1, 180);
    let rest = parts.next().flatten().unwrap_or(5).clamp(1, 60);
    (work, rest)
}

fn value_for(widget: &Widget, telemetry: &Telemetry, battery_level: Option<i32>) -> (String, String) {
    match widget.kind.as_str() {
        "clock" => {
            let now = chrono::Local::now();
            (
                now.format("%H:%M").to_string(),
                now.format("%d/%m/%Y").to_string(),
            )
        }
        "stat" => stat_value(
            widget.metric.as_deref().unwrap_or_default(),
            telemetry,
            battery_level,
        ),
        "chart" => {
            let (value, detail) = stat_value(
                widget.metric.as_deref().unwrap_or("cpu.load"),
                telemetry,
                battery_level,
            );
            (value, detail)
        }
        "opencode" => {
            let opencode = &telemetry.opencode;
            if !opencode.ok {
                return (
                    "OpenCode no disponible".into(),
                    opencode.error.clone().unwrap_or_default(),
                );
            }
            let title = opencode
                .title
                .clone()
                .unwrap_or_else(|| "Sin sesión activa".into());
            let model = opencode
                .model
                .clone()
                .unwrap_or_else(|| "—".into());
            let detail = format!(
                "{} · IN {} · OUT {} · CACHE {}",
                model,
                compact(opencode.tokens.input),
                compact(opencode.tokens.output),
                compact(opencode.tokens.cache_read)
            );
            (title, detail)
        }
        "media" => {
            let media = &telemetry.media;
            if !media.active {
                return (
                    "Sin reproducción".into(),
                    media
                        .error
                        .clone()
                        .unwrap_or_else(|| "Abre Spotify o YouTube".into()),
                );
            }
            let title = media
                .title
                .clone()
                .unwrap_or_else(|| "Sin título".into());
            let detail = format!(
                "{} · {}",
                media.artist.clone().unwrap_or_default(),
                media.status.clone().unwrap_or_default()
            );
            (title, detail)
        }
        "system" => {
            let system = &telemetry.system;
            let gpu = system
                .gpu
                .as_ref()
                .map(|gpu| format!("{}%", gpu.load_percent.unwrap_or(0)))
                .unwrap_or_else(|| "n/d".into());
            let detail = format!(
                "RAM {}% · C: {}%",
                system.mem.used_percent, system.disk.used_percent
            );
            (
                format!("CPU {}% · GPU {}", system.cpu.load_percent, gpu),
                detail,
            )
        }
        "controls" => ("Volumen · mute".into(), "Bloquear · suspender".into()),
        "app" => {
            let (_, target, _) = action_fields(widget);
            ("Abrir en el PC".into(), target)
        }
        "notes" => {
            let text = checklist_items(&widget.options).join("\n");
            if text.is_empty() {
                ("-".into(), "Nota vacía".into())
            } else {
                (text, "Nota".into())
            }
        }
        "text" => (checklist_items(&widget.options).join("\n"), String::new()),
        "timer" => {
            let minutes = options_text(&widget.options)
                .parse::<f32>()
                .unwrap_or(5.0)
                .max(0.1);
            let seconds = (minutes * 60.0).round() as u64;
            (
                format!("{:02}:{:02}", seconds / 60, seconds % 60),
                "Temporizador".into(),
            )
        }
        "checklist" => {
            let count = checklist_items(&widget.options).len();
            let label = if count == 1 {
                "1 elemento".to_string()
            } else {
                format!("{count} elementos")
            };
            (label, "Marca desde el móvil".into())
        }
        "pomodoro" => {
            let (work, rest) = pomodoro_durations(&widget.options);
            (
                format!("{work:02}:00"),
                format!("Trabajo {work} min · Descanso {rest} min"),
            )
        }
        "processes" => {
            let Some(process) = telemetry.processes.first() else {
                return ("Sin datos".into(), "Procesos".into());
            };
            (
                process.name.clone(),
                format!("{:.1}% CPU · {:.0} MB", process.cpu, process.mem_mb),
            )
        }
        _ => (
            widget.label.clone(),
            widget.metric.clone().unwrap_or_default(),
        ),
    }
}

fn stat_value(metric: &str, telemetry: &Telemetry, battery_level: Option<i32>) -> (String, String) {
    let system = &telemetry.system;
    match metric {
        "cpu.load" => {
            let temp = system
                .cpu
                .temp_c
                .map(|value| format!("{value:.0}°C"))
                .unwrap_or_else(|| "n/d".into());
            (
                format!("{}%", system.cpu.load_percent),
                format!("CPU · Temp {temp}"),
            )
        }
        "cpu.temp" => (
            system
                .cpu
                .temp_c
                .map(|value| format!("{value:.0}°C"))
                .unwrap_or_else(|| "n/d".into()),
            system
                .cpu
                .temp_source
                .clone()
                .unwrap_or_else(|| "CPU".into()),
        ),
        "gpu.load" => (
            system
                .gpu
                .as_ref()
                .and_then(|gpu| gpu.load_percent)
                .map(|value| format!("{value}%"))
                .unwrap_or_else(|| "n/d".into()),
            system
                .gpu
                .as_ref()
                .map(|gpu| gpu.name.clone())
                .unwrap_or_else(|| "GPU".into()),
        ),
        "gpu.temp" => (
            system
                .gpu
                .as_ref()
                .and_then(|gpu| gpu.temp_c)
                .map(|value| format!("{value:.0}°C"))
                .unwrap_or_else(|| "n/d".into()),
            "GPU".into(),
        ),
        "gpu.mem" => {
            let gpu = system.gpu.as_ref();
            let percent = match gpu {
                Some(gpu) => match (gpu.mem_used_mb, gpu.mem_total_mb) {
                    (Some(used), Some(total)) if total > 0.0 => {
                        format!("{:.0}%", used / total * 100.0)
                    }
                    _ => "n/d".into(),
                },
                None => "n/d".into(),
            };
            (
                percent,
                gpu.map(|gpu| {
                    format!(
                        "{:.0} / {:.0} MB",
                        gpu.mem_used_mb.unwrap_or(0.0),
                        gpu.mem_total_mb.unwrap_or(0.0)
                    )
                })
                .unwrap_or_else(|| "VRAM".into()),
            )
        }
        "gpu.power" => (
            system
                .gpu
                .as_ref()
                .and_then(|gpu| gpu.power_w)
                .map(|value| format!("{value:.0} W"))
                .unwrap_or_else(|| "n/d".into()),
            "GPU".into(),
        ),
        "mem.used" => (
            format!("{}%", system.mem.used_percent),
            format!(
                "{:.1} / {:.1} GB",
                system.mem.used_bytes as f64 / 1_073_741_824.0,
                system.mem.total_bytes as f64 / 1_073_741_824.0
            ),
        ),
        "disk.used" => (
            format!("{}%", system.disk.used_percent),
            format!(
                "{} · {:.0} / {:.0} GB",
                system.disk.mount,
                system.disk.used_bytes as f64 / 1_073_741_824.0,
                system.disk.total_bytes as f64 / 1_073_741_824.0
            ),
        ),
        "network.rx" => (
            format_speed(telemetry.network.rx_kbps),
            "Bajada".into(),
        ),
        "network.tx" => (
            format_speed(telemetry.network.tx_kbps),
            "Subida".into(),
        ),
        "uptime" => (
            format_uptime(system.uptime_seconds),
            "Encendido".into(),
        ),
        "weather.temp" => (
            telemetry
                .weather
                .temp_c
                .map(|value| format!("{value:.0}°C"))
                .unwrap_or_else(|| "n/d".into()),
            telemetry
                .weather
                .description
                .clone()
                .unwrap_or_else(|| "Clima".into()),
        ),
        "weather.humidity" => (
            telemetry
                .weather
                .humidity
                .map(|value| format!("{value}%"))
                .unwrap_or_else(|| "n/d".into()),
            "Humedad".into(),
        ),
        "weather.wind" => (
            telemetry
                .weather
                .wind_kph
                .map(|value| format!("{value:.0} km/h"))
                .unwrap_or_else(|| "n/d".into()),
            "Viento".into(),
        ),
        "opencode.model" => (
            telemetry
                .opencode
                .model
                .clone()
                .unwrap_or_else(|| "—".into()),
            "OpenCode".into(),
        ),
        "opencode.tokens_input" => (
            compact(telemetry.opencode.tokens.input),
            "Tokens IN".into(),
        ),
        "opencode.tokens_output" => (
            compact(telemetry.opencode.tokens.output),
            "Tokens OUT".into(),
        ),
        "opencode.cache" => (
            compact(telemetry.opencode.tokens.cache_read),
            "Cache".into(),
        ),
        "media.volume" => (
            system
                .volume_percent
                .map(|value| format!("{value}%"))
                .unwrap_or_else(|| "—".into()),
            "Volumen del sistema".into(),
        ),
        "phone.battery" => (
            battery_level
                .map(|value| format!("{value}%"))
                .unwrap_or_else(|| "n/d".into()),
            "Batería del móvil".into(),
        ),
        other => ("—".into(), other.to_string()),
    }
}

fn format_speed(kbps: f64) -> String {
    if kbps >= 1024.0 {
        format!("{:.1} MB/s", kbps / 1024.0)
    } else {
        format!("{kbps:.0} KB/s")
    }
}

fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    if days > 0 {
        format!("{days}d {hours}h")
    } else {
        format!("{hours}h {}m", (seconds % 3_600) / 60)
    }
}

fn compact(value: u64) -> String {
    if value < 1_000 {
        value.to_string()
    } else if value < 1_000_000 {
        format!("{:.1}k", value as f64 / 1_000.0)
    } else {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    }
}

#[cfg(windows)]
fn create_tray() -> Option<tray_icon::TrayIcon> {
    use tray_icon::menu::{Menu, MenuItem};
    use tray_icon::{Icon, TrayIconBuilder};

    let image = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .ok()?
        .into_rgba8();
    let icon_image = image::imageops::resize(&image, 32, 32, image::imageops::FilterType::Lanczos3);
    let icon = Icon::from_rgba(icon_image.into_raw(), 32, 32).ok()?;
    let menu = Menu::new();
    let show = MenuItem::with_id("show", "Mostrar DeskPH", true, None);
    let quit = MenuItem::with_id("quit", "Salir", true, None);
    let _ = menu.append_items(&[&show, &quit]);
    TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(icon)
        .with_tooltip("DeskPH")
        .build()
        .ok()
}

#[cfg(windows)]
fn fit_window_to_work_area() {
    use std::ffi::c_void;
    use windows::core::w;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GetWindowRect, SetWindowPos, SystemParametersInfoW, HWND_TOP, SPI_GETWORKAREA,
        SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    if let Ok(hwnd) = unsafe { FindWindowW(None, w!("DeskPH")) } {
        let mut rect = RECT::default();
        let mut work = RECT::default();
        unsafe {
            let _ = GetWindowRect(hwnd, &mut rect);
            let _ = SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some(&mut work as *mut RECT as *mut c_void),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            );
        }
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let x = rect.left.clamp(work.left, (work.right - width).max(work.left));
        let y = rect.top.clamp(work.top, (work.bottom - height).max(work.top));
        if x != rect.left || y != rect.top {
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }
}

#[cfg(windows)]
fn apply_borderless_window() {
    use windows::core::w;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_NCRENDERING_POLICY,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMNCRP_DISABLED, DWMWCP_ROUNDSMALL,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GetWindowLongW, SetWindowLongW, SetWindowPos, GWL_STYLE, SWP_FRAMECHANGED,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_CAPTION, WS_MAXIMIZEBOX,
        WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
    };
    if let Ok(hwnd) = unsafe { FindWindowW(None, w!("DeskPH")) } {
        unsafe {
            let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            let remove = WS_CAPTION.0
                | WS_SYSMENU.0
                | WS_MINIMIZEBOX.0
                | WS_MAXIMIZEBOX.0
                | WS_THICKFRAME.0;
            let style = (style & !remove) | WS_POPUP.0;
            SetWindowLongW(hwnd, GWL_STYLE, style as i32);

            let no_border: u32 = DWMWA_COLOR_NONE;
            let no_nc = DWMNCRP_DISABLED;
            let rounded = DWMWCP_ROUNDSMALL;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_NCRENDERING_POLICY,
                &no_nc as *const _ as *const _,
                std::mem::size_of::<i32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                &no_border as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &rounded as *const _ as *const _,
                std::mem::size_of::<i32>() as u32,
            );

            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(not(windows))]
fn apply_borderless_window() {}

#[cfg(windows)]
fn cursor_position() -> Option<(i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point).ok()? };
    Some((point.x, point.y))
}

#[cfg(not(windows))]
fn cursor_position() -> Option<(i32, i32)> {
    None
}

fn begin_window_drag(window: &slint::Window) {
    let Some(cursor) = cursor_position() else { return };
    let position = window.position();
    WINDOW_DRAG.with(|state| {
        *state.borrow_mut() = Some(((position.x, position.y), cursor));
    });
}

fn drag_window(window: &slint::Window) {
    let Some(cursor) = cursor_position() else { return };
    let target = WINDOW_DRAG.with(|state| {
        state
            .borrow()
            .map(|((start_x, start_y), (cursor_x, cursor_y))| {
                (
                    start_x + cursor.0 - cursor_x,
                    start_y + cursor.1 - cursor_y,
                )
            })
    });
    if let Some((x, y)) = target {
        window.set_position(PhysicalPosition::new(x, y));
    }
}

fn end_window_drag() {
    WINDOW_DRAG.with(|state| {
        *state.borrow_mut() = None;
    });
}

#[cfg(windows)]
fn activate_cpu_temperature() -> Result<(), String> {
    if ureq::get("http://127.0.0.1:8085/data.json")
        .timeout(std::time::Duration::from_millis(500))
        .call()
        .is_ok()
    {
        return Ok(());
    }

    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let root = exe
        .parent()
        .and_then(|path| path.parent())
        .and_then(|path| path.parent())
        .and_then(|path| path.parent())
        .ok_or_else(|| "No se encontró la carpeta del proyecto".to_string())?;
    let lhm = root
        .join("tools")
        .join("LibreHardwareMonitor")
        .join("LibreHardwareMonitor.exe");
    if !lhm.is_file() {
        return Err(format!(
            "No se encontró LibreHardwareMonitor en {}",
            lhm.display()
        ));
    }

    let script_path = std::env::temp_dir().join("streamdeck_cpu_temp.ps1");
    let script = r#"$ErrorActionPreference = 'Stop'
$lhm = '__LHM__'
$cfg = [IO.Path]::ChangeExtension($lhm, '.config')
if (Test-Path -LiteralPath $cfg) {
    [xml]$doc = Get-Content -LiteralPath $cfg -Raw
} else {
    [xml]$doc = '<?xml version="1.0" encoding="utf-8"?><configuration><appSettings /></configuration>'
}
if (-not $doc.DocumentElement) { throw 'Configuración de LHM inválida' }
$app = $doc.SelectSingleNode('/configuration/appSettings')
if (-not $app) {
    $app = $doc.CreateElement('appSettings')
    $doc.DocumentElement.AppendChild($app) | Out-Null
}
function Set-LhmKey([string]$key, [string]$value) {
    $node = $app.SelectSingleNode("add[@key='$key']")
    if (-not $node) {
        $node = $doc.CreateElement('add')
        $node.SetAttribute('key', $key)
        $app.AppendChild($node) | Out-Null
    }
    $node.SetAttribute('value', $value)
}
Set-LhmKey 'runWebServerMenuItem' 'true'
Set-LhmKey 'listenerPort' '8085'
Set-LhmKey 'listenerIp' '127.0.0.1'
Set-LhmKey 'startMinMenuItem' 'true'
Set-LhmKey 'minTrayMenuItem' 'true'
Set-LhmKey 'minCloseMenuItem' 'true'
$doc.Save($cfg)
$action = New-ScheduledTaskAction -Execute $lhm -WorkingDirectory (Split-Path -LiteralPath $lhm)
$trigger = New-ScheduledTaskTrigger -AtLogOn
$principal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Highest
Register-ScheduledTask -TaskName 'StreamDeckCPU' -Action $action -Trigger $trigger -Principal $principal -Force | Out-Null
Start-ScheduledTask -TaskName 'StreamDeckCPU'
"#;
    let script = script.replace("__LHM__", &lhm.to_string_lossy().replace('\'', "''"));
    std::fs::write(&script_path, script).map_err(|error| error.to_string())?;

    let inner = format!(
        "-NoProfile -ExecutionPolicy Bypass -File \"{}\"",
        script_path.display()
    );
    let command = format!(
        "Start-Process powershell.exe -Verb RunAs -ArgumentList '{}'",
        inner.replace('\'', "''")
    );
    std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &command])
        .spawn()
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(not(windows))]
fn activate_cpu_temperature() -> Result<(), String> {
    Err("Solo disponible en Windows".into())
}

#[cfg(windows)]
fn capture_window_state() -> Option<config::WindowState> {
    use windows::core::w;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GetWindowRect, IsIconic, IsZoomed,
    };
    let hwnd = unsafe { FindWindowW(None, w!("DeskPH")) }.ok()?;
    // A minimized window reports nonsense coordinates; keep the previous value.
    if unsafe { IsIconic(hwnd).as_bool() } {
        return None;
    }
    let mut rect = RECT::default();
    unsafe {
        let _ = GetWindowRect(hwnd, &mut rect);
    }
    Some(config::WindowState {
        x: rect.left,
        y: rect.top,
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
        maximized: unsafe { IsZoomed(hwnd).as_bool() },
    })
}

#[cfg(windows)]
fn save_window_state(shared: &SharedState) {
    let Some(state) = capture_window_state() else {
        return;
    };
    let save = shared.lock().is_ok_and(|mut guard| {
        guard.config.window = Some(state);
        config::save(&guard.config).is_ok()
    });
    if !save {
        eprintln!("[window] no se pudo guardar la geometría de la ventana");
    }
}

#[cfg(windows)]
fn restore_window_state(shared: &SharedState) {
    use windows::core::w;
    use std::ffi::c_void;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetWindowPos, ShowWindow, SystemParametersInfoW, HWND_TOP, SPI_GETWORKAREA,
        SW_MAXIMIZE, SWP_NOACTIVATE, SWP_NOZORDER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    let Some(state) = shared.lock().ok().and_then(|guard| guard.config.window.clone()) else {
        return;
    };
    let Ok(hwnd) = (unsafe { FindWindowW(None, w!("DeskPH")) }) else {
        return;
    };
    unsafe {
        if state.maximized {
            let _ = ShowWindow(hwnd, SW_MAXIMIZE);
            return;
        }
        let mut work = RECT::default();
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut work as *mut RECT as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        let width = state.width.max(400);
        let height = state.height.max(300);
        let x = state.x.clamp(work.left, (work.right - width).max(work.left));
        let y = state.y.clamp(work.top, (work.bottom - height).max(work.top));
        let _ = SetWindowPos(
            hwnd,
            HWND_TOP,
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

#[cfg(windows)]
fn toggle_maximize_window() {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, IsZoomed, ShowWindow, SW_MAXIMIZE, SW_RESTORE,
    };
    if let Ok(hwnd) = unsafe { FindWindowW(None, w!("DeskPH")) } {
        unsafe {
            if IsZoomed(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            } else {
                let _ = ShowWindow(hwnd, SW_MAXIMIZE);
            }
        }
    }
}

#[cfg(windows)]
fn request_close() {
    use windows::core::w;
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};
    if let Ok(hwnd) = unsafe { FindWindowW(None, w!("DeskPH")) } {
        unsafe {
            let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

#[cfg(not(windows))]
fn toggle_maximize_window() {}
#[cfg(not(windows))]
fn request_close() {}
#[cfg(not(windows))]
fn capture_window_state() -> Option<config::WindowState> {
    None
}
#[cfg(not(windows))]
fn save_window_state(_shared: &SharedState) {}
#[cfg(not(windows))]
fn restore_window_state(_shared: &SharedState) {}

#[cfg(test)]
mod tests {
    use super::{decode_background, join_args, split_args};

    #[test]
    fn config_background_decodes() {
        let config = crate::config::load();
        if let Some(data) = config.settings.background_image {
            let image = decode_background(&data).expect("background should decode");
            println!("background size: {:?}", image.size());
        }
    }

    #[test]
    fn quoted_arguments_roundtrip() {
        let parsed = split_args(r#"--file "C:\My Folder\app.exe" --verbose"#);
        assert_eq!(
            parsed,
            vec!["--file", r"C:\My Folder\app.exe", "--verbose"]
        );
        assert_eq!(
            join_args(&parsed),
            r#"--file "C:\My Folder\app.exe" --verbose"#
        );
    }
}

#[cfg(windows)]
fn hide_to_tray() {
    hide_window();
}

#[cfg(not(windows))]
fn hide_to_tray() {}

/// Turns the phone screen off when the editor is really quitting. If Windows
/// itself shuts down, the phone notices the lost connection and sleeps after
/// its 30 s clock-mode timeout.
fn sleep_phone(shared: &SharedState) {
    let adb_path = shared
        .lock()
        .ok()
        .and_then(|guard| guard.config.adb_path.clone());
    let _ = Adb::new(adb_path).sleep_screen();
}

#[cfg(windows)]
fn hide_window() {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, ShowWindow, SW_HIDE};
    if let Ok(hwnd) = unsafe { FindWindowW(None, w!("DeskPH")) } {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
}

#[cfg(windows)]
fn show_window() {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    if let Ok(hwnd) = unsafe { FindWindowW(None, w!("DeskPH")) } {
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}
