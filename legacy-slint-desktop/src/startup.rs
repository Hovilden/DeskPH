use std::path::PathBuf;

#[cfg(windows)]
fn shortcut_path() -> Option<PathBuf> {
    let mut path = dirs::config_dir()?;
    path.push("Microsoft");
    path.push("Windows");
    path.push("Start Menu");
    path.push("Programs");
    path.push("Startup");
    path.push("DeskPH.lnk");
    Some(path)
}

#[cfg(windows)]
fn old_shortcut_paths() -> Vec<PathBuf> {
    let Some(base) = shortcut_path() else {
        return Vec::new();
    };
    ["Stream Deck Studio.lnk", "Huawei Stream Deck.lnk"]
        .iter()
        .map(|name| {
            let mut path = base.clone();
            path.set_file_name(name);
            path
        })
        .collect()
}

/// XDG autostart entry used on Linux (and other freedesktop desktops).
#[cfg(not(windows))]
fn autostart_path() -> Option<PathBuf> {
    let mut path = dirs::config_dir()?;
    path.push("autostart");
    path.push("deskph.desktop");
    Some(path)
}

/// Label shown next to the toggle in the UI.
pub fn label() -> &'static str {
    if cfg!(windows) {
        "Iniciar con Windows"
    } else {
        "Iniciar con el sistema"
    }
}

#[cfg(windows)]
pub fn enabled() -> bool {
    shortcut_path().map(|path| path.exists()).unwrap_or(false)
}

#[cfg(windows)]
pub fn set(enabled: bool) -> Result<(), String> {
    let path = shortcut_path().ok_or_else(|| "No se encontró la carpeta de inicio".to_string())?;
    if enabled {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let link = mslnk::ShellLink::new(&exe).map_err(|error| error.to_string())?;
        link.create_lnk(&path).map_err(|error| error.to_string())?;
        for old in old_shortcut_paths() {
            let _ = std::fs::remove_file(old);
        }
    } else if path.exists() {
        std::fs::remove_file(&path).map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn enabled() -> bool {
    autostart_path().map(|path| path.exists()).unwrap_or(false)
}

#[cfg(not(windows))]
fn executable_path() -> String {
    // Inside an AppImage, current_exe() points at the temporary mount that
    // disappears after exit; APPIMAGE holds the path to the real file.
    std::env::var("APPIMAGE").unwrap_or_else(|_| {
        std::env::current_exe()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_else(|_| "streamdeck-studio".into())
    })
}

#[cfg(not(windows))]
pub fn set(enabled: bool) -> Result<(), String> {
    let path = autostart_path().ok_or_else(|| "No se encontró la carpeta de configuración".to_string())?;
    if !enabled {
        if path.exists() {
            std::fs::remove_file(&path).map_err(|error| error.to_string())?;
        }
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let exec = executable_path().replace('\\', "\\\\").replace('"', "\\\"");
    let desktop = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=DeskPH\n\
         Comment=Panel táctil para PC\n\
         Exec=\"{exec}\"\n\
         Icon=streamdeck-studio\n\
         Categories=Utility;\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n"
    );
    std::fs::write(&path, desktop).map_err(|error| error.to_string())
}
