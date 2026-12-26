use crate::adb::Adb;
use crate::config::{public_pages, public_tiles, Config, Page, Settings, Tile};
use crate::state::SharedState;
use crossbeam_channel::Receiver;
use serde::Serialize;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Serialize)]
struct ConfigMessage<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    version: u32,
    settings: &'a Settings,
    pages: Vec<Page>,
    tiles: Vec<Tile>,
}

pub fn spawn(shared: SharedState, config_rx: Receiver<Config>, live_rx: Receiver<f32>) {
    thread::spawn(move || run(shared, config_rx, live_rx));
}

pub fn spawn_collector(shared: SharedState) {
    thread::spawn(move || {
        let mut collector = crate::telemetry::Collector::new();
        loop {
            let settings = shared
                .lock()
                .map(|guard| guard.config.settings.clone())
                .unwrap_or_default();
            let telemetry = collector.collect(&settings);
            if let Ok(mut guard) = shared.lock() {
                let mut telemetry = telemetry;
                telemetry.obs = guard.obs.clone();
                guard.telemetry = telemetry;
            }
            thread::sleep(Duration::from_millis(1000));
        }
    });
}

fn run(shared: SharedState, config_rx: Receiver<Config>, live_rx: Receiver<f32>) {
    let mut last_launch = Instant::now() - Duration::from_secs(30);

    loop {
        let (config, adb_path) = {
            let guard = shared.lock().unwrap();
            (guard.config.clone(), guard.config.adb_path.clone())
        };
        let probe = Adb::new(adb_path.clone());
        let devices = probe.devices();
        let active = config
            .device_serial
            .clone()
            .filter(|serial| !serial.trim().is_empty())
            .or_else(|| {
                devices
                    .iter()
                    .find(|device| device.state == "device")
                    .map(|device| device.serial.clone())
            });
        let adb = Adb::new(adb_path).with_serial(active.clone());
        if let Ok(mut guard) = shared.lock() {
            guard.devices = devices;
            guard.active_serial = active.clone();
        }

        let has_device = adb.has_device();
        if let Ok(mut guard) = shared.lock() {
            guard.device_connected = has_device;
            if !has_device {
                guard.app_connected = false;
                guard.connected = false;
                guard.app_status = match active.as_deref() {
                    Some(serial) if !serial.is_empty() => {
                        format!("Dispositivo {serial} no conectado")
                    }
                    _ => "Móvil sin conexión USB o Wi-Fi".into(),
                };
            }
        }
        if !has_device {
            thread::sleep(Duration::from_secs(2));
            continue;
        }

        if adb.ensure_forward(config.port).is_err() {
            if let Ok(mut guard) = shared.lock() {
                guard.app_status = "No se pudo abrir adb forward".into();
            }
            thread::sleep(Duration::from_secs(2));
            continue;
        }

        let stream = match TcpStream::connect(("127.0.0.1", config.port)) {
            Ok(stream) => stream,
            Err(_) => {
                if last_launch.elapsed() >= Duration::from_secs(12) {
                    let _ = adb.launch_app();
                    last_launch = Instant::now();
                }
                if let Ok(mut guard) = shared.lock() {
                    guard.app_connected = false;
                    guard.connected = false;
                    guard.app_status = "Esperando la app del móvil…".into();
                }
                thread::sleep(Duration::from_secs(2));
                continue;
            }
        };

        let _ = stream.set_nodelay(true);
        let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
        if let Ok(mut guard) = shared.lock() {
            guard.connected = true;
            guard.app_connected = true;
            guard.app_status = "Panel conectado por USB o Wi-Fi".into();
        }
        // If the phone put itself to sleep in clock mode, reconnect wakes it.
        let _ = adb.wake_screen();

        // Prefer the newest queued config over the in-memory one: edits made
        // while disconnected must reach the phone, and stale queued configs
        // must never overwrite a newer one that arrives later.
        let mut current_config = shared.lock().unwrap().config.clone();
        while let Ok(next) = config_rx.try_recv() {
            current_config = next;
        }
        match send_config(&stream, &current_config) {
            Ok(()) => {
                if let Ok(mut guard) = shared.lock() {
                    guard.pending_send = false;
                }
            }
            Err(error) => {
                if let Ok(mut guard) = shared.lock() {
                    guard.app_status = format!("Error enviando config: {error}");
                }
            }
        }

        if let Ok(reader_stream) = stream.try_clone() {
            let reader_shared = Arc::clone(&shared);
            thread::spawn(move || read_loop(reader_stream, reader_shared));
        }

        let mut last_battery = Instant::now() - Duration::from_secs(30);
        let mut last_telemetry = Instant::now() - Duration::from_secs(5);
        let mut sent_art_hash: Option<String> = None;
        'connected: loop {
            // Only send the LAST queued config; sending each one in order
            // would let an older snapshot overwrite a newer change.
            let mut latest: Option<Config> = None;
            while let Ok(next_config) = config_rx.try_recv() {
                latest = Some(next_config);
            }
            if let Some(next_config) = latest {
                if send_config(&stream, &next_config).is_err() {
                    break 'connected;
                }
                if let Ok(mut guard) = shared.lock() {
                    guard.pending_send = false;
                }
            }

            // Cambios de brillo en vivo: mensaje pequeño, sin reenviar toda la
            // configuración. Solo se conserva el último valor del lote.
            let mut live_brightness: Option<f32> = None;
            while let Ok(value) = live_rx.try_recv() {
                live_brightness = Some(value);
            }
            if let Some(value) = live_brightness {
                let text = format!("{{\"type\":\"brightness\",\"value\":{value:.3}}}");
                if write_line(&stream, &text).is_err() {
                    break 'connected;
                }
            }

            let peak = crate::audio_meter::level();
            let audio_text = format!("{{\"type\":\"audio\",\"peak\":{peak:.4}}}");
            if write_line(&stream, &audio_text).is_err() {
                break 'connected;
            }

            if last_telemetry.elapsed() >= Duration::from_secs(1) {
                last_telemetry = Instant::now();
                let telemetry_text = {
                    let guard = shared.lock().unwrap();
                    let mut telemetry = guard.telemetry.clone();
                    if let Some(hash) = telemetry.media.art_hash.clone() {
                        if sent_art_hash.as_deref() == Some(hash.as_str()) {
                            telemetry.media.art = None;
                        } else {
                            sent_art_hash = Some(hash);
                        }
                    } else {
                        sent_art_hash = None;
                    }
                    match serde_json::to_string(&telemetry) {
                        Ok(text) => text,
                        Err(_) => String::from("{}"),
                    }
                };
                if write_line(&stream, &telemetry_text).is_err() {
                    break 'connected;
                }
            }

            if last_battery.elapsed() >= Duration::from_secs(10) {
                last_battery = Instant::now();
                if let Some(battery) = adb.battery() {
                    if let Ok(mut guard) = shared.lock() {
                        guard.battery = Some(battery);
                    }
                }
            }

            thread::sleep(Duration::from_millis(100));
        }

        if let Ok(mut guard) = shared.lock() {
            guard.app_connected = false;
            guard.connected = false;
            guard.app_status = "Panel desconectado; reintentando…".into();
        }
        thread::sleep(Duration::from_secs(2));
    }
}

