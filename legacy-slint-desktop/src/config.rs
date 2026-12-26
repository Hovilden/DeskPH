use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    pub port: u16,
    pub config_port: u16,
    pub adb_path: Option<String>,
    pub settings: Settings,
    pub pages: Vec<Page>,
    pub tiles: Vec<Tile>,
    pub window: Option<WindowState>,
    /// PC-only: start with the window hidden in the tray. Not sent to the phone.
    pub start_minimized: bool,
}

impl Default for Config {
    fn default() -> Self {
        let mut config = Self {
            version: 2,
            port: 8765,
            config_port: 8766,
            adb_path: None,
            settings: Settings::default(),
            pages: Vec::new(),
            tiles: legacy_tiles(),
            window: None,
            start_minimized: false,
        };
        config.pages = default_pages();
        config
    }
}

/// Window geometry saved between sessions so the editor reopens where the
/// user left it.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct WindowState {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub maximized: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub accent: String,
    pub background: String,
    pub opacity: f32,
    pub font_scale: f32,
    pub orientation: String,
    pub weather_name: String,
    pub weather_lat: f64,
    pub weather_lon: f64,
    pub background_image: Option<String>,
    /// Minutos sin tocar el móvil antes de atenuar la pantalla (0 = nunca).
    pub dim_minutes: u32,
    /// Extraer y enviar los iconos de los procesos al móvil.
    pub process_icons: bool,
    /// Animaciones de cambio de página en el móvil y el editor.
    pub animations: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            accent: "#E53955".into(),
            background: "bg".into(),
            opacity: 0.9,
            font_scale: 1.0,
            orientation: "landscape".into(),
            weather_name: "Córdoba".into(),
            weather_lat: -31.4167,
            weather_lon: -64.1833,
            background_image: None,
            dim_minutes: 3,
            process_icons: true,
            animations: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    pub id: String,
    pub name: String,
    pub portrait: Vec<Widget>,
    pub landscape: Vec<Widget>,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            id: "page".into(),
            name: "Página".into(),
            portrait: Vec::new(),
            landscape: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Widget {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub label: String,
    pub icon: Option<String>,
    pub metric: Option<String>,
    pub color: Option<String>,
    pub action: Option<Action>,
    pub options: Value,
}

impl Default for Widget {
    fn default() -> Self {
        Self {
            id: "widget".into(),
            kind: "stat".into(),
            x: 0,
            y: 0,
            w: 2,
            h: 1,
            label: "Widget".into(),
            icon: None,
            metric: None,
            color: None,
            action: None,
            options: Value::Null,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tile {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub label: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default = "default_span")]
    pub span: u8,
    #[serde(default = "default_visible")]
    pub visible: bool,
    #[serde(default)]
    pub action: Option<Action>,
}

fn default_span() -> u8 {
    1
}

fn default_visible() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Action {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub media: Option<String>,
    #[serde(default)]
    pub system: Option<String>,
}

pub fn config_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let project = dir
                .join("..")
                .join("..")
                .join("..")
                .join("pc-agent")
                .join("config.json");
            if project.exists() {
                return project;
            }
        }
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("HuaweiStreamDeck")
        .join("studio.json")
}

pub fn load() -> Config {
    let path = config_path();
    if let Some(config) = load_file(&path, true) {
        return config;
    }
    let backup = path.with_extension("json.bak");
    if let Some(config) = load_file(&backup, false) {
        if let Ok(text) = serde_json::to_string_pretty(&config) {
            let _ = std::fs::write(&path, text);
        }
        return config;
    }
    Config::default()
}

fn load_file(path: &Path, persist: bool) -> Option<Config> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut config = serde_json::from_str::<Config>(&text).ok()?;
    let needs_save = !text.contains("\"pages\"") || config.pages.is_empty();
    if needs_save {
        config.pages.clear();
    }
    migrate(&mut config);
    let changed = sanitize(&mut config);
    if persist && (needs_save || changed) {
        let _ = save(&config);
    }
    Some(config)
}

pub fn save(config: &Config) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    if path.exists() {
        let _ = std::fs::copy(&path, path.with_extension("json.bak"));
    }
    let text = serde_json::to_string_pretty(config).map_err(|error| error.to_string())?;
    std::fs::write(&path, text).map_err(|error| error.to_string())
}

