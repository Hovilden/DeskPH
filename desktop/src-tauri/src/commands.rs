use crate::autostart;
use crate::config::{self, Config, Page, Widget};
use crate::preview;
use crate::state::SharedState;
use crate::window::{self, UiState};
use base64::Engine;
use crossbeam_channel::Sender;
use image::ImageEncoder;
use serde::Serialize;
use std::io::Read;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager, State};

#[derive(Default)]
pub struct History {
    undo: Mutex<Vec<Config>>,
    redo: Mutex<Vec<Config>>,
    last_snapshot: Mutex<u64>,
}

impl History {
    fn remember(&self, config: &Config) {
        let now = crate::telemetry::now_ms();
        let mut last = self.last_snapshot.lock().unwrap();
        if now.saturating_sub(*last) > 700 {
            let mut undo = self.undo.lock().unwrap();
            undo.push(config.clone());
            if undo.len() > 50 {
                undo.remove(0);
            }
        }
        *last = now;
        self.redo.lock().unwrap().clear();
    }

    fn can_undo(&self) -> bool {
        !self.undo.lock().unwrap().is_empty()
    }

    fn can_redo(&self) -> bool {
        !self.redo.lock().unwrap().is_empty()
    }

    fn swap(&self, shared: &SharedState, from_undo: bool) -> bool {
        let mut guard = shared.lock().unwrap();
        let target = if from_undo {
            self.undo.lock().unwrap().pop()
        } else {
            self.redo.lock().unwrap().pop()
        };
        let Some(target) = target else {
            return false;
        };
        let current = std::mem::replace(&mut guard.config, target);
        if from_undo {
            self.redo.lock().unwrap().push(current);
        } else {
            self.undo.lock().unwrap().push(current);
        }
        *self.last_snapshot.lock().unwrap() = 0;
        guard.revision = guard.revision.wrapping_add(1);
        guard.dirty = true;
        guard.pending_send = true;
        true
    }
}

