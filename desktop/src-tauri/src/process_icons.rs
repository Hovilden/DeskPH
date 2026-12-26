use std::collections::HashMap;

/// Extrae los iconos de una lista de ejecutables en una sola llamada a
/// PowerShell y los devuelve como PNG en base64 (32x32).
#[cfg(windows)]
pub fn load(paths: &[String]) -> HashMap<String, String> {
    let mut result = HashMap::new();
    if paths.is_empty() {
        return result;
    }
    let temp = std::env::temp_dir();
    let script_path = temp.join("deskph_process_icons.ps1");
    let list_path = temp.join("deskph_process_icons.txt");
    if std::fs::write(&script_path, include_str!("scripts/process_icons.ps1")).is_err() {
        return result;
    }
    if std::fs::write(&list_path, paths.join("\r\n")).is_err() {
        return result;
    }

    let mut command = std::process::Command::new("powershell.exe");
    command.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        &script_path.to_string_lossy(),
        "-ListPath",
        &list_path.to_string_lossy(),
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    if let Ok(output) = command.output() {
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let Some((path, data)) = line.split_once('|') else {
                continue;
            };
            if !data.is_empty() {
                result.insert(normalize(path), data.to_string());
            }
        }
    }
    let _ = std::fs::remove_file(&script_path);
    let _ = std::fs::remove_file(&list_path);
    result
}

#[cfg(not(windows))]
pub fn load(_paths: &[String]) -> HashMap<String, String> {
    HashMap::new()
}

pub fn normalize(path: &str) -> String {
    path.trim().replace('/', "\\").to_lowercase()
}