fn sanitize(config: &mut Config) -> bool {
    let mut changed = false;
    let mut page_ids = HashSet::new();
    for (page_index, page) in config.pages.iter_mut().enumerate() {
        if page.id.trim().is_empty() || !page_ids.insert(page.id.clone()) {
            page.id = format!("page_{page_index}");
            page_ids.insert(page.id.clone());
            changed = true;
        }
        if page.name.trim().is_empty() {
            page.name = "Página".into();
            changed = true;
        }
        changed |= sanitize_widgets(&page.id, &mut page.landscape, 6, 4);
        changed |= sanitize_widgets(&page.id, &mut page.portrait, 4, 6);
    }
    config.settings.opacity = config.settings.opacity.clamp(0.3, 1.0);
    config.settings.font_scale = config.settings.font_scale.clamp(0.7, 2.0);
    config.settings.dim_minutes = config.settings.dim_minutes.min(60);
    if let Some(window) = &config.window {
        if window.width < 400 || window.height < 300 || window.width > 20000 || window.height > 20000 {
            config.window = None;
            changed = true;
        }
    }
    changed
}

fn sanitize_widgets(page_id: &str, widgets: &mut [Widget], columns: i32, rows: i32) -> bool {
    let mut changed = false;
    let mut ids = HashSet::new();
    for (index, widget) in widgets.iter_mut().enumerate() {
        if widget.id.trim().is_empty() || !ids.insert(widget.id.clone()) {
            widget.id = format!("{page_id}_w{index}");
            ids.insert(widget.id.clone());
            changed = true;
        }
        if widget.kind.trim().is_empty() {
            widget.kind = "stat".into();
            changed = true;
        }
        if widget.label.trim().is_empty() {
            widget.label = "Widget".into();
            changed = true;
        }
        let w = widget.w.clamp(1, columns);
        let h = widget.h.clamp(1, rows);
        let x = widget.x.clamp(0, (columns - w).max(0));
        let y = widget.y.clamp(0, (rows - h).max(0));
        if (w, h, x, y) != (widget.w, widget.h, widget.x, widget.y) {
            widget.w = w;
            widget.h = h;
            widget.x = x;
            widget.y = y;
            changed = true;
        }
    }
    changed
}

fn migrate(config: &mut Config) {
    config.version = 2;
    if !config.pages.is_empty() {
        return;
    }

    let mut pages = default_pages();
    let app_tiles: Vec<&Tile> = config.tiles.iter().filter(|tile| tile.kind == "app").collect();
    if !app_tiles.is_empty() {
        if let Some(apps) = pages.iter_mut().find(|page| page.id == "apps") {
            for (index, tile) in app_tiles.iter().take(4).enumerate() {
                for widget in apps.portrait.iter_mut().chain(apps.landscape.iter_mut()) {
                    let label = format!("App {}", index + 1);
                    if widget.id == format!("app{}", index + 1) || widget.label == label {
                        widget.id = tile.id.clone();
                        widget.label = tile.label.clone();
                        widget.icon = tile.icon.clone();
                        widget.action = tile.action.clone();
                    }
                }
            }
        }
    }
    config.pages = pages;
}