fn mutate(shared: &SharedState, history: &History, update: impl FnOnce(&mut Config)) {
    let mut guard = shared.lock().unwrap();
    history.remember(&guard.config);
    update(&mut guard.config);
    guard.revision = guard.revision.wrapping_add(1);
    guard.dirty = true;
    guard.pending_send = true;
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsView {
    accent: String,
    opacity: f32,
    font_scale: f32,
    orientation: String,
    dim_minutes: u32,
    process_icons: bool,
    animations: bool,
    language: String,
    show_top_bar: bool,
    disconnect_mode: String,
    widget_scale: f32,
    grid_landscape_columns: i32,
    grid_landscape_rows: i32,
    grid_portrait_columns: i32,
    grid_portrait_rows: i32,
    brightness: u8,
    theme_profile: String,
    widget_opacity: u32,
    ui_brightness: u32,
    theme_mode: String,
    bg_image_enabled: bool,
    has_editor_bg_image: bool,
    editor_background_hash: String,
    bg_translucent_enabled: bool,
    bg_image_brightness: u32,
    bg_card_transparency: u32,
    bg_card_blur: u32,
    bg_translucent_perf: String,
    rounded_frame: bool,
    has_disconnect_image: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatteryView {
    level: Option<i32>,
    charging: Option<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WidgetView {
    id: String,
    kind: String,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: String,
    icon: String,
    icon_data: Option<String>,
    image_data: Option<String>,
    metric: String,
    color: Option<String>,
    value: String,
    detail: String,
    active: bool,
    checklist: Vec<String>,
    options_text: String,
    action_type: String,
    action_target: String,
    action_args: String,
    options: serde_json::Value,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PageView {
    id: String,
    name: String,
    landscape: Vec<WidgetView>,
    portrait: Vec<WidgetView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    settings: SettingsView,
    pages: Vec<PageView>,
    connected: bool,
    app_connected: bool,
    device_connected: bool,
    app_status: String,
    battery: Option<BatteryView>,
    pending: bool,
    dirty: bool,
    can_undo: bool,
    can_redo: bool,
    autostart: bool,
    start_minimized: bool,
    cpu_temp_text: String,
    cpu_temp_available: bool,
    cpu_temp_source: String,
    opencode_status: String,
    background_hash: String,
    weather: crate::telemetry::Weather,
    devices: Vec<crate::adb::DeviceInfo>,
    active_serial: Option<String>,
    wifi_address: Option<String>,
    volume_percent: Option<i32>,
    system: crate::telemetry::SystemMetrics,
    processes: Vec<crate::telemetry::ProcessInfo>,
    media: crate::telemetry::MediaStatus,
    obs: ObsView,
    audio_peak: f32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ObsView {
    enabled: bool,
    host: String,
    port: u16,
    has_password: bool,
    connected: bool,
    error: String,
    scenes: Vec<String>,
    current_scene: String,
    streaming: bool,
    recording: bool,
    virtual_cam: bool,
    audio_inputs: Vec<crate::obs::ObsAudioInput>,
    scene_items: Vec<crate::obs::ObsSceneItem>,
    version: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddWidgetResult {
    page_id: String,
    widget_id: String,
}

fn widget_view(
    widget: &Widget,
    telemetry: &crate::telemetry::Telemetry,
    battery_level: Option<i32>,
) -> WidgetView {
    let (value, detail) = preview::value_for(widget, telemetry, battery_level);
    let (action_type, action_target, action_args) = preview::action_fields(widget);
    let active = if widget.kind == "opencode" {
        let requested = preview::options_text(&widget.options).trim().to_lowercase();
        let provider = if requested.is_empty() { "opencode".to_string() } else { requested };
        telemetry
            .agents
            .iter()
            .find(|agent| agent.id == provider)
            .or_else(|| telemetry.agents.iter().find(|agent| agent.id == "opencode"))
            .map(|agent| agent.active)
            .unwrap_or(false)
    } else {
        false
    };
    WidgetView {
        id: widget.id.clone(),
        kind: widget.kind.clone(),
        x: widget.x,
        y: widget.y,
        w: widget.w,
        h: widget.h,
        label: widget.label.clone(),
        icon: widget.icon.clone().unwrap_or_default(),
        icon_data: widget.icon_data.clone(),
        image_data: widget.image_data.clone(),
        metric: widget.metric.clone().unwrap_or_default(),
        color: widget.color.clone(),
        value,
        detail,
        active,
        checklist: preview::checklist_items(&widget.options),
        options_text: preview::options_text(&widget.options),
        action_type,
        action_target,
        action_args,
        options: widget.options.clone(),
    }
}

fn snapshot(shared: &SharedState, history: &History) -> Snapshot {
    let guard = shared.lock().unwrap();
    let telemetry = &guard.telemetry;
    let battery_level = guard.battery.as_ref().and_then(|b| b.level);
    let pages = guard
        .config
        .pages
        .iter()
        .map(|page| PageView {
            id: page.id.clone(),
            name: page.name.clone(),
            landscape: page
                .landscape
                .iter()
                .map(|w| widget_view(w, telemetry, battery_level))
                .collect(),
            portrait: page
                .portrait
                .iter()
                .map(|w| widget_view(w, telemetry, battery_level))
                .collect(),
        })
        .collect();

    let opencode = &telemetry.opencode;
    let opencode_status = if opencode.ok {
        match (&opencode.model, &opencode.title) {
            (Some(model), Some(title)) => format!("OpenCode · {model} · {title}"),
            (Some(model), None) => format!("OpenCode · {model}"),
            _ => "OpenCode".to_string(),
        }
    } else {
        "OpenCode sin conexión".to_string()
    };
    let cpu_temp_text = match telemetry.system.cpu.temp_c {
        Some(value) => format!(
            "{value:.0} °C{}",
            telemetry
                .system
                .cpu
                .temp_source
                .as_deref()
                .map(|source| format!(" · {source}"))
                .unwrap_or_default()
        ),
        None => "n/d".to_string(),
    };

    let bg = guard
        .config
        .settings
        .background_image
        .as_deref()
        .unwrap_or("");
    let bg_hash = format!(
        "{}:{:x}",
        bg.len(),
        bg.as_bytes()
            .iter()
            .take(64)
            .fold(0u64, |hash, byte| hash.wrapping_mul(31).wrapping_add(*byte as u64))
    );
    let editor_bg = guard
        .config
        .editor_bg_image
        .as_deref()
        .unwrap_or("");
    let editor_bg_hash = format!(
        "{}:{:x}",
        editor_bg.len(),
        editor_bg
            .as_bytes()
            .iter()
            .take(64)
            .chain(editor_bg.as_bytes().iter().rev().take(64))
            .fold(0u64, |hash, byte| hash.wrapping_mul(31).wrapping_add(*byte as u64))
    );

    Snapshot {
        settings: SettingsView {
            accent: guard.config.settings.accent.clone(),
            opacity: guard.config.settings.opacity,
            font_scale: guard.config.settings.font_scale,
            orientation: guard.config.settings.orientation.clone(),
            dim_minutes: guard.config.settings.dim_minutes,
            process_icons: guard.config.settings.process_icons,
            animations: guard.config.settings.animations,
            language: guard.config.settings.language.clone(),
            show_top_bar: guard.config.settings.show_top_bar,
            disconnect_mode: guard.config.settings.disconnect_mode.clone(),
            widget_scale: guard.config.settings.widget_scale,
            grid_landscape_columns: guard.config.settings.grid_landscape_columns,
            grid_landscape_rows: guard.config.settings.grid_landscape_rows,
            grid_portrait_columns: guard.config.settings.grid_portrait_columns,
            grid_portrait_rows: guard.config.settings.grid_portrait_rows,
            brightness: guard.config.settings.brightness,
            theme_profile: guard.config.settings.theme_profile.clone(),
            widget_opacity: guard.config.settings.widget_opacity,
            ui_brightness: guard.config.settings.ui_brightness,
            theme_mode: guard.config.settings.theme_mode.clone(),
            bg_image_enabled: guard.config.settings.bg_image_enabled,
            has_editor_bg_image: guard.config.editor_bg_image.is_some(),
            editor_background_hash: editor_bg_hash,
            bg_translucent_enabled: guard.config.settings.bg_translucent_enabled,
            bg_image_brightness: guard.config.settings.bg_image_brightness,
            bg_card_transparency: guard.config.settings.bg_card_transparency,
            bg_card_blur: guard.config.settings.bg_card_blur,
            bg_translucent_perf: guard.config.settings.bg_translucent_perf.clone(),
            rounded_frame: guard.config.settings.rounded_frame,
            has_disconnect_image: guard.config.settings.disconnect_image.is_some(),
        },
        pages,
        connected: guard.connected,
        app_connected: guard.app_connected,
        device_connected: guard.device_connected,
        app_status: guard.app_status.clone(),
        battery: guard.battery.as_ref().map(|b| BatteryView {
            level: b.level,
            charging: b.charging,
        }),
        pending: guard.pending_send,
        dirty: guard.dirty,
        can_undo: history.can_undo(),
        can_redo: history.can_redo(),
        autostart: guard.autostart,
        start_minimized: guard.config.start_minimized,
        cpu_temp_text,
        cpu_temp_available: telemetry.system.cpu.temp_c.is_some(),
        cpu_temp_source: telemetry.system.cpu.temp_source.clone().unwrap_or_default(),
        opencode_status,
        background_hash: bg_hash,
        weather: telemetry.weather.clone(),
        devices: guard.devices.clone(),
        active_serial: guard
            .active_serial
            .clone()
            .or_else(|| guard.config.device_serial.clone()),
        wifi_address: guard.config.wifi_address.clone(),
        volume_percent: telemetry.system.volume_percent,
        system: telemetry.system.clone(),
        processes: telemetry.processes.clone(),
        media: telemetry.media.clone(),
        obs: ObsView {
            enabled: guard.config.obs.enabled,
            host: guard.config.obs.host.clone(),
            port: guard.config.obs.port,
            has_password: !guard.config.obs.password.is_empty(),
            connected: guard.obs.connected,
            error: guard.obs.error.clone(),
            scenes: guard.obs.scenes.clone(),
            current_scene: guard.obs.current_scene.clone(),
            streaming: guard.obs.streaming,
            recording: guard.obs.recording,
            virtual_cam: guard.obs.virtual_cam,
            audio_inputs: guard.obs.audio_inputs.clone(),
            scene_items: guard.obs.scene_items.clone(),
            version: guard.obs.version.clone(),
        },
        audio_peak: crate::audio_meter::level(),
    }
}

#[tauri::command]
pub fn get_snapshot(shared: State<SharedState>, history: State<History>) -> Snapshot {
    snapshot(&shared, &history)
}

#[tauri::command]
pub fn get_background(shared: State<SharedState>) -> Option<String> {
    shared
        .lock()
        .ok()
        .and_then(|guard| guard.config.settings.background_image.clone())
}

#[tauri::command]
pub fn save_config(shared: State<SharedState>, history: State<History>) -> Result<Snapshot, String> {
    let config = {
        let mut guard = shared.lock().map_err(|e| e.to_string())?;
        let config = guard.config.clone();
        let revision = guard.revision;
        let result = config::save(&config);
        if result.is_ok() {
            guard.dirty = guard.revision != revision;
        }
        result?;
        config
    };
    let _ = config;
    Ok(snapshot(&shared, &history))
}

#[tauri::command]
pub fn send_config(
    shared: State<SharedState>,
    history: State<History>,
    tx: State<Sender<Config>>,
) -> Result<Snapshot, String> {
    let config = shared
        .lock()
        .map_err(|e| e.to_string())?
        .config
        .clone();
    config::save(&config)?;
    if let Ok(mut guard) = shared.lock() {
        guard.dirty = false;
    }
    let _ = tx.send(config);
    Ok(snapshot(&shared, &history))
}

#[tauri::command]
pub fn set_autostart(shared: State<SharedState>, enabled: bool) -> bool {
    let ok = autostart::set_autostart(enabled, 5);
    if ok {
        if let Ok(mut guard) = shared.lock() {
            guard.autostart = enabled;
        }
    }
    ok
}

#[tauri::command]
pub fn set_start_minimized(shared: State<SharedState>, history: State<History>, enabled: bool) {
    mutate(&shared, &history, |config| config.start_minimized = enabled);
}

#[tauri::command]
pub fn set_accent(shared: State<SharedState>, history: State<History>, accent: String) {
    mutate(&shared, &history, |config| config.settings.accent = accent);
}

#[tauri::command]
pub fn set_dim_minutes(shared: State<SharedState>, history: State<History>, minutes: u32) {
    mutate(&shared, &history, |config| {
        config.settings.dim_minutes = minutes.min(60)
    });
}

#[tauri::command]
pub fn set_animations(shared: State<SharedState>, history: State<History>, enabled: bool) {
    mutate(&shared, &history, |config| {
        config.settings.animations = enabled
    });
}

#[tauri::command]
pub fn set_language(shared: State<SharedState>, history: State<History>, language: String) {
    let language = match language.to_lowercase().as_str() {
        "en" | "zh" | "ja" => language.to_lowercase(),
        _ => "es".into(),
    };
    mutate(&shared, &history, |config| {
        config.settings.language = language;
    });
}

#[tauri::command]
pub fn set_process_icons(shared: State<SharedState>, history: State<History>, enabled: bool) {
    mutate(&shared, &history, |config| {
        config.settings.process_icons = enabled
    });
}

#[tauri::command]
pub fn set_show_top_bar(shared: State<SharedState>, history: State<History>, enabled: bool) {
    mutate(&shared, &history, |config| {
        config.settings.show_top_bar = enabled
    });
}

#[tauri::command]
pub fn set_disconnect_mode(shared: State<SharedState>, history: State<History>, mode: String) {
    let mode = match mode.to_lowercase().as_str() {
        "image" | "background" => mode.to_lowercase(),
        _ => "clock".into(),
    };
    mutate(&shared, &history, |config| {
        config.settings.disconnect_mode = mode;
    });
}

#[tauri::command]
pub fn set_widget_scale(shared: State<SharedState>, history: State<History>, scale: f32) {
    mutate(&shared, &history, |config| {
        config.settings.widget_scale = scale.clamp(0.7, 1.3);
    });
}

#[tauri::command]
pub fn set_grid(
    shared: State<SharedState>,
    history: State<History>,
    landscape: bool,
    columns: i32,
    rows: i32,
) {
    mutate(&shared, &history, |config| {
        crate::config::set_grid(config, landscape, columns, rows);
    });
}

#[tauri::command]
pub fn set_brightness(shared: State<SharedState>, history: State<History>, brightness: u8) {
    mutate(&shared, &history, |config| {
        config.settings.brightness = brightness.clamp(10, 100);
    });
}

#[tauri::command]
pub fn set_brightness_live(
    shared: State<SharedState>,
    tx: State<Sender<f32>>,
    brightness: u8,
) {
    let value = brightness.clamp(10, 100);
    if let Ok(mut guard) = shared.lock() {
        guard.config.settings.brightness = value;
        guard.dirty = true;
    }
    let _ = tx.send(value as f32 / 100.0);
}

#[tauri::command]
pub fn get_audio_peak() -> f32 {
    crate::audio_meter::level()
}

#[tauri::command]
pub fn set_theme_profile(
    shared: State<SharedState>,
    history: State<History>,
    profile: String,
) {
    let profile = profile.trim().to_lowercase();
    let profile = if matches!(
        profile.as_str(),
        "crimson"
            | "rosewood"
            | "ember"
            | "forest"
            | "abyss"
            | "amethyst"
            | "amber"
            | "creeper"
            | "midnight"
    ) {
        profile
    } else {
        "crimson".into()
    };
    mutate(&shared, &history, |config| {
        config.settings.theme_profile = profile;
    });
}

#[tauri::command]
pub fn set_widget_opacity(
    shared: State<SharedState>,
    history: State<History>,
    opacity: u32,
) {
    mutate(&shared, &history, |config| {
        config.settings.widget_opacity = opacity.clamp(15, 100);
    });
}

#[tauri::command]
pub fn set_ui_brightness(
    shared: State<SharedState>,
    history: State<History>,
    brightness: u32,
) {
    mutate(&shared, &history, |config| {
        config.settings.ui_brightness = brightness.clamp(60, 140);
    });
}

#[tauri::command]
pub fn set_theme_mode(shared: State<SharedState>, history: State<History>, mode: String) {
    let mode = match mode.trim().to_lowercase().as_str() {
        "light" | "dark" => mode.trim().to_lowercase(),
        _ => "auto".into(),
    };
    mutate(&shared, &history, |config| {
        config.settings.theme_mode = mode;
    });
}

#[tauri::command]
pub fn set_rounded_frame(shared: State<SharedState>, history: State<History>, enabled: bool) {
    mutate(&shared, &history, |config| {
        config.settings.rounded_frame = enabled;
    });
}

#[tauri::command]
pub fn set_bg_image_enabled(shared: State<SharedState>, history: State<History>, enabled: bool) {
    mutate(&shared, &history, |config| {
        config.settings.bg_image_enabled = enabled;
        if enabled {
            config.settings.bg_translucent_enabled = false;
        }
    });
}

#[tauri::command]
pub fn set_bg_translucent_enabled(
    shared: State<SharedState>,
    history: State<History>,
    enabled: bool,
) {
    mutate(&shared, &history, |config| {
        config.settings.bg_translucent_enabled = enabled;
        if enabled {
            config.settings.bg_image_enabled = false;
        }
    });
}

#[tauri::command]
pub fn set_bg_image_brightness(shared: State<SharedState>, history: State<History>, value: u32) {
    mutate(&shared, &history, |config| {
        config.settings.bg_image_brightness = value.clamp(20, 150);
    });
}

#[tauri::command]
pub fn set_bg_card_transparency(shared: State<SharedState>, history: State<History>, value: u32) {
    mutate(&shared, &history, |config| {
        config.settings.bg_card_transparency = value.clamp(0, 85);
    });
}

#[tauri::command]
pub fn set_bg_card_blur(shared: State<SharedState>, history: State<History>, value: u32) {
    mutate(&shared, &history, |config| {
        config.settings.bg_card_blur = value.clamp(0, 24);
    });
}

#[tauri::command]
pub fn set_bg_translucent_perf(shared: State<SharedState>, history: State<History>, perf: String) {
    let perf = match perf.trim().to_lowercase().as_str() {
        "balanced" | "low" => perf.trim().to_lowercase(),
        _ => "high".into(),
    };
    mutate(&shared, &history, |config| {
        config.settings.bg_translucent_perf = perf;
    });
}

/// Solo se abren enlaces http(s) con caracteres de URL normales: nada de
/// comillas, espacios ni comandos que `cmd /C start` pueda interpretar.
fn is_safe_external_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return false;
    }
    url.len() <= 2048
        && url.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || "-._~:/?#[]@!$&'()*+,;=%".contains(c)
        })
}

#[tauri::command]
pub fn open_external(url: String) -> Result<(), String> {
    let url = url.trim();
    if !is_safe_external_url(url) {
        return Err("URL no permitida".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut command = std::process::Command::new("cmd.exe");
        command.raw_arg(format!("/C start \"\" \"{url}\""));
        command.creation_flags(0x08000000);
        command.spawn().map_err(|error| error.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|error| error.to_string())?;
        Ok(())
    }
}

#[tauri::command]
pub fn get_editor_background(shared: State<SharedState>) -> Option<String> {
    shared
        .lock()
        .ok()
        .and_then(|guard| guard.config.editor_bg_image.clone())
}

#[tauri::command]
pub async fn pick_editor_background(shared: State<'_, SharedState>) -> Result<Snapshot, String> {
    let shared = Arc::clone(shared.inner());
    let chosen = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
    })
    .await
    .map_err(|error| error.to_string())?;
    let Some(path) = chosen else {
        return Ok(crate::commands::snapshot_without_history(&shared));
    };
    let data = tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        let image = image::open(&path).map_err(|error| error.to_string())?;
        let thumb = image.thumbnail(1920, 1920);
        let rgb = thumb.to_rgb8();
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 84)
            .encode(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                image::ExtendedColorType::Rgb8,
            )
            .map_err(|error| error.to_string())?;
        Ok(base64::engine::general_purpose::STANDARD.encode(jpeg))
    })
    .await
    .map_err(|error| error.to_string())??;

    if let Ok(mut guard) = shared.lock() {
        guard.config.editor_bg_image = Some(data);
        guard.config.settings.bg_image_enabled = true;
        guard.config.settings.bg_translucent_enabled = false;
        guard.dirty = true;
        guard.pending_send = true;
        guard.revision = guard.revision.wrapping_add(1);
        let _ = config::save(&guard.config);
    }
    Ok(crate::commands::snapshot_without_history(&shared))
}

