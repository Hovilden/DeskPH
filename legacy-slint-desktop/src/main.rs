#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod actions;
mod adb;
mod bridge;
mod config;
mod process_icons;
mod startup;
mod state;
mod telemetry;
mod ui;
mod windows_media;

use std::sync::{Arc, Mutex};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    if !single_instance() {
        return Ok(());
    }

    let config = config::load();
    let shared = Arc::new(Mutex::new(state::Shared::new(config)));
    let (config_tx, config_rx) = crossbeam_channel::unbounded();

    bridge::spawn(Arc::clone(&shared), config_rx);
    bridge::spawn_collector(Arc::clone(&shared));

    ui::run(shared, config_tx)?;
    Ok(())
}

#[cfg(windows)]
fn single_instance() -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    let handle = unsafe { CreateMutexW(None, true, w!("StreamDeckStudio_SingleInstance")) }.ok();
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        if let Ok(hwnd) = unsafe { FindWindowW(None, w!("DeskPH")) } {
            unsafe {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
        }
        return false;
    }
    // Keep the Win32 handle alive for the process lifetime. windows-rs does not
    // close raw handles on drop, but keeping it here documents the intent.
    let _handle = handle;
    true
}
