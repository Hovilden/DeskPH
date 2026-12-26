use std::process::Command;

#[derive(Clone, Debug, Default)]
pub struct BatteryInfo {
    pub level: Option<i32>,
    #[allow(dead_code)]
    pub temperature_c: Option<f32>,
    pub charging: Option<bool>,
}

pub struct Adb {
    path: String,
}

impl Adb {
    pub fn new(path: Option<String>) -> Self {
        Self {
            path: path.filter(|value| !value.trim().is_empty()).unwrap_or_else(|| "adb".into()),
        }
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

    fn run(&self, args: &[&str]) -> Result<String, String> {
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

    pub fn has_device(&self) -> bool {
        self.run(&["devices"]).ok().is_some_and(|output| {
            output.lines().skip(1).any(|line| {
                let mut parts = line.split_whitespace();
                parts.next().is_some() && parts.next() == Some("device")
            })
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
}
