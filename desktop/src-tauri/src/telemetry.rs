use base64::Engine;
use serde::Serialize;
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use sysinfo::{Components, Disks, Networks, ProcessesToUpdate, System};

use crate::config::Settings;

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CpuMetrics {
    pub load_percent: i32,
    pub temp_c: Option<f32>,
    pub temp_source: Option<String>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GpuMetrics {
    pub name: String,
    pub temp_c: Option<f32>,
    pub load_percent: Option<i32>,
    pub mem_used_mb: Option<f32>,
    pub mem_total_mb: Option<f32>,
    pub power_w: Option<f32>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MemMetrics {
    pub used_bytes: u64,
    pub total_bytes: u64,
    pub used_percent: i32,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DiskMetrics {
    pub mount: String,
    pub used_bytes: u64,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub used_percent: i32,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SystemMetrics {
    pub cpu: CpuMetrics,
    pub gpu: Option<GpuMetrics>,
    pub mem: MemMetrics,
    pub disk: DiskMetrics,
    pub uptime_seconds: u64,
    pub volume_percent: Option<i32>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub reasoning: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OpenCodeStatus {
    pub ok: bool,
    pub active: bool,
    pub title: Option<String>,
    pub model: Option<String>,
    pub provider: Option<String>,
    pub variant: Option<String>,
    pub tokens: Tokens,
    pub cost: f64,
    pub outcome: Option<String>,
    pub updated: Option<u64>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentInfo {
    pub id: String,
    pub name: String,
    pub ok: bool,
    pub active: bool,
    pub title: Option<String>,
    pub model: Option<String>,
    pub tokens: Tokens,
    pub updated: Option<u64>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MediaStatus {
    pub ok: bool,
    pub active: bool,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub status: Option<String>,
    pub art: Option<String>,
    pub art_hash: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Weather {
    pub ok: bool,
    pub temp_c: Option<f32>,
    pub feels_like_c: Option<f32>,
    pub temp_max_c: Option<f32>,
    pub temp_min_c: Option<f32>,
    pub precip_prob: Option<i32>,
    pub is_day: Option<bool>,
    pub code: Option<i32>,
    pub description: Option<String>,
    pub wind_kph: Option<f32>,
    pub humidity: Option<i32>,
    pub daily: Vec<DailyWeather>,
    pub updated: Option<u64>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DailyWeather {
    pub date: String,
    pub code: i32,
    pub description: String,
    pub temp_max_c: Option<f32>,
    pub temp_min_c: Option<f32>,
    pub precip_prob: Option<i32>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Network {
    pub rx_kbps: f64,
    pub tx_kbps: f64,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,
    pub mem_mb: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Telemetry {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub ts: u64,
    pub system: SystemMetrics,
    pub media: MediaStatus,
    pub opencode: OpenCodeStatus,
    pub agents: Vec<AgentInfo>,
    pub weather: Weather,
    pub network: Network,
    pub processes: Vec<ProcessInfo>,
    pub obs: crate::obs::ObsStatus,
}

impl Telemetry {
    pub fn now(
        system: SystemMetrics,
        media: MediaStatus,
        opencode: OpenCodeStatus,
        agents: Vec<AgentInfo>,
        weather: Weather,
        network: Network,
        processes: Vec<ProcessInfo>,
    ) -> Self {
        Self {
            kind: "telemetry",
            ts: now_ms(),
            system,
            media,
            opencode,
            agents,
            weather,
            network,
            processes,
            obs: crate::obs::ObsStatus::default(),
        }
    }
}

pub struct Collector {
    sys: System,
    components: Components,
    last_temp_check: Instant,
    temp_c: Option<f32>,
    temp_source: Option<String>,
    last_gpu: Instant,
    gpu: Option<GpuMetrics>,
    last_volume: Instant,
    volume_percent: Option<i32>,
    last_media: Instant,
    media: MediaStatus,
    media_art_key: String,
    media_art: Option<String>,
    last_opencode: Instant,
    opencode: OpenCodeStatus,
    last_agents: Instant,
    agents: Vec<AgentInfo>,
    last_weather: Instant,
    weather_key: String,
    weather: Weather,
    art_retries: u8,
    last_network: Instant,
    last_rx: u64,
    last_tx: u64,
    network: Network,
    last_processes: Instant,
    processes: Vec<ProcessInfo>,
    process_icon_cache: HashMap<String, Option<String>>,
    last_disk: Instant,
    disk_snapshot: (String, u64, u64),
}

impl Collector {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        Self {
            sys,
            components: Components::new_with_refreshed_list(),
            last_temp_check: Instant::now() - Duration::from_secs(30),
            temp_c: None,
            temp_source: None,
            last_gpu: Instant::now() - Duration::from_secs(30),
            gpu: None,
            last_volume: Instant::now() - Duration::from_secs(30),
            volume_percent: None,
            last_media: Instant::now() - Duration::from_secs(30),
            media: MediaStatus {
                ok: true,
                active: false,
                ..Default::default()
            },
            media_art_key: String::new(),
            media_art: None,
            last_opencode: Instant::now() - Duration::from_secs(30),
            opencode: OpenCodeStatus::default(),
            last_agents: Instant::now() - Duration::from_secs(30),
            agents: Vec::new(),
            last_weather: Instant::now() - Duration::from_secs(3600),
            weather_key: String::new(),
            weather: Weather::default(),
            art_retries: 0,
            last_network: Instant::now(),
            last_rx: 0,
            last_tx: 0,
            network: Network::default(),
            last_processes: Instant::now() - Duration::from_secs(30),
            processes: Vec::new(),
            process_icon_cache: HashMap::new(),
            last_disk: Instant::now() - Duration::from_secs(30),
            disk_snapshot: ("C:".into(), 0, 0),
        }
    }

    pub fn collect(&mut self, settings: &Settings) -> Telemetry {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();

        if self.last_media.elapsed() >= Duration::from_secs(3) {
            self.last_media = Instant::now();
            let info = crate::windows_media::status();
            let key = format!("{:?}|{:?}|{:?}", info.title, info.artist, info.album);
            if key != self.media_art_key {
                self.media_art_key = key;
                self.art_retries = 0;
                self.media_art = crate::windows_media::thumbnail();
            } else if info.active && self.media_art.is_none() && self.art_retries < 5 {
                // La carátula a veces tarda unos segundos en estar lista.
                self.art_retries += 1;
                self.media_art = crate::windows_media::thumbnail();
            }
            let art_hash = self.media_art.as_ref().map(|art| {
                let mut hasher = Sha1::new();
                hasher.update(art.as_bytes());
                format!("{:x}", hasher.finalize())
            });
            self.media = MediaStatus {
                ok: info.ok,
                active: info.active,
                title: info.title,
                artist: info.artist,
                album: info.album,
                status: info.status,
                art: self.media_art.clone(),
                art_hash,
                error: info.error,
            };
        }

        if self.last_opencode.elapsed() >= Duration::from_secs(5) {
            self.last_opencode = Instant::now();
            self.opencode = fetch_opencode();
        }

        if self.last_agents.elapsed() >= Duration::from_secs(5) {
            self.last_agents = Instant::now();
            self.agents = crate::agents::collect(&self.sys, &self.opencode);
        }

        // Reintenta pronto si falló y recarga al cambiar la ubicación.
        let weather_key = format!("{:.4},{:.4}", settings.weather_lat, settings.weather_lon);
        let weather_every = if self.weather.ok { 600 } else { 30 };
        if weather_key != self.weather_key
            || self.last_weather.elapsed() >= Duration::from_secs(weather_every)
        {
            self.weather_key = weather_key;
            self.last_weather = Instant::now();
            self.weather = fetch_weather(settings);
        }

        if self.last_network.elapsed() >= Duration::from_secs(2) {
            let elapsed = self.last_network.elapsed().as_secs_f64().max(0.001);
            let networks = Networks::new_with_refreshed_list();
            let mut rx = 0u64;
            let mut tx = 0u64;
            for network in networks.values() {
                rx = rx.saturating_add(network.total_received());
                tx = tx.saturating_add(network.total_transmitted());
            }
            if self.last_rx > 0 {
                self.network = Network {
                    rx_kbps: (rx.saturating_sub(self.last_rx) as f64 / 1024.0) / elapsed,
                    tx_kbps: (tx.saturating_sub(self.last_tx) as f64 / 1024.0) / elapsed,
                };
            }
            self.last_rx = rx;
            self.last_tx = tx;
            self.last_network = Instant::now();
        }

        if self.last_processes.elapsed() >= Duration::from_secs(5) {
            self.last_processes = Instant::now();
            self.sys.refresh_processes(ProcessesToUpdate::All, true);
            // sysinfo da % por núcleo (puede pasar de 100); se normaliza como
            // el Administrador de tareas.
            let cpu_count = self.sys.cpus().len().max(1) as f32;
            let mut processes: Vec<(ProcessInfo, Option<String>)> = self
                .sys
                .processes()
                .values()
                .filter(|process| {
                    let name = process.name().to_string_lossy();
                    !name.is_empty()
                        && !name.eq_ignore_ascii_case("System Idle Process")
                        && !name.eq_ignore_ascii_case("Idle")
                })
                .map(|process| {
                    let exe = process
                        .exe()
                        .map(|path| path.to_string_lossy().to_string());
                    (
                        ProcessInfo {
                            pid: process.pid().as_u32(),
                            name: process.name().to_string_lossy().to_string(),
                            cpu: process.cpu_usage() / cpu_count,
                            mem_mb: process.memory() as f32 / 1_048_576.0,
                            icon: None,
                        },
                        exe,
                    )
                })
                .collect();
            processes.sort_by(|(a, _), (b, _)| {
                b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal)
            });
            processes.truncate(10);

            if settings.process_icons {
                let missing: Vec<String> = processes
                    .iter()
                    .filter_map(|(_, exe)| exe.as_ref())
                    .filter(|exe| {
                        !self
                            .process_icon_cache
                            .contains_key(&crate::process_icons::normalize(exe))
                    })
                    .cloned()
                    .collect();
                if !missing.is_empty() {
                    for exe in &missing {
                        self.process_icon_cache
                            .insert(crate::process_icons::normalize(exe), None);
                    }
                    for (path, icon) in crate::process_icons::load(&missing) {
                        self.process_icon_cache
                            .insert(crate::process_icons::normalize(&path), Some(icon));
                    }
                }
                for (info, exe) in &mut processes {
                    info.icon = exe.as_ref().and_then(|exe| {
                        self.process_icon_cache
                            .get(&crate::process_icons::normalize(exe))
                            .cloned()
                            .flatten()
                    });
                }
            }

            self.processes = processes.into_iter().map(|(info, _)| info).collect();
        }

        if self.last_temp_check.elapsed() >= Duration::from_secs(5) {
            self.last_temp_check = Instant::now();
            let (temp, source) = read_cpu_temp(&mut self.components);
            self.temp_c = temp;
            self.temp_source = source;
        }

        if self.last_gpu.elapsed() >= Duration::from_secs(5) {
            self.last_gpu = Instant::now();
            self.gpu = read_gpu();
        }

        if self.last_volume.elapsed() >= Duration::from_secs(3) {
            self.last_volume = Instant::now();
            self.volume_percent = crate::windows_media::volume_percent();
        }

        let total_mem = self.sys.total_memory();
        let used_mem = self.sys.used_memory();
        let mem_percent = if total_mem > 0 {
            ((used_mem as f64 / total_mem as f64) * 100.0).round() as i32
        } else {
            0
        };

        if self.last_disk.elapsed() >= Duration::from_secs(30) {
            self.last_disk = Instant::now();
            let disks = Disks::new_with_refreshed_list();
            let disk = disks
                .iter()
                .find(|disk| {
                    disk.mount_point()
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .starts_with("c:")
                })
                .or_else(|| disks.iter().next());
            self.disk_snapshot = disk
                .map(|disk| {
                    (
                        disk.mount_point().to_string_lossy().to_string(),
                        disk.total_space(),
                        disk.available_space(),
                    )
                })
                .unwrap_or_else(|| ("C:".into(), 0, 0));
        }
        let (mount, total, free) = self.disk_snapshot.clone();
        let used = total.saturating_sub(free);
        let disk_percent = if total > 0 {
            ((used as f64 / total as f64) * 100.0).round() as i32
        } else {
            0
        };

        let system = SystemMetrics {
            cpu: CpuMetrics {
                load_percent: self.sys.global_cpu_usage().round() as i32,
                temp_c: self.temp_c,
                temp_source: self.temp_source.clone(),
            },
            gpu: self.gpu.clone(),
            mem: MemMetrics {
                used_bytes: used_mem,
                total_bytes: total_mem,
                used_percent: mem_percent,
            },
            disk: DiskMetrics {
                mount,
                used_bytes: used,
                total_bytes: total,
                free_bytes: free,
                used_percent: disk_percent,
            },
            uptime_seconds: System::uptime(),
            volume_percent: self.volume_percent,
        };

        Telemetry::now(
            system,
            self.media.clone(),
            self.opencode.clone(),
            self.agents.clone(),
            self.weather.clone(),
            self.network.clone(),
            self.processes.clone(),
        )
    }
}

fn read_gpu() -> Option<GpuMetrics> {
    let mut command = Command::new("nvidia-smi");
    command.args([
        "--query-gpu=name,temperature.gpu,utilization.gpu,memory.used,memory.total,power.draw",
        "--format=csv,noheader,nounits",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let mut parts = line.split(',').map(str::trim);
    let name = parts.next()?.to_string();
    let num = |value: Option<&str>| -> Option<f32> {
        let value = value?;
        if value.eq_ignore_ascii_case("N/A") {
            return None;
        }
        value.parse::<f32>().ok()
    };
    Some(GpuMetrics {
        name,
        temp_c: num(parts.next()),
        load_percent: num(parts.next()).map(|value| value.round() as i32),
        mem_used_mb: num(parts.next()),
        mem_total_mb: num(parts.next()),
        power_w: num(parts.next()),
    })
}

fn read_cpu_temp(components: &mut Components) -> (Option<f32>, Option<String>) {
    components.refresh(false);
    for component in components.iter() {
        let label = component.label();
        if label.to_ascii_lowercase().contains("cpu")
            || label.to_ascii_lowercase().contains("tctl")
            || label.to_ascii_lowercase().contains("package")
        {
            if let Some(temp) = component.temperature() {
                if temp > 10.0 && temp < 115.0 {
                    return (Some(temp), Some("sysinfo".into()));
                }
            }
        }
    }

    if let Some(temp) = crate::cpu_temp::read_helper_temp() {
        return (Some(temp), Some("PawnIO".into()));
    }

    if let Some(temp) = read_lhm() {
        return (Some(temp), Some("LibreHardwareMonitor".into()));
    }

    (None, None)
}

fn read_lhm() -> Option<f32> {
    let response = ureq::get("http://127.0.0.1:8085/data.json")
        .timeout(Duration::from_millis(700))
        .call()
        .ok()?;
    let json: serde_json::Value = response.into_json().ok()?;
    let mut values = Vec::new();
    walk_lhm(&json, &mut values);
    values
        .into_iter()
        .fold(None, |max: Option<f32>, value| Some(max.map_or(value, |m| m.max(value))))
}

fn walk_lhm(value: &serde_json::Value, out: &mut Vec<f32>) {
    let text = value
        .get("Text")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let sensor_text = value
        .get("Value")
        .and_then(|value| value.as_str())
        .unwrap_or_default();
    let sensor_lower = sensor_text.to_ascii_lowercase();
    if (text.contains("cpu") || text.contains("tctl") || text.contains("package"))
        && sensor_lower.contains("°c")
    {
        if let Some(number) = sensor_text
            .split_whitespace()
            .find_map(|part| part.replace(',', ".").parse::<f32>().ok())
        {
            if number > 10.0 && number < 115.0 {
                out.push(number);
            }
        }
    }
    if let Some(children) = value.get("Children").and_then(|value| value.as_array()) {
        for child in children {
            walk_lhm(child, out);
        }
    }
}

fn fetch_weather(settings: &Settings) -> Weather {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,relative_humidity_2m,apparent_temperature,is_day,weather_code,wind_speed_10m&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max&forecast_days=4&timezone=auto",
        settings.weather_lat, settings.weather_lon
    );
    let response = match ureq::get(&url).timeout(Duration::from_secs(6)).call() {
        Ok(response) => response,
        Err(error) => {
            return Weather {
                ok: false,
                error: Some(error.to_string()),
                ..Default::default()
            }
        }
    };
    let json: serde_json::Value = match response.into_json() {
        Ok(json) => json,
        Err(error) => {
            return Weather {
                ok: false,
                error: Some(error.to_string()),
                ..Default::default()
            }
        }
    };
    let current = match json.get("current") {
        Some(current) => current,
        None => {
            return Weather {
                ok: false,
                error: Some("Respuesta de clima inesperada".into()),
                ..Default::default()
            }
        }
    };
    let code = current.get("weather_code").and_then(|value| value.as_i64());
    let daily = json
        .get("daily")
        .map(|daily| {
            let dates = daily.get("time").and_then(|value| value.as_array());
            let codes = daily.get("weather_code").and_then(|value| value.as_array());
            let highs = daily
                .get("temperature_2m_max")
                .and_then(|value| value.as_array());
            let lows = daily
                .get("temperature_2m_min")
                .and_then(|value| value.as_array());
            let precip = daily
                .get("precipitation_probability_max")
                .and_then(|value| value.as_array());
            let count = dates.map(|list| list.len()).unwrap_or(0);
            (0..count)
                .filter_map(|index| {
                    let date = dates?.get(index)?.as_str()?.to_string();
                    let day_code = codes?.get(index)?.as_i64()? as i32;
                    Some(DailyWeather {
                        date,
                        code: day_code,
                        description: weather_description(day_code as i64).to_string(),
                        temp_max_c: highs
                            .and_then(|list| list.get(index))
                            .and_then(|value| value.as_f64())
                            .map(|value| value as f32),
                        temp_min_c: lows
                            .and_then(|list| list.get(index))
                            .and_then(|value| value.as_f64())
                            .map(|value| value as f32),
                        precip_prob: precip
                            .and_then(|list| list.get(index))
                            .and_then(|value| value.as_i64())
                            .map(|value| value as i32),
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let today = daily.first();
    Weather {
        ok: true,
        temp_c: current
            .get("temperature_2m")
            .and_then(|value| value.as_f64())
            .map(|value| value as f32),
        feels_like_c: current
            .get("apparent_temperature")
            .and_then(|value| value.as_f64())
            .map(|value| value as f32),
        temp_max_c: today.and_then(|day| day.temp_max_c),
        temp_min_c: today.and_then(|day| day.temp_min_c),
        precip_prob: today.and_then(|day| day.precip_prob),
        is_day: current
            .get("is_day")
            .and_then(|value| value.as_i64())
            .map(|value| value == 1),
        code: code.map(|value| value as i32),
        description: code.map(|value| weather_description(value).to_string()),
        wind_kph: current
            .get("wind_speed_10m")
            .and_then(|value| value.as_f64())
            .map(|value| value as f32),
        humidity: current
            .get("relative_humidity_2m")
            .and_then(|value| value.as_i64())
            .map(|value| value as i32),
        daily,
        updated: Some(now_ms()),
        error: None,
    }
}

fn weather_description(code: i64) -> &'static str {
    match code {
        0 => "Despejado",
        1 => "Mayormente despejado",
        2 => "Parcialmente nublado",
        3 => "Nublado",
        45 | 48 => "Niebla",
        51 | 53 | 55 | 56 | 57 => "Llovizna",
        61 | 63 | 65 | 66 | 67 => "Lluvia",
        71 | 73 | 75 | 77 => "Nieve",
        80 | 81 | 82 => "Chubascos",
        85 | 86 => "Nevadas",
        95 | 96 | 99 => "Tormenta",
        _ => "Clima",
    }
}

fn fetch_opencode() -> OpenCodeStatus {
    let Some(home) = dirs::home_dir() else {
        return error_opencode("No se encontró el perfil del usuario");
    };
    let service = home.join(".config").join("opencode").join("service.json");
    let password = std::fs::read_to_string(service)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| {
            value
                .get("password")
                .and_then(|value| value.as_str())
                .map(str::to_string)
        });
    let Some(password) = password else {
        return error_opencode("service.json no encontrado");
    };

    let auth = base64::engine::general_purpose::STANDARD.encode(format!("opencode:{password}"));
    let response = match ureq::get("http://127.0.0.1:28894/api/session")
        .set("Authorization", &format!("Basic {auth}"))
        .timeout(Duration::from_millis(2000))
        .call()
    {
        Ok(response) => response,
        Err(error) => return error_opencode(&error.to_string()),
    };
    let json: serde_json::Value = match response.into_json() {
        Ok(json) => json,
        Err(error) => return error_opencode(&error.to_string()),
    };
    let Some(sessions) = json.get("data").and_then(|value| value.as_array()) else {
        return error_opencode("Respuesta inesperada de OpenCode");
    };
    if sessions.is_empty() {
        return OpenCodeStatus {
            ok: true,
            active: false,
            ..Default::default()
        };
    }

    let updated = |session: &serde_json::Value| -> u64 {
        session
            .get("time")
            .and_then(|time| time.get("updated"))
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    };
    let busy = |session: &serde_json::Value| -> bool {
        let time = session.get("time");
        let busy = time
            .and_then(|time| time.get("busy"))
            .and_then(|value| value.as_i64())
            .unwrap_or(0);
        let idle = time
            .and_then(|time| time.get("idle"))
            .and_then(|value| value.as_i64())
            .unwrap_or(0);
        busy > idle
    };

    let mut ordered: Vec<&serde_json::Value> = sessions.iter().collect();
    ordered.sort_by_key(|session| std::cmp::Reverse(updated(session)));
    let active = ordered.iter().copied().find(|session| busy(session));
    let session = active.unwrap_or(ordered[0]);

    let text = |value: Option<&serde_json::Value>| {
        value
            .and_then(|value| value.as_str())
            .map(str::to_string)
    };
    let token = |name: &str| -> u64 {
        session
            .get("tokens")
            .and_then(|tokens| tokens.get(name))
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    };
    let cache = |name: &str| -> u64 {
        session
            .get("tokens")
            .and_then(|tokens| tokens.get("cache"))
            .and_then(|cache| cache.get(name))
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    };

    OpenCodeStatus {
        ok: true,
        active: active.is_some(),
        title: text(session.get("title")),
        model: text(session.get("model").and_then(|model| model.get("id"))),
        provider: text(session.get("model").and_then(|model| model.get("providerID"))),
        variant: text(session.get("model").and_then(|model| model.get("variant"))),
        tokens: Tokens {
            input: token("input"),
            output: token("output"),
            reasoning: token("reasoning"),
            cache_read: cache("read"),
            cache_write: cache("write"),
        },
        cost: session
            .get("cost")
            .and_then(|value| value.as_f64())
            .unwrap_or(0.0),
        outcome: text(session.get("outcome")),
        updated: Some(updated(session)),
        error: None,
    }
}

fn error_opencode(message: &str) -> OpenCodeStatus {
    OpenCodeStatus {
        ok: false,
        error: Some(message.to_string()),
        ..Default::default()
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

/// Reduce la carátula a 240 px y la recodifica en JPEG: pasa de varios MB a
/// unos 15 KB, lo que ahorra USB y memoria en el móvil.
pub fn shrink_art(bytes: &[u8]) -> Option<String> {
    let image = image::load_from_memory(bytes).ok()?;
    let small = image.thumbnail(240, 240).to_rgb8();
    let mut out = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80);
    small.write_with_encoder(encoder).ok()?;
    Some(base64::engine::general_purpose::STANDARD.encode(out))
}

#[cfg(test)]
mod tests {
    use super::shrink_art;
    use base64::Engine;

    #[test]
    fn shrink_art_reduces_big_images() {
        let img = image::RgbImage::from_fn(900, 900, |x, y| {
            image::Rgb([(x % 255) as u8, (y % 255) as u8, 80])
        });
        let mut png = Vec::new();
        img.write_with_encoder(image::codecs::png::PngEncoder::new(&mut png))
            .unwrap();
        let shrunk = shrink_art(&png).expect("debe decodificar");
        let raw = base64::engine::general_purpose::STANDARD
            .decode(shrunk)
            .unwrap();
        assert!(raw.len() < png.len());
        let decoded = image::load_from_memory(&raw).unwrap();
        assert!(decoded.width() <= 240 && decoded.height() <= 240);
    }

    #[test]
    fn shrink_art_rejects_garbage() {
        assert!(shrink_art(b"no es una imagen").is_none());
    }
}
