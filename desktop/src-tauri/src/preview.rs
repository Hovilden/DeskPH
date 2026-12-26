// Valores y utilidades compartidas por los comandos del editor.web
use crate::config::{Action, Page, Settings, Widget};
use crate::telemetry::Telemetry;
use std::sync::atomic::{AtomicU64, Ordering};


pub fn grid_size(settings: &Settings, landscape: bool) -> (i32, i32) {
    if landscape {
        (
            settings.grid_landscape_columns.max(1),
            settings.grid_landscape_rows.max(1),
        )
    } else {
        (
            settings.grid_portrait_columns.max(1),
            settings.grid_portrait_rows.max(1),
        )
    }
}


#[allow(dead_code)]
pub fn canvas_size(landscape: bool) -> (f32, f32) {
    if landscape {
        (900.0, 506.0)
    } else {
        (360.0, 540.0)
    }
}


pub fn widget_template(kind: &str) -> (&'static str, &'static str, &'static str, Option<&'static str>, i32, i32, Option<&'static str>) {
    match kind {
        "clock" => ("clock", "Reloj", "H", None, 2, 1, None),
        "cpu" => ("stat", "CPU", "C", Some("cpu.load"), 1, 1, None),
        "gpu" => ("stat", "GPU", "G", Some("gpu.load"), 1, 1, None),
        "ram" => ("stat", "RAM", "R", Some("mem.used"), 1, 1, None),
        "disk" => ("stat", "Disco", "D", Some("disk.used"), 1, 1, None),
        "weather" => ("weather", "Clima", "W", None, 3, 2, None),
        "calendar" => ("calendar", "Calendario", "C", None, 4, 4, None),
        "image" => ("image", "Imagen", "I", None, 2, 2, None),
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
        "sound" => ("sound", "Sonido", "S", None, 3, 2, None),
        "opencode" => ("opencode", "Agentes de programación", "OC", None, 3, 2, None),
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
        "obs_scene" => ("obs_scene", "Escena", "O", None, 2, 1, None),
        "obs_stream" => ("obs_stream", "Transmisión", "S", None, 2, 1, None),
        "obs_record" => ("obs_record", "Grabación", "R", None, 2, 1, None),
        "obs_audio" => ("obs_audio", "Fuente de audio", "A", None, 2, 1, None),
        "obs_source" => ("obs_source", "Fuentes", "F", None, 2, 1, None),
        "obs_vcam" => ("obs_vcam", "Cámara OBS", "V", None, 2, 1, None),
        "text" => ("text", "Texto", "T", None, 2, 1, Some("Texto")),
        _ => ("stat", "Dato", "?", None, 1, 1, None),
    }
}

/// Opciones por defecto para widgets que guardan un objeto de configuración.
pub fn default_options(kind: &str) -> serde_json::Value {
    match kind {
        "sound" => serde_json::json!({
            "style": "bars",
            "colorMode": "gradient",
            "barCount": 32,
            "sensitivity": 100,
            "smoothing": 55
        }),
        _ => serde_json::Value::Null,
    }
}