fn send_config(stream: &TcpStream, config: &Config) -> Result<(), String> {
    let message = ConfigMessage {
        kind: "config",
        version: config.version,
        settings: &config.settings,
        pages: public_pages(config),
        tiles: public_tiles(config),
    };
    let text = serde_json::to_string(&message).map_err(|error| error.to_string())?;
    write_line(stream, &text)
}

fn write_line(stream: &TcpStream, text: &str) -> Result<(), String> {
    let mut stream = stream;
    stream
        .write_all(text.as_bytes())
        .and_then(|_| stream.write_all(b"\n"))
        .map_err(|error| error.to_string())
}

fn read_loop(stream: TcpStream, shared: SharedState) {
    let reader = BufReader::new(stream);
    for line in reader.lines() {
        let Ok(line) = line else { break };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        let kind = value.get("type").and_then(|value| value.as_str()).unwrap_or("");
        match kind {
            "action" => {
                if let Some(id) = value.get("id").and_then(|value| value.as_str()) {
                    let config = shared.lock().unwrap().config.clone();
                    let worker_shared = Arc::clone(&shared);
                    let id = id.to_string();
                    // Actions may take a while (media control, launching apps);
                    // run them off the read loop so messages from the phone
                    // keep flowing.
                    thread::spawn(move || match crate::actions::execute(&id, &config) {
                        Ok(()) => {}
                        Err(error) => {
                            if let Ok(mut guard) = worker_shared.lock() {
                                guard.app_status = format!("No se pudo ejecutar {id}: {error}");
                            }
                            eprintln!("[action] {id}: {error}");
                        }
                    });
                }
            }
            "hello" => {
                let version = value
                    .get("version")
                    .and_then(|value| value.as_str())
                    .unwrap_or("?");
                if let Ok(mut guard) = shared.lock() {
                    guard.app_status = format!("App conectada (v{version})");
                }
            }
            _ => {}
        }
    }
    if let Ok(mut guard) = shared.lock() {
        guard.app_connected = false;
        guard.connected = false;
    }
}