#[tauri::command]
pub fn clear_editor_background(shared: State<SharedState>, history: State<History>) -> Snapshot {
    mutate(&shared, &history, |config| {
        config.editor_bg_image = None;
        config.settings.bg_image_enabled = false;
    });
    snapshot(&shared, &history)
}

#[tauri::command]
pub fn set_widget_options(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
    options: serde_json::Value,
) {
    mutate(&shared, &history, |config| {
        let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) else {
            return;
        };
        let Some(widget) = page
            .widgets_mut(landscape)
            .iter_mut()
            .find(|widget| widget.id == widget_id)
        else {
            return;
        };
        widget.options = options;
    });
}

#[tauri::command]
pub fn set_device_serial(shared: State<SharedState>, serial: String) {
    if let Ok(mut guard) = shared.lock() {
        let serial = serial.trim().to_string();
        guard.config.device_serial = if serial.is_empty() { None } else { Some(serial.clone()) };
        guard.active_serial = if serial.is_empty() { None } else { Some(serial) };
        guard.dirty = true;
        guard.revision = guard.revision.wrapping_add(1);
    }
}

#[tauri::command]
pub fn add_page(shared: State<SharedState>, history: State<History>) -> String {
    let id = preview::next_id("page");
    let name = format!(
        "Página {}",
        shared
            .lock()
            .map(|guard| guard.config.pages.len() + 1)
            .unwrap_or(1)
    );
    mutate(&shared, &history, |config| {
        config.pages.push(Page::new(&id, &name));
    });
    id
}