pub fn free_slot(page: &Page, settings: &Settings, landscape: bool, w: i32, h: i32) -> Option<(i32, i32)> {
    let (columns, rows) = grid_size(settings, landscape);
    let w = w.clamp(1, columns);
    let h = h.clamp(1, rows);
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

/// Busca el mayor hueco que quepa y devuelve tamaño y posición. Si el widget
/// preferido no cabe, se reduce; nunca se crea una página nueva.
pub fn free_slot_fit(
    page: &Page,
    settings: &Settings,
    landscape: bool,
    max_w: i32,
    max_h: i32,
) -> Option<(i32, i32, i32, i32)> {
    let (columns, rows) = grid_size(settings, landscape);
    let max_w = max_w.clamp(1, columns);
    let max_h = max_h.clamp(1, rows);
    for area in (1..=max_w * max_h).rev() {
        for w in (1..=max_w).rev() {
            if area % w != 0 {
                continue;
            }
            let h = area / w;
            if h < 1 || h > max_h {
                continue;
            }
            if let Some((x, y)) = free_slot(page, settings, landscape, w, h) {
                return Some((x, y, w, h));
            }
        }
    }
    None
}


pub fn split_args(value: &str) -> Vec<String> {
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


pub fn join_args(args: &[String]) -> String {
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


pub fn build_action(kind: &str, target: &str, args: Vec<String>) -> Action {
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


pub fn next_id(prefix: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    format!(
        "{prefix}_{}_{}",
        crate::telemetry::now_ms(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}


pub fn value_for(widget: &Widget, telemetry: &Telemetry, battery_level: Option<i32>) -> (String, String) {
    match widget.kind.as_str() {
        "clock" => {
            let now = chrono::Local::now();
            (
                now.format("%H:%M").to_string(),
                now.format("%d/%m/%Y").to_string(),
            )
        }
        "weather" => {
            let weather = &telemetry.weather;
            if !weather.ok {
                return ("—".into(), weather.error.clone().unwrap_or_else(|| "Clima no disponible".into()));
            }
            let temp = weather
                .temp_c
                .map(|value| format!("{value:.0}°"))
                .unwrap_or_else(|| "—".into());
            let mut parts = Vec::new();
            if let Some(max) = weather.temp_max_c {
                parts.push(format!("↑{max:.0}°"));
            }
            if let Some(min) = weather.temp_min_c {
                parts.push(format!("↓{min:.0}°"));
            }
            if let Some(feels) = weather.feels_like_c {
                parts.push(format!("ST {feels:.0}°"));
            }
            let detail = if parts.is_empty() {
                weather.description.clone().unwrap_or_default()
            } else {
                format!(
                    "{} · {}",
                    weather.description.clone().unwrap_or_default(),
                    parts.join(" · ")
                )
            };
            (temp, detail)
        }
        "calendar" => {
            let now = chrono::Local::now();
            (
                now.format("%d").to_string(),
                now.format("%m/%Y").to_string(),
            )
        }
        "image" => (String::new(), String::new()),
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
            let requested = options_text(&widget.options).trim().to_lowercase();
            let provider = if requested.is_empty() { "opencode".to_string() } else { requested };
            let agent = telemetry
                .agents
                .iter()
                .find(|agent| agent.id == provider)
                .or_else(|| telemetry.agents.iter().find(|agent| agent.id == "opencode"))
                .cloned()
                .unwrap_or_default();
            if !agent.ok {
                return (
                    format!("{} no disponible", agent.name),
                    agent.error.clone().unwrap_or_default(),
                );
            }
            let title = agent
                .title
                .clone()
                .unwrap_or_else(|| "Sin sesión activa".into());
            let model = agent.model.clone().unwrap_or_else(|| "—".into());
            let detail = format!(
                "{} · IN {} · OUT {} · CACHE {}",
                model,
                compact(agent.tokens.input),
                compact(agent.tokens.output),
                compact(agent.tokens.cache_read)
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
            (String::new(), target)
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


pub fn stat_value(metric: &str, telemetry: &Telemetry, battery_level: Option<i32>) -> (String, String) {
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
        "opencode.model" => {
            let model = match (
                telemetry.opencode.model.as_deref(),
                telemetry.opencode.variant.as_deref(),
            ) {
                (Some(model), Some(variant)) if !variant.is_empty() => {
                    format!("{model} · {variant}")
                }
                (Some(model), _) => model.to_string(),
                _ => "—".into(),
            };
            (
                model,
                telemetry
                    .opencode
                    .provider
                    .clone()
                    .unwrap_or_else(|| "OpenCode".into()),
            )
        }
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


pub fn format_speed(kbps: f64) -> String {
    if kbps >= 1024.0 {
        format!("{:.1} MB/s", kbps / 1024.0)
    } else {
        format!("{kbps:.0} KB/s")
    }
}


pub fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    if days > 0 {
        format!("{days}d {hours}h")
    } else {
        format!("{hours}h {}m", (seconds % 3_600) / 60)
    }
}


pub fn compact(value: u64) -> String {
    if value < 1_000 {
        value.to_string()
    } else if value < 1_000_000 {
        format!("{:.1}k", value as f64 / 1_000.0)
    } else {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    }
}


pub fn action_fields(widget: &Widget) -> (String, String, String) {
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


pub fn options_text(value: &serde_json::Value) -> String {
    if let Some(text) = value.as_str() {
        return text.to_string();
    }
    value
        .get("text")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_string()
}


pub fn checklist_items(value: &serde_json::Value) -> Vec<String> {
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


pub fn pomodoro_durations(value: &serde_json::Value) -> (u32, u32) {
    let text = options_text(value);
    let mut parts = text
        .split(|character| character == '|' || character == '/' || character == ',')
        .map(|part| part.trim().parse::<u32>().ok());
    let work = parts.next().flatten().unwrap_or(25).clamp(1, 180);
    let rest = parts.next().flatten().unwrap_or(5).clamp(1, 60);
    (work, rest)
}