fn default_pages() -> Vec<Page> {
    vec![
        Page {
            id: "home".into(),
            name: "Inicio".into(),
            portrait: vec![
                widget("clock", "clock", 0, 0, 2, 1, "Reloj", Some("H"), None),
                widget("weather", "stat", 2, 0, 2, 1, "Clima", Some("W"), Some("weather.temp")),
                widget("opencode", "opencode", 0, 1, 4, 2, "OpenCode", Some("OC"), None),
                widget("media", "media", 0, 3, 4, 2, "Música", Some("M"), None),
                widget("system", "system", 0, 5, 2, 1, "Sistema", Some("S"), None),
                widget("controls", "controls", 2, 5, 2, 1, "Controles", Some("C"), None),
            ],
            landscape: vec![
                widget("clock", "clock", 0, 0, 2, 1, "Reloj", Some("H"), None),
                widget("weather", "stat", 2, 0, 2, 1, "Clima", Some("W"), Some("weather.temp")),
                widget("uptime", "stat", 4, 0, 2, 1, "Uptime", Some("U"), Some("uptime")),
                widget("opencode", "opencode", 0, 1, 3, 2, "OpenCode", Some("OC"), None),
                widget("media", "media", 3, 1, 3, 2, "Música", Some("M"), None),
                widget("system", "system", 0, 3, 2, 1, "Sistema", Some("S"), None),
                widget("controls", "controls", 2, 3, 2, 1, "Controles", Some("C"), None),
                widget("ram", "stat", 4, 3, 1, 1, "RAM", Some("R"), Some("mem.used")),
                widget("net", "stat", 5, 3, 1, 1, "Red", Some("N"), Some("network.rx")),
            ],
        },
        Page {
            id: "system".into(),
            name: "Sistema".into(),
            portrait: vec![
                widget("cpu_chart", "chart", 0, 0, 4, 2, "CPU", Some("C"), Some("cpu.load")),
                widget("gpu_chart", "chart", 0, 2, 4, 2, "GPU", Some("G"), Some("gpu.load")),
                widget("cpu", "stat", 0, 4, 1, 1, "CPU", Some("C"), Some("cpu.load")),
                widget("gpu", "stat", 1, 4, 1, 1, "GPU", Some("G"), Some("gpu.load")),
                widget("ram", "stat", 2, 4, 1, 1, "RAM", Some("R"), Some("mem.used")),
                widget("disk", "stat", 3, 4, 1, 1, "Disco", Some("D"), Some("disk.used")),
                widget("processes", "processes", 0, 5, 4, 1, "Procesos", Some("P"), None),
            ],
            landscape: vec![
                widget("cpu_chart", "chart", 0, 0, 3, 2, "CPU", Some("C"), Some("cpu.load")),
                widget("gpu_chart", "chart", 3, 0, 3, 2, "GPU", Some("G"), Some("gpu.load")),
                widget("cpu", "stat", 0, 2, 1, 1, "CPU", Some("C"), Some("cpu.load")),
                widget("gpu", "stat", 1, 2, 1, 1, "GPU", Some("G"), Some("gpu.load")),
                widget("ram", "stat", 2, 2, 1, 1, "RAM", Some("R"), Some("mem.used")),
                widget("disk", "stat", 3, 2, 1, 1, "Disco", Some("D"), Some("disk.used")),
                widget("temp", "stat", 4, 2, 1, 1, "Temp", Some("T"), Some("cpu.temp")),
                widget("net", "stat", 5, 2, 1, 1, "Red", Some("N"), Some("network.rx")),
                widget("processes", "processes", 0, 3, 6, 1, "Procesos", Some("P"), None),
            ],
        },
        Page {
            id: "media".into(),
            name: "Música".into(),
            portrait: vec![
                widget("media", "media", 0, 0, 4, 3, "Música", Some("M"), None),
                widget("controls", "controls", 0, 3, 4, 2, "Controles", Some("C"), None),
                action_widget("spotify", "app", 0, 5, 2, 1, "Spotify", "S", open_url("spotify:")),
                action_widget("youtube", "app", 2, 5, 2, 1, "YouTube", "Y", open_url("https://www.youtube.com")),
            ],
            landscape: vec![
                widget("media", "media", 0, 0, 4, 3, "Música", Some("M"), None),
                widget("controls", "controls", 4, 0, 2, 3, "Controles", Some("C"), None),
                action_widget("spotify", "app", 0, 3, 2, 1, "Spotify", "S", open_url("spotify:")),
                action_widget("youtube", "app", 2, 3, 2, 1, "YouTube", "Y", open_url("https://www.youtube.com")),
                widget("volume", "stat", 4, 3, 2, 1, "Volumen", Some("V"), Some("media.volume")),
            ],
        },
        Page {
            id: "apps".into(),
            name: "Apps".into(),
            portrait: vec![
                action_widget("app1", "app", 0, 0, 2, 1, "Explorador", "E", launch("explorer.exe")),
                action_widget("app2", "app", 2, 0, 2, 1, "Navegador", "N", open_url("https://www.google.com")),
                action_widget("app3", "app", 0, 1, 2, 1, "Terminal", "T", launch("cmd.exe")),
                action_widget("app4", "app", 2, 1, 2, 1, "Calculadora", "=", launch("calc.exe")),
                widget("notes", "notes", 0, 2, 4, 4, "Notas", Some("N"), None),
            ],
            landscape: vec![
                action_widget("app1", "app", 0, 0, 1, 1, "Explorador", "E", launch("explorer.exe")),
                action_widget("app2", "app", 1, 0, 1, 1, "Navegador", "N", open_url("https://www.google.com")),
                action_widget("app3", "app", 2, 0, 1, 1, "Terminal", "T", launch("cmd.exe")),
                action_widget("app4", "app", 3, 0, 1, 1, "Calculadora", "=", launch("calc.exe")),
                widget("notes", "notes", 0, 1, 6, 3, "Notas", Some("N"), None),
            ],
        },
        Page {
            id: "opencode".into(),
            name: "OpenCode".into(),
            portrait: vec![
                widget("opencode", "opencode", 0, 0, 4, 3, "OpenCode", Some("OC"), None),
                widget("input", "stat", 0, 3, 2, 1, "Tokens IN", Some("I"), Some("opencode.tokens_input")),
                widget("output", "stat", 2, 3, 2, 1, "Tokens OUT", Some("O"), Some("opencode.tokens_output")),
                widget("cache", "stat", 0, 4, 2, 1, "Cache", Some("K"), Some("opencode.cache")),
                widget("model", "stat", 2, 4, 2, 1, "Modelo", Some("M"), Some("opencode.model")),
            ],
            landscape: vec![
                widget("opencode", "opencode", 0, 0, 6, 3, "OpenCode", Some("OC"), None),
                widget("input", "stat", 0, 3, 2, 1, "Tokens IN", Some("I"), Some("opencode.tokens_input")),
                widget("output", "stat", 2, 3, 2, 1, "Tokens OUT", Some("O"), Some("opencode.tokens_output")),
                widget("cache", "stat", 4, 3, 1, 1, "Cache", Some("K"), Some("opencode.cache")),
                widget("model", "stat", 5, 3, 1, 1, "Modelo", Some("M"), Some("opencode.model")),
            ],
        },
    ]
}