#[tauri::command]
pub fn duplicate_page(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
) -> Option<String> {
    let new_id = preview::next_id("page");
    let mut created = false;
    mutate(&shared, &history, |config| {
        let index = config
            .pages
            .iter()
            .position(|page| page.id == page_id)
            .unwrap_or(0);
        let Some(source) = config.pages.get(index).cloned() else {
            return;
        };
        let mut copy = source;
        copy.id = new_id.clone();
        copy.name = format!("{} copia", copy.name);
        for widget in copy.portrait.iter_mut().chain(copy.landscape.iter_mut()) {
            widget.id = preview::next_id("w");
        }
        config.pages.insert(index + 1, copy);
        created = true;
    });
    if created { Some(new_id) } else { None }
}

#[tauri::command]
pub fn delete_page(shared: State<SharedState>, history: State<History>, page_id: String) -> bool {
    let mut removed = false;
    mutate(&shared, &history, |config| {
        if config.pages.len() <= 1 {
            return;
        }
        if let Some(index) = config.pages.iter().position(|page| page.id == page_id) {
            config.pages.remove(index);
            removed = true;
        }
    });
    removed
}

#[tauri::command]
pub fn rename_page(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    name: String,
) {
    mutate(&shared, &history, |config| {
        if let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) {
            page.name = name;
        }
    });
}

#[tauri::command]
pub fn add_widget(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    kind: String,
    landscape: bool,
) -> Result<AddWidgetResult, String> {
    let template = preview::widget_template(&kind);
    let id = preview::next_id("w");
    let default_options = preview::default_options(&kind);
    let mut result: Option<AddWidgetResult> = None;

    {
        let guard = shared.lock().map_err(|error| error.to_string())?;
        let Some(page) = guard.config.pages.iter().find(|page| page.id == page_id) else {
            return Err("Página no encontrada".into());
        };
        if preview::free_slot_fit(page, &guard.config.settings, landscape, template.4, template.5)
            .is_none()
        {
            return Err("No hay espacio en esta página".into());
        }
    }

    mutate(&shared, &history, |config| {
        let Some(page) = config.pages.iter().find(|page| page.id == page_id) else {
            return;
        };
        let Some((x, y, w, h)) =
            preview::free_slot_fit(page, &config.settings, landscape, template.4, template.5)
        else {
            return;
        };
        let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) else {
            return;
        };
        page.widgets_mut(landscape).push(Widget {
            id: id.clone(),
            kind: template.0.into(),
            x,
            y,
            w,
            h,
            label: template.1.into(),
            icon: Some(template.2.into()),
            icon_data: None,
            image_data: None,
            metric: template.3.map(str::to_string),
            color: None,
            action: None,
            options: if default_options.is_null() {
                template
                    .6
                    .map(|value| serde_json::Value::String(value.into()))
                    .unwrap_or(serde_json::Value::Null)
            } else {
                default_options.clone()
            },
        });
        result = Some(AddWidgetResult {
            page_id: page_id.clone(),
            widget_id: id.clone(),
        });
    });

    result.ok_or_else(|| "No hay espacio en esta página".to_string())
}

#[tauri::command]
pub fn delete_widget(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
) {
    mutate(&shared, &history, |config| {
        if let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) {
            page.widgets_mut(landscape).retain(|w| w.id != widget_id);
        }
    });
}

#[tauri::command]
pub fn duplicate_widget(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
) -> Option<String> {
    let new_id = preview::next_id("w");
    let mut created = false;
    mutate(&shared, &history, |config| {
        let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) else {
            return;
        };
        let Some(source) = page
            .widgets_mut(landscape)
            .iter()
            .find(|w| w.id == widget_id)
            .cloned()
        else {
            return;
        };
        let Some((x, y, w, h)) = preview::free_slot_fit(
            page,
            &config.settings,
            landscape,
            source.w,
            source.h,
        ) else {
            return;
        };
        let mut copy = source;
        copy.id = new_id.clone();
        copy.x = x;
        copy.y = y;
        copy.w = w;
        copy.h = h;
        page.widgets_mut(landscape).push(copy);
        created = true;
    });
    if created { Some(new_id) } else { None }
}

#[tauri::command]
pub fn update_widget(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
    field: String,
    value: String,
) {
    mutate(&shared, &history, |config| {
        let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) else {
            return;
        };
        let Some(widget) = page.widgets_mut(landscape).iter_mut().find(|w| w.id == widget_id)
        else {
            return;
        };
        match field.as_str() {
            "label" => widget.label = value,
            "icon" => {
                let value = value.trim().to_string();
                widget.icon = if value.is_empty() { None } else { Some(value) };
            }
            "metric" => {
                let value = value.trim().to_string();
                widget.metric = if value.is_empty() { None } else { Some(value) };
            }
            "image" => {
                let value = value.trim().to_string();
                widget.image_data = if value.is_empty() { None } else { Some(value) };
            }
            "options" => widget.options = serde_json::Value::String(value),
            _ => {}
        }
    });
}

#[tauri::command]
pub fn set_widget_action(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
    kind: String,
    target: String,
    args: String,
) {
    mutate(&shared, &history, |config| {
        let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) else {
            return;
        };
        let Some(widget) = page.widgets_mut(landscape).iter_mut().find(|w| w.id == widget_id)
        else {
            return;
        };
        widget.action = if kind.is_empty() {
            None
        } else {
            Some(preview::build_action(
                &kind,
                &target,
                preview::split_args(&args),
            ))
        };
    });
}

