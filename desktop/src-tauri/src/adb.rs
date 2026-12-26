use serde::Serialize;
use std::process::Command;

#[derive(Clone, Debug, Default)]
pub struct BatteryInfo {
    pub level: Option<i32>,
    #[allow(dead_code)]
    pub temperature_c: Option<f32>,
    pub charging: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub serial: String,
    pub state: String,
    pub model: String,
    pub product: String,
    pub device: String,
}

pub struct Adb {
    path: String,
    serial: Option<String>,
}

impl Adb {
    pub fn new(path: Option<String>) -> Self {
        Self {
            path: path.filter(|value| !value.trim().is_empty()).unwrap_or_else(|| "adb".into()),
            serial: None,
        }
    }

    pub fn with_serial(mut self, serial: Option<String>) -> Self {
        self.serial = serial.filter(|value| !value.trim().is_empty());
        self
    }

    fn command(&self) -> Command {
        let mut command = Command::new(&self.path);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        command
    }

    fn run_raw(&self, args: &[&str]) -> Result<String, String> {
        let output = self
            .command()
            .args(args)
            .output()
            .map_err(|error| error.to_string())?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    fn run(&self, args: &[&str]) -> Result<String, String> {
        match &self.serial {
            Some(serial) => {
                let mut full = Vec::with_capacity(args.len() + 2);
                full.push("-s");
                full.push(serial.as_str());
                full.extend_from_slice(args);
                self.run_raw(&full)
            }
            None => self.run_raw(args),
        }
    }

    pub fn devices(&self) -> Vec<DeviceInfo> {
        let Ok(output) = self.run_raw(&["devices", "-l"]) else {
            return Vec::new();
        };
        output
            .lines()
            .skip(1)
            .filter_map(|line| {
                let line = line.trim();
                if line.is_empty() {
                    return None;
                }
                let mut parts = line.split_whitespace();
                let serial = parts.next()?.to_string();
                let state = parts.next().unwrap_or("unknown").to_string();
                let mut info = DeviceInfo {
                    serial,
                    state,
                    ..Default::default()
                };
                for part in parts {
                    if let Some((key, value)) = part.split_once(':') {
                        match key {
                            "model" => info.model = value.replace('_', " "),
                            "product" => info.product = value.to_string(),
                            "device" => info.device = value.to_string(),
                            _ => {}
                        }
                    }
                }
                Some(info)
            })
            .collect()
    }

    #[allow(dead_code)]
    pub fn first_device(&self) -> Option<String> {
        self.devices()
            .into_iter()
            .find(|device| device.state == "device")
            .map(|device| device.serial)
    }

    pub fn has_device(&self) -> bool {
        self.devices().into_iter().any(|device| {
            device.state == "device"
                && self
                    .serial
                    .as_deref()
                    .map(|serial| serial == device.serial)
                    .unwrap_or(true)
        })
    }

    pub fn ensure_forward(&self, port: u16) -> Result<(), String> {
        let spec = format!("tcp:{port}");
        if self.run(&["forward", &spec, &spec]).is_ok() {
            return Ok(());
        }
        let _ = self.run(&["forward", "--remove", &spec]);
        self.run(&["forward", &spec, &spec]).map(|_| ())
    }

    pub fn launch_app(&self) -> Result<(), String> {
        self.run(&[
            "shell",
            "am",
            "start",
            "-n",
            "com.lolmy.streamdeck/.MainActivity",
        ])
        .map(|_| ())
    }

    /// Turns the phone screen off (KEYCODE_SLEEP, API 20+).
    pub fn sleep_screen(&self) -> Result<(), String> {
        self.run(&["shell", "input", "keyevent", "223"]).map(|_| ())
    }

    /// Wakes the phone screen (KEYCODE_WAKEUP, API 20+).
    pub fn wake_screen(&self) -> Result<(), String> {
        self.run(&["shell", "input", "keyevent", "224"]).map(|_| ())
    }

    pub fn battery(&self) -> Option<BatteryInfo> {
        let output = self.run(&["shell", "dumpsys", "battery"]).ok()?;
        let read = |key: &str| -> Option<&str> {
            output
                .lines()
                .find_map(|line| line.trim().strip_prefix(&format!("{key}:")))
                .map(str::trim)
        };
        let level = read("level").and_then(|value| value.parse::<i32>().ok());
        let temperature = read("temperature")
            .and_then(|value| value.parse::<f32>().ok())
            .map(|value| value / 10.0);
        let status = read("status").and_then(|value| value.parse::<i32>().ok());
        Some(BatteryInfo {
            level,
            temperature_c: temperature,
            charging: status.map(|value| value == 2 || value == 5),
        })
    }

    /// Connects to an ADB-over-Wi-Fi endpoint (IP:port).
    pub fn connect_wifi(&self, address: &str) -> Result<String, String> {
        let address = address.trim();
        if address.is_empty() {
            return Err("Falta la dirección IP".into());
        }
        self.run_raw(&["connect", address])
    }

    #[allow(dead_code)]
    pub fn disconnect_wifi(&self, address: &str) -> Result<String, String> {
        self.run_raw(&["disconnect", address.trim()])
    }

    /// Switches the USB-connected device to TCP/IP mode.
    pub fn enable_tcpip(&self, port: u16) -> Result<String, String> {
        self.run(&["tcpip", &port.to_string()])
    }

    /// Reads the Wi-Fi IP of the active device.
    pub fn wifi_ip(&self) -> Option<String> {
        let output = self
            .run(&["shell", "ip", "-f", "inet", "addr", "show", "wlan0"])
            .ok()?;
        output.lines().find_map(|line| {
            let line = line.trim();
            let rest = line.strip_prefix("inet ")?;
            let ip = rest.split('/').next()?.trim();
            if ip.is_empty() {
                None
            } else {
                Some(ip.to_string())
            }
        })
    }
}
