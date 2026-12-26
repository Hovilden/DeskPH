#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().any(|arg| arg == "--cpu-helper") {
        std::process::exit(deskph_lib::cpu_temp::run_helper());
    }
    #[cfg(windows)]
    if already_running() {
        return;
    }
    deskph_lib::run();
}

#[cfg(windows)]
fn already_running() -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::{
        CreateMutexW, OpenEventW, SetEvent, EVENT_MODIFY_STATE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    let handle = unsafe { CreateMutexW(None, true, w!("DeskPH_SingleInstance")) }.ok();
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        // Pide a la instancia viva que muestre la ventana usando la API de Tauri.
        if let Ok(event) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, w!("DeskPH_ShowEvent")) } {
            unsafe {
                let _ = SetEvent(event);
            }
        } else if let Ok(hwnd) = unsafe { FindWindowW(None, w!("DeskPH")) } {
            unsafe {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
        }
        return true;
    }
    let _handle = handle;
    false
}