#[tauri::command]
pub fn move_widget(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
    dx: i32,
    dy: i32,
) {
    mutate(&shared, &history, |config| {
        let (columns, rows) = preview::grid_size(&config.settings, landscape);
        if let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) {
            if let Some(widget) = page.widgets_mut(landscape).iter_mut().find(|w| w.id == widget_id)
            {
                widget.x = (widget.x + dx).clamp(0, (columns - widget.w).max(0));
                widget.y = (widget.y + dy).clamp(0, (rows - widget.h).max(0));
            }
        }
    });
}

#[tauri::command]
pub fn resize_widget(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
    dx: i32,
    dy: i32,
) {
    mutate(&shared, &history, |config| {
        let (columns, rows) = preview::grid_size(&config.settings, landscape);
        if let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) {
            if let Some(widget) = page.widgets_mut(landscape).iter_mut().find(|w| w.id == widget_id)
            {
                widget.w = (widget.w + dx).clamp(1, (columns - widget.x).max(1));
                widget.h = (widget.h + dy).clamp(1, (rows - widget.y).max(1));
            }
        }
    });
}

#[tauri::command]
pub fn test_action(shared: State<SharedState>, widget_id: String) -> String {
    let config = match shared.lock() {
        Ok(guard) => guard.config.clone(),
        Err(error) => return error.to_string(),
    };
    match crate::actions::execute(&widget_id, &config) {
        Ok(()) => format!("Acción probada: {widget_id}"),
        Err(error) => format!("No se pudo ejecutar {widget_id}: {error}"),
    }
}

#[tauri::command]
pub fn undo(shared: State<SharedState>, history: State<History>) -> bool {
    history.swap(&shared, true)
}

#[tauri::command]
pub fn redo(shared: State<SharedState>, history: State<History>) -> bool {
    history.swap(&shared, false)
}

#[tauri::command]
pub async fn pick_background(shared: State<'_, SharedState>) -> Result<Snapshot, String> {
    let shared = Arc::clone(shared.inner());
    let chosen = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .add_filter("Imágenes", &["png", "jpg", "jpeg"])
            .pick_file()
    })
    .await
    .map_err(|error| error.to_string())?;
    let Some(path) = chosen else {
        return Ok(crate::commands::snapshot_without_history(&shared));
    };
    let data = tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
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
    })
    .await
    .map_err(|error| error.to_string())??;

    if let Ok(mut guard) = shared.lock() {
        guard.config.settings.background_image = Some(data);
        guard.dirty = true;
        guard.pending_send = true;
        guard.revision = guard.revision.wrapping_add(1);
        let _ = config::save(&guard.config);
    }
    Ok(crate::commands::snapshot_without_history(&shared))
}

#[tauri::command]
pub fn reset_background(shared: State<SharedState>) -> Snapshot {
    if let Ok(mut guard) = shared.lock() {
        guard.config.settings.background_image = None;
        guard.dirty = true;
        guard.pending_send = true;
        guard.revision = guard.revision.wrapping_add(1);
        let _ = config::save(&guard.config);
    }
    snapshot_without_history(&shared)
}

#[tauri::command]
pub async fn pick_disconnect_image(shared: State<'_, SharedState>) -> Result<Snapshot, String> {
    let shared = Arc::clone(shared.inner());
    let chosen = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
    })
    .await
    .map_err(|error| error.to_string())?;
    let Some(path) = chosen else {
        return Ok(crate::commands::snapshot_without_history(&shared));
    };
    let data = tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        let image = image::open(&path).map_err(|error| error.to_string())?;
        let thumb = image.thumbnail(1600, 1600);
        let rgb = thumb.to_rgb8();
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 84)
            .encode(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                image::ExtendedColorType::Rgb8,
            )
            .map_err(|error| error.to_string())?;
        Ok(base64::engine::general_purpose::STANDARD.encode(jpeg))
    })
    .await
    .map_err(|error| error.to_string())??;

    if let Ok(mut guard) = shared.lock() {
        guard.config.settings.disconnect_image = Some(data);
        guard.config.settings.disconnect_mode = "image".into();
        guard.dirty = true;
        guard.pending_send = true;
        guard.revision = guard.revision.wrapping_add(1);
        let _ = config::save(&guard.config);
    }
    Ok(crate::commands::snapshot_without_history(&shared))
}

#[tauri::command]
pub fn clear_disconnect_image(shared: State<SharedState>) -> Snapshot {
    if let Ok(mut guard) = shared.lock() {
        guard.config.settings.disconnect_image = None;
        guard.config.settings.disconnect_mode = "clock".into();
        guard.dirty = true;
        guard.pending_send = true;
        guard.revision = guard.revision.wrapping_add(1);
        let _ = config::save(&guard.config);
    }
    snapshot_without_history(&shared)
}

#[tauri::command]
pub async fn pick_widget_image(
    shared: State<'_, SharedState>,
    page_id: String,
    widget_id: String,
    landscape: bool,
) -> Result<Snapshot, String> {
    let shared = Arc::clone(shared.inner());
    let chosen = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
    })
    .await
    .map_err(|error| error.to_string())?;
    let Some(path) = chosen else {
        return Ok(crate::commands::snapshot_without_history(&shared));
    };
    let data = tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        let image = image::open(&path).map_err(|error| error.to_string())?;
        let thumb = image.thumbnail(1400, 1400);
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
        Ok(format!(
            "data:image/jpeg;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(jpeg)
        ))
    })
    .await
    .map_err(|error| error.to_string())??;

    if let Ok(mut guard) = shared.lock() {
        if let Some(page) = guard.config.pages.iter_mut().find(|page| page.id == page_id) {
            if let Some(widget) = page.widgets_mut(landscape).iter_mut().find(|w| w.id == widget_id)
            {
                if widget.kind != "image" {
                    widget.kind = "image".into();
                }
                widget.image_data = Some(data);
                guard.dirty = true;
                guard.pending_send = true;
                guard.revision = guard.revision.wrapping_add(1);
                let _ = config::save(&guard.config);
            }
        }
    }
    Ok(crate::commands::snapshot_without_history(&shared))
}

#[tauri::command]
pub fn clear_widget_image(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
) {
    mutate(&shared, &history, |config| {
        if let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) {
            if let Some(widget) = page.widgets_mut(landscape).iter_mut().find(|w| w.id == widget_id)
            {
                widget.image_data = None;
            }
        }
    });
}

#[tauri::command]
pub async fn save_widget_image(
    shared: State<'_, SharedState>,
    history: State<'_, History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
    image_data: String,
) -> Result<Snapshot, String> {
    if image_data.trim().is_empty() {
        return Err("Imagen vacía".into());
    }
    let data = tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        let raw = image_data
            .split_once(',')
            .map(|(_, data)| data)
            .unwrap_or(&image_data);
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(raw)
            .map_err(|error| error.to_string())?;
        let image = image::load_from_memory(&bytes).map_err(|error| error.to_string())?;
        let thumb = image.thumbnail(1400, 1400);
        let rgb = thumb.to_rgb8();
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 85)
            .encode(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                image::ExtendedColorType::Rgb8,
            )
            .map_err(|error| error.to_string())?;
        Ok(format!(
            "data:image/jpeg;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(jpeg)
        ))
    })
    .await
    .map_err(|error| error.to_string())??;

    mutate(&shared, &history, |config| {
        if let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) {
            if let Some(widget) = page
                .widgets_mut(landscape)
                .iter_mut()
                .find(|widget| widget.id == widget_id)
            {
                widget.image_data = Some(data.clone());
            }
        }
    });
    Ok(snapshot(&shared, &history))
}