fn legacy_tiles() -> Vec<Tile> {
    vec![
        Tile {
            id: "opencode".into(),
            kind: "opencode".into(),
            label: "OpenCode".into(),
            icon: Some("OC".into()),
            span: 2,
            visible: true,
            action: None,
        },
        Tile {
            id: "media".into(),
            kind: "media".into(),
            label: "Música".into(),
            icon: Some("M".into()),
            span: 2,
            visible: true,
            action: None,
        },
        Tile {
            id: "system".into(),
            kind: "system".into(),
            label: "Sistema".into(),
            icon: Some("S".into()),
            span: 1,
            visible: true,
            action: None,
        },
        Tile {
            id: "controls".into(),
            kind: "controls".into(),
            label: "Controles".into(),
            icon: Some("C".into()),
            span: 1,
            visible: true,
            action: None,
        },
    ]
}

fn open_url(target: &str) -> Action {
    Action {
        kind: "open_url".into(),
        target: Some(target.into()),
        ..Default::default()
    }
}

fn launch(target: &str) -> Action {
    Action {
        kind: "launch".into(),
        target: Some(target.into()),
        ..Default::default()
    }
}

#[allow(clippy::too_many_arguments)]
fn action_widget(
    id: &str,
    kind: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    icon: &str,
    action: Action,
) -> Widget {
    let mut item = widget(id, kind, x, y, w, h, label, Some(icon), None);
    item.action = Some(action);
    item
}

#[allow(clippy::too_many_arguments)]
fn widget(
    id: &str,
    kind: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    icon: Option<&str>,
    metric: Option<&str>,
) -> Widget {
    Widget {
        id: id.into(),
        kind: kind.into(),
        x,
        y,
        w,
        h,
        label: label.into(),
        icon: icon.map(str::to_string),
        metric: metric.map(str::to_string),
        color: None,
        action: None,
        options: Value::Null,
    }
}

impl Page {
    pub fn new(id: &str, name: &str) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            portrait: Vec::new(),
            landscape: Vec::new(),
        }
    }

    pub fn widgets(&self, landscape: bool) -> &[Widget] {
        if landscape {
            &self.landscape
        } else {
            &self.portrait
        }
    }

    pub fn widgets_mut(&mut self, landscape: bool) -> &mut Vec<Widget> {
        if landscape {
            &mut self.landscape
        } else {
            &mut self.portrait
        }
    }
}

/// Al móvil solo se le dice *que* el widget tiene acción, nunca qué comando ejecuta.
fn public_action(action: &Option<Action>) -> Option<Action> {
    action.as_ref().map(|action| Action {
        kind: action.kind.clone(),
        ..Default::default()
    })
}

pub fn public_pages(config: &Config) -> Vec<Page> {
    config
        .pages
        .iter()
        .map(|page| Page {
            id: page.id.clone(),
            name: page.name.clone(),
            portrait: page
                .portrait
                .iter()
                .map(|widget| Widget {
                    action: public_action(&widget.action),
                    ..widget.clone()
                })
                .collect(),
            landscape: page
                .landscape
                .iter()
                .map(|widget| Widget {
                    action: public_action(&widget.action),
                    ..widget.clone()
                })
                .collect(),
        })
        .collect()
}

pub fn public_tiles(config: &Config) -> Vec<Tile> {
    config
        .tiles
        .iter()
        .map(|tile| Tile {
            action: public_action(&tile.action),
            ..tile.clone()
        })
        .collect()
}
