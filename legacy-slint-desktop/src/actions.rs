use crate::config::{Action, Config};
use crate::windows_media;
use std::process::Command;

pub fn execute(id: &str, config: &Config) -> Result<(), String> {
    match id {
        "media_playpause" => return media("playpause"),
        "media_next" => return media("next"),
        "media_prev" => return media("previous"),
        "media_stop" => return media("stop"),
        "volume_up" => {
            windows_media::press_volume(0xAF);
            return Ok(());
        }
        "volume_down" => {
            windows_media::press_volume(0xAE);
            return Ok(());
        }
        "mute" => {
            windows_media::press_volume(0xAD);
            return Ok(());
        }
        "lock" => return lock_pc(),
        "sleep" => return sleep_pc(),
        _ => {}
    }

    let tile_action = config
        .tiles
        .iter()
        .find(|tile| tile.id == id)
        .and_then(|tile| tile.action.as_ref());
    let widget_action = config.pages.iter().find_map(|page| {
        page.landscape
            .iter()
            .chain(page.portrait.iter())
            .find(|widget| widget.id == id)
            .and_then(|widget| widget.action.as_ref())
    });
    let action = widget_action
        .or(tile_action)
        .ok_or_else(|| format!("No hay acción para: {id}"))?;
    run_action(action)
}

fn run_action(action: &Action) -> Result<(), String> {
    match action.kind.as_str() {
        "media" => media(action.media.as_deref().unwrap_or("playpause")),
        "system" => match action.system.as_deref() {
            Some("lock") => lock_pc(),
            Some("sleep") => sleep_pc(),
            Some(other) => Err(format!("Acción de sistema desconocida: {other}")),
            None => Err("Falta la acción de sistema".into()),
        },
        "launch" => {
            let target = action
                .target
                .as_deref()
                .ok_or_else(|| "Falta el ejecutable".to_string())?;
            #[cfg(windows)]
            {
                if target.to_ascii_lowercase().ends_with(".lnk") {
                    start_process_start(target)
                } else {
                    spawn_process(target, &action.args)
                }
            }
            #[cfg(not(windows))]
            {
                spawn_process(target, &action.args)
            }
        }
        "open_url" => {
            let target = action
                .target
                .as_deref()
                .ok_or_else(|| "Falta la URL".to_string())?;
            start_process_start(target)
        }
        "shell" => {
            let command = action
                .command
                .as_deref()
                .ok_or_else(|| "Falta el comando".to_string())?;
            spawn_shell(command)
        }
        other => Err(format!("Tipo de acción no soportado: {other}")),
    }
}

fn media(action: &str) -> Result<(), String> {
    if windows_media::control(action).is_err() {
        windows_media::press_media_key(action);
    }
    Ok(())
}

fn lock_pc() -> Result<(), String> {
    #[cfg(windows)]
    {
        spawn_process("rundll32.exe", &["user32.dll,LockWorkStation".to_string()])
    }
    #[cfg(not(windows))]
    {
        spawn_process("loginctl", &["lock-session".to_string()])
    }
}

fn sleep_pc() -> Result<(), String> {
    #[cfg(windows)]
    {
        spawn_process(
            "rundll32.exe",
            &["powrprof.dll,SetSuspendState".to_string(), "0,1,0".to_string()],
        )
    }
    #[cfg(not(windows))]
    {
        spawn_process("systemctl", &["suspend".to_string()])
    }
}

#[cfg(windows)]
fn start_process_start(target: &str) -> Result<(), String> {
    spawn_cmd(&["/c", "start", "", target])
}

#[cfg(not(windows))]
fn start_process_start(target: &str) -> Result<(), String> {
    spawn_process("xdg-open", &[target.to_string()])
}

#[cfg(windows)]
fn spawn_cmd(args: &[&str]) -> Result<(), String> {
    let mut command = Command::new("cmd.exe");
    command.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(windows)]
fn spawn_shell(command: &str) -> Result<(), String> {
    spawn_cmd(&["/c", command])
}

#[cfg(not(windows))]
fn spawn_shell(command: &str) -> Result<(), String> {
    use std::process::Stdio;
    Command::new("sh")
        .arg("-c")
        .arg(command)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn spawn_process(target: &str, args: &[String]) -> Result<(), String> {
    Command::new(target)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}