pub fn snapshot_without_history(shared: &SharedState) -> Snapshot {
    // History is optional for read-only responses; a fresh one just reports
    // undo/redo as unavailable.
    let history = History::default();
    snapshot(shared, &history)
}

#[tauri::command]
pub fn window_minimize(app: AppHandle) {
    window::hide_main(&app);
}

#[tauri::command]
pub fn window_close(app: AppHandle) {
    window::hide_main(&app);
}

#[tauri::command]
pub fn window_maximize(app: AppHandle) {
    if let Some(w) = window::main_window(&app) {
        if w.is_maximized().unwrap_or(false) {
            let _ = w.unmaximize();
        } else {
            let _ = w.maximize();
        }
    }
}

#[tauri::command]
pub fn frontend_ready(app: AppHandle) -> bool {
    let ui = app.state::<UiState>();
    let hidden = ui.start_hidden.load(Ordering::SeqCst);
    if !hidden && !ui.shown_once.swap(true, Ordering::SeqCst) {
        if let Some(w) = window::main_window(&app) {
            let _ = w.show();
            let _ = w.set_focus();
        }
    }
    !hidden
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    crate::tray::quit(&app);
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEntry {
    name: String,
    exe_path: String,
    icon_path: Option<String>,
}

#[tauri::command]
pub fn refresh_devices(shared: State<SharedState>) -> Vec<crate::adb::DeviceInfo> {
    let (path, active) = {
        let guard = match shared.lock() {
            Ok(guard) => guard,
            Err(_) => return Vec::new(),
        };
        (guard.config.adb_path.clone(), guard.config.device_serial.clone())
    };
    let devices = crate::adb::Adb::new(path).devices();
    if let Ok(mut guard) = shared.lock() {
        guard.devices = devices.clone();
        guard.active_serial = active.or_else(|| {
            devices
                .iter()
                .find(|device| device.state == "device")
                .map(|device| device.serial.clone())
        });
    }
    devices
}

#[tauri::command]
pub fn connect_wifi(shared: State<SharedState>, address: String) -> Result<Vec<crate::adb::DeviceInfo>, String> {
    let path = shared
        .lock()
        .map(|guard| guard.config.adb_path.clone())
        .unwrap_or(None);
    let adb = crate::adb::Adb::new(path);
    adb.connect_wifi(&address)?;
    let devices = adb.devices();
    if let Ok(mut guard) = shared.lock() {
        guard.config.wifi_address = Some(address.trim().to_string());
        if let Some(device) = devices
            .iter()
            .find(|device| device.state == "device" && device.serial == address.trim())
        {
            guard.config.device_serial = Some(device.serial.clone());
            guard.active_serial = Some(device.serial.clone());
        }
        guard.dirty = true;
        guard.revision = guard.revision.wrapping_add(1);
    }
    Ok(devices)
}

#[tauri::command]
pub fn enable_wifi(shared: State<SharedState>, port: Option<u16>) -> Result<String, String> {
    let (path, serial) = {
        let guard = shared.lock().map_err(|error| error.to_string())?;
        (guard.config.adb_path.clone(), guard.config.device_serial.clone())
    };
    let adb = crate::adb::Adb::new(path.clone()).with_serial(serial);
    let ip = adb
        .wifi_ip()
        .ok_or_else(|| "No se pudo leer la IP Wi-Fi del móvil. Activa Wi-Fi en el móvil.".to_string())?;
    let port = port.unwrap_or(5555);
    adb.enable_tcpip(port)?;
    std::thread::sleep(std::time::Duration::from_millis(900));
    let adb = crate::adb::Adb::new(path);
    let address = format!("{ip}:{port}");
    let _ = adb.connect_wifi(&address);
    if let Ok(mut guard) = shared.lock() {
        guard.config.wifi_address = Some(address.clone());
        guard.config.device_serial = Some(address.clone());
        guard.active_serial = Some(address.clone());
        guard.dirty = true;
        guard.revision = guard.revision.wrapping_add(1);
    }
    Ok(address)
}

#[tauri::command]
pub fn set_wifi_address(shared: State<SharedState>, address: String) -> String {
    let address = address.trim().to_string();
    if let Ok(mut guard) = shared.lock() {
        guard.config.wifi_address = if address.is_empty() { None } else { Some(address.clone()) };
        guard.dirty = true;
        guard.revision = guard.revision.wrapping_add(1);
    }
    address
}

fn looks_like_package_id(name: &str) -> bool {
    let trimmed = name.trim();
    let lower = trimmed.to_lowercase();
    if lower.starts_with("ms-resource:") {
        return true;
    }
    trimmed.len() >= 20
        && trimmed.contains('-')
        && trimmed
            .chars()
            .all(|c| c.is_ascii_hexdigit() || c == '-')
}

#[tauri::command]
pub async fn scan_apps() -> Vec<AppEntry> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut apps = app_launcher::detect::detect_apps();
        apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let mut seen = std::collections::HashSet::new();
        apps.into_iter()
            .filter(|app| !app.name.trim().is_empty() && !looks_like_package_id(&app.name))
            .filter(|app| {
                let key = format!("{}|{}", app.name.to_lowercase(), app.exe_path.to_lowercase());
                seen.insert(key)
            })
            .take(300)
            .map(|app| AppEntry {
                name: app.name,
                exe_path: app.exe_path,
                icon_path: app.icon_path,
            })
            .collect()
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
pub async fn extract_app_icon(
    exe_path: Option<String>,
    icon_path: Option<String>,
) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let icon = app_launcher::icons::extract_icon(exe_path.as_deref(), icon_path.as_deref());
        icon.and_then(|data| shrink_icon_data(&data))
    })
    .await
    .ok()
    .flatten()
}

fn shrink_icon_data(data_url: &str) -> Option<String> {
    let raw = data_url.split_once(',').map(|(_, data)| data).unwrap_or(data_url);
    let bytes = base64::engine::general_purpose::STANDARD.decode(raw).ok()?;
    shrink_icon_bytes(&bytes)
}

fn icon_data_is_small(data_url: &str) -> bool {
    let raw = data_url.split_once(',').map(|(_, data)| data).unwrap_or(data_url);
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(raw) else {
        return true;
    };
    match image::load_from_memory(&bytes) {
        Ok(image) => image.width().min(image.height()) < 128,
        Err(_) => true,
    }
}

fn shrink_icon_bytes(bytes: &[u8]) -> Option<String> {
    let image = image::load_from_memory(bytes).ok()?;
    let small = image.thumbnail(256, 256).to_rgba8();
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(
            small.as_raw(),
            small.width(),
            small.height(),
            image::ExtendedColorType::Rgba8,
        )
        .ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(out)
    ))
}

