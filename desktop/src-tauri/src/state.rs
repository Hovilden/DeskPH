use crate::adb::{BatteryInfo, DeviceInfo};
use crate::config::Config;
use crate::obs::ObsStatus;
use crate::telemetry::{
    MediaStatus, Network, OpenCodeStatus, SystemMetrics, Telemetry, Weather,
};
use std::sync::{Arc, Mutex};

pub struct Shared {
    pub config: Config,
    pub telemetry: Telemetry,
    pub connected: bool,
    pub app_connected: bool,
    pub device_connected: bool,
    pub app_status: String,
    pub battery: Option<BatteryInfo>,
    /// Dispositivos ADB detectados y cuál está activo.
    pub devices: Vec<DeviceInfo>,
    pub active_serial: Option<String>,
    pub dirty: bool,
    pub pending_send: bool,
    /// Cached autostart state (queried once and updated by the command).
    pub autostart: bool,
    /// Estado de la conexión OBS WebSocket.
    pub obs: ObsStatus,
    /// Bumped on every in-memory config mutation. The autosave uses it to
    /// detect edits that happened while the config was being written to disk,
    /// so an edit made during a save is never lost.
    pub revision: u64,
}

impl Shared {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            telemetry: Telemetry::now(
                SystemMetrics::default(),
                MediaStatus::default(),
                OpenCodeStatus::default(),
                Vec::new(),
                Weather::default(),
                Network::default(),
                Vec::new(),
            ),
            connected: false,
            app_connected: false,
            device_connected: false,
            app_status: "Buscando el móvil por USB…".into(),
            battery: None,
            devices: Vec::new(),
            active_serial: None,
            dirty: false,
            pending_send: false,
            autostart: false,
            obs: ObsStatus::default(),
            revision: 0,
        }
    }
}

pub type SharedState = Arc<Mutex<Shared>>;
