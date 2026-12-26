use crate::adb::BatteryInfo;
use crate::config::Config;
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
    pub dirty: bool,
    pub pending_send: bool,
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
                Weather::default(),
                Network::default(),
                Vec::new(),
            ),
            connected: false,
            app_connected: false,
            device_connected: false,
            app_status: "Buscando el móvil por USB…".into(),
            battery: None,
            dirty: false,
            pending_send: false,
            revision: 0,
        }
    }
}

pub type SharedState = Arc<Mutex<Shared>>;