fn fetch_url_icon(target: &str) -> Option<String> {
    let rest = target
        .trim()
        .strip_prefix("https://")
        .or_else(|| target.trim().strip_prefix("http://"))?;
    let host = rest.split(['/', '?', '#']).next()?.split(':').next()?;
    if host.is_empty() || !host.contains('.') {
        return None;
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(4))
        .build();
    // Prefer services that return 128–256 px icons. YouTube's own
    // /favicon.ico is only 16/32 px and looks blurry on the panel.
    let candidates = [
        format!("https://www.google.com/s2/favicons?domain={host}&sz=128"),
        format!("https://icons.duckduckgo.com/ip3/{host}.ico"),
        format!("https://{host}/apple-touch-icon.png"),
        format!("https://{host}/apple-touch-icon-precomposed.png"),
        format!("https://{host}/favicon.ico"),
    ];
    let mut best: Option<(u32, Vec<u8>)> = None;
    for url in candidates {
        let Ok(response) = agent
            .get(&url)
            .set(
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) DeskPH/1.0",
            )
            .call()
        else {
            continue;
        };
        let mut bytes = Vec::new();
        if response
            .into_reader()
            .take(1024 * 1024)
            .read_to_end(&mut bytes)
            .is_err()
        {
            continue;
        }
        let Ok(image) = image::load_from_memory(&bytes) else {
            continue;
        };
        let min_side = image.width().min(image.height());
        let better = best
            .as_ref()
            .map(|(side, _)| min_side > *side)
            .unwrap_or(true);
        if better {
            best = Some((min_side, bytes));
        }
        if min_side >= 128 {
            break;
        }
    }
    let (_, bytes) = best?;
    shrink_icon_bytes(&bytes)
}

#[tauri::command]
pub fn apply_app(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
    name: String,
    exe_path: String,
    icon: Option<String>,
) {
    let icon = icon.as_deref().and_then(shrink_icon_data);
    mutate(&shared, &history, |config| {
        let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) else {
            return;
        };
        let Some(widget) = page.widgets_mut(landscape).iter_mut().find(|w| w.id == widget_id)
        else {
            return;
        };
        widget.label = name;
        widget.kind = "app".into();
        widget.action = Some(preview::build_action("launch", &exe_path, Vec::new()));
        widget.icon_data = icon;
    });
}

#[tauri::command]
pub async fn pick_custom_icon(
    shared: State<'_, SharedState>,
    page_id: String,
    widget_id: String,
    landscape: bool,
) -> Result<Snapshot, String> {
    let shared = Arc::clone(shared.inner());
    let chosen = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .add_filter("Imágenes", &["png", "jpg", "jpeg", "ico", "webp", "gif"])
            .pick_file()
    })
    .await
    .map_err(|error| error.to_string())?;
    let Some(path) = chosen else {
        return Ok(crate::commands::snapshot_without_history(&shared));
    };
    let data = tauri::async_runtime::spawn_blocking(move || -> Result<Option<String>, String> {
        let is_gif = path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.eq_ignore_ascii_case("gif"))
            .unwrap_or(false);
        if is_gif {
            let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
            if bytes.len() > 3 * 1024 * 1024 {
                return Err("El GIF supera 3 MB; usa uno más pequeño".into());
            }
            let image = image::load_from_memory(&bytes).map_err(|error| error.to_string())?;
            if image.width() < 2 || image.height() < 2 {
                return Err("El GIF no es válido".into());
            }
            return Ok(Some(format!(
                "data:image/gif;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(bytes)
            )));
        }
        let image = image::open(&path).map_err(|error| error.to_string())?;
        let small = image.thumbnail(192, 192).to_rgba8();
        let mut out = Vec::new();
        image::codecs::png::PngEncoder::new(&mut out)
            .write_image(
                small.as_raw(),
                small.width(),
                small.height(),
                image::ExtendedColorType::Rgba8,
            )
            .map_err(|error| error.to_string())?;
        Ok(Some(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(out)
        )))
    })
    .await
    .map_err(|error| error.to_string())??;

    if let Ok(mut guard) = shared.lock() {
        if let Some(page) = guard.config.pages.iter_mut().find(|page| page.id == page_id) {
            if let Some(widget) = page.widgets_mut(landscape).iter_mut().find(|w| w.id == widget_id)
            {
                widget.icon_data = data;
                guard.dirty = true;
                guard.pending_send = true;
                guard.revision = guard.revision.wrapping_add(1);
                let _ = config::save(&guard.config);
            }
        }
    }
    Ok(crate::commands::snapshot_without_history(&shared))
}

#[tauri::command]
pub fn clear_custom_icon(
    shared: State<SharedState>,
    history: State<History>,
    page_id: String,
    widget_id: String,
    landscape: bool,
) {
    mutate(&shared, &history, |config| {
        if let Some(page) = config.pages.iter_mut().find(|page| page.id == page_id) {
            if let Some(widget) = page.widgets_mut(landscape).iter_mut().find(|w| w.id == widget_id)
            {
                widget.icon_data = None;
            }
        }
    });
}

#[tauri::command]
pub async fn backfill_app_icons(shared: State<'_, SharedState>) -> Result<u32, String> {
    let shared = Arc::clone(shared.inner());
    let jobs: Vec<(String, String, bool, String)> = {
        let guard = shared.lock().map_err(|error| error.to_string())?;
        let mut jobs = Vec::new();
        for page in &guard.config.pages {
            for landscape in [true, false] {
                for widget in page.widgets(landscape) {
                    if widget.kind != "app" {
                        continue;
                    }
                    let Some(action) = &widget.action else { continue };
                    if action.kind != "launch" && action.kind != "open_url" {
                        continue;
                    }
                    let Some(target) = action.target.as_deref() else { continue };
                    if target.trim().is_empty() {
                        continue;
                    }
                    let is_web = action.kind == "open_url"
                        && target.trim().to_lowercase().starts_with("http");
                    let needs_icon = match widget.icon_data.as_deref() {
                        None => true,
                        Some(data) => is_web && icon_data_is_small(data),
                    };
                    if !needs_icon {
                        continue;
                    }
                    jobs.push((page.id.clone(), widget.id.clone(), landscape, target.to_string()));
                }
            }
        }
        jobs
    };
    if jobs.is_empty() {
        return Ok(0);
    }
    let icons = tauri::async_runtime::spawn_blocking(move || {
        jobs.into_iter()
            .map(|(page_id, widget_id, landscape, target)| {
                let icon = if target.trim().to_lowercase().starts_with("http") {
                    fetch_url_icon(&target)
                } else {
                    resolve_executable(&target)
                        .and_then(|path| app_launcher::icons::extract_icon(Some(&path), None))
                        .and_then(|data| shrink_icon_data(&data))
                };
                (page_id, widget_id, landscape, icon)
            })
            .collect::<Vec<_>>()
    })
    .await
    .map_err(|error| error.to_string())?;

    let mut changed = 0u32;
    if let Ok(mut guard) = shared.lock() {
        for (page_id, widget_id, landscape, icon) in icons {
            let Some(icon) = icon else { continue };
            let Some(page) = guard.config.pages.iter_mut().find(|page| page.id == page_id) else {
                continue;
            };
            let Some(widget) = page
                .widgets_mut(landscape)
                .iter_mut()
                .find(|widget| widget.id == widget_id)
            else {
                continue;
            };
            widget.icon_data = Some(icon);
            changed += 1;
        }
        if changed > 0 {
            guard.dirty = true;
            guard.pending_send = true;
            guard.revision = guard.revision.wrapping_add(1);
            let _ = config::save(&guard.config);
        }
    }
    Ok(changed)
}

pub(crate) fn resolve_executable(target: &str) -> Option<String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_lowercase();
    if lower.starts_with("shell:")
        || lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.contains("://")
    {
        return None;
    }
    let path = std::path::Path::new(trimmed);
    if path.is_file() {
        return Some(trimmed.to_string());
    }
    if path.components().count() > 1 {
        return None;
    }
    let output = std::process::Command::new("where.exe")
        .arg(trimmed)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

#[tauri::command]
pub fn set_obs_settings(
    shared: State<SharedState>,
    history: State<History>,
    enabled: bool,
    host: String,
    port: u16,
    password: String,
) -> Result<Snapshot, String> {
    {
        let mut guard = shared.lock().map_err(|error| error.to_string())?;
        let kept_password = guard.config.obs.password.clone();
        guard.config.obs = crate::config::ObsConfig {
            enabled,
            host: host.trim().to_string(),
            port: if port == 0 { 4455 } else { port },
            password: if password.trim().is_empty() {
                kept_password
            } else {
                password
            },
        };
        if !enabled {
            guard.obs = crate::obs::ObsStatus::default();
        }
        guard.dirty = true;
        guard.revision = guard.revision.wrapping_add(1);
        let _ = crate::config::save(&guard.config);
    }
    Ok(snapshot(&shared, &history))
}

#[tauri::command]
pub fn obs_refresh(shared: State<SharedState>, history: State<History>) -> Snapshot {
    let cfg = shared
        .lock()
        .map(|guard| guard.config.obs.clone())
        .unwrap_or_default();
    let status = crate::obs::poll(&cfg);
    if let Ok(mut guard) = shared.lock() {
        guard.obs = status;
    }
    snapshot(&shared, &history)
}

fn obs_action(
    shared: &SharedState,
    history: &History,
    request_type: &str,
    data: Option<serde_json::Value>,
) -> Result<Snapshot, String> {
    let cfg = shared
        .lock()
        .map(|guard| guard.config.obs.clone())
        .unwrap_or_default();
    crate::obs::action(&cfg, request_type, data)?;
    let status = crate::obs::poll(&cfg);
    if let Ok(mut guard) = shared.lock() {
        guard.obs = status;
    }
    Ok(snapshot(shared, history))
}

#[tauri::command]
pub fn obs_set_scene(
    shared: State<SharedState>,
    history: State<History>,
    scene: String,
) -> Result<Snapshot, String> {
    obs_action(
        &shared,
        &history,
        "SetCurrentProgramScene",
        Some(serde_json::json!({ "sceneName": scene })),
    )
}

#[tauri::command]
pub fn obs_toggle_stream(
    shared: State<SharedState>,
    history: State<History>,
) -> Result<Snapshot, String> {
    obs_action(&shared, &history, "ToggleStream", None)
}

#[tauri::command]
pub fn obs_toggle_record(
    shared: State<SharedState>,
    history: State<History>,
) -> Result<Snapshot, String> {
    obs_action(&shared, &history, "ToggleRecord", None)
}

#[tauri::command]
pub fn obs_toggle_virtual_cam(
    shared: State<SharedState>,
    history: State<History>,
) -> Result<Snapshot, String> {
    obs_action(&shared, &history, "ToggleVirtualCam", None)
}

#[tauri::command]
pub fn activate_cpu_temp() -> Result<String, String> {
    activate_cpu_temperature()
}

#[cfg(windows)]
fn find_tool(relative: &str) -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let mut dir = exe.parent();
    for _ in 0..8 {
        let current = dir?;
        let candidate = current.join("tools").join(relative);
        if candidate.exists() {
            return Some(candidate);
        }
        dir = current.parent();
    }
    None
}

#[cfg(windows)]
fn activate_cpu_temperature() -> Result<String, String> {
    let dll = find_tool("PawnIO\\PawnIOLib.dll")
        .ok_or_else(|| "El paquete no incluye tools\\PawnIO\\PawnIOLib.dll".to_string())?;
    let driver = find_tool("PawnIO\\driver")
        .ok_or_else(|| "El paquete no incluye tools\\PawnIO\\driver".to_string())?;
    let setup = find_tool("PawnIO\\PawnIO_setup.exe");
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let script_path = std::env::temp_dir().join("deskph_cpu_temp.ps1");
    let script = r#"$ErrorActionPreference = 'Stop'
$exe = '__EXE__'
$dll = '__DLL__'
$driver = '__DRIVER__'
$setup = '__SETUP__'
if (-not (Get-Service -Name 'PawnIO' -ErrorAction SilentlyContinue)) {
  $installed = $false
  $inf = Join-Path $driver 'pawnio.inf'
  if (Test-Path -LiteralPath $inf) {
    $p = Start-Process -FilePath (Join-Path $env:WINDIR 'System32\pnputil.exe') `
      -ArgumentList "/add-driver `"$inf`" /install" -Wait -PassThru -WindowStyle Hidden
    $installed = $p.ExitCode -eq 0 -and $null -ne (Get-Service -Name 'PawnIO' -ErrorAction SilentlyContinue)
  }
  if (-not $installed -and (Test-Path -LiteralPath $setup)) {
    Start-Process -FilePath $setup -Wait
    $installed = $null -ne (Get-Service -Name 'PawnIO' -ErrorAction SilentlyContinue)
  }
  if (-not $installed) { throw 'No se pudo instalar el driver PawnIO' }
  Start-Sleep -Seconds 1
}
Start-Service -Name 'PawnIO' -ErrorAction SilentlyContinue
if (-not (Test-Path -LiteralPath $dll)) { throw 'Falta PawnIOLib.dll en tools\PawnIO' }
Stop-ScheduledTask -TaskName 'DeskPHCPU' -ErrorAction SilentlyContinue
$action = New-ScheduledTaskAction -Execute $exe -Argument '--cpu-helper' -WorkingDirectory (Split-Path -LiteralPath $exe)
$trigger = New-ScheduledTaskTrigger -AtLogOn
$principal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Highest
$settings = New-ScheduledTaskSettingsSet -MultipleInstances IgnoreNew -ExecutionTimeLimit ([TimeSpan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
Register-ScheduledTask -TaskName 'DeskPHCPU' -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Force | Out-Null
Start-ScheduledTask -TaskName 'DeskPHCPU'
"#;
    let quote = |path: &std::path::Path| path.to_string_lossy().replace('\'', "''");
    let script = script
        .replace("__EXE__", &quote(&exe))
        .replace("__DLL__", &quote(&dll))
        .replace("__DRIVER__", &quote(&driver))
        .replace(
            "__SETUP__",
            &setup.as_ref().map(|p| quote(p)).unwrap_or_default(),
        );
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
    Ok("Lector propio iniciado. Windows instalará el driver una sola vez.".into())
}

#[cfg(not(windows))]
fn activate_cpu_temperature() -> Result<String, String> {
    Err("Solo disponible en Windows".into())
}

#[cfg(test)]
mod external_url_tests {
    use super::is_safe_external_url;

    #[test]
    fn accepts_http_and_https_links() {
        assert!(is_safe_external_url("https://ko-fi.com/hovilden"));
        assert!(is_safe_external_url(
            "https://www.paypal.com/paypalme/hovilden?x=1&y=2#top"
        ));
        assert!(is_safe_external_url("http://linktr.ee/hovil"));
    }

    #[test]
    fn rejects_other_schemes_and_shell_characters() {
        assert!(!is_safe_external_url("file:///C:/Windows/System32/calc.exe"));
        assert!(!is_safe_external_url("javascript:alert(1)"));
        assert!(!is_safe_external_url("https://example.com/\" & calc.exe"));
        assert!(!is_safe_external_url("https://example.com/a b"));
        assert!(!is_safe_external_url("https://example.com/a|b"));
        assert!(!is_safe_external_url(""));
    }
}
