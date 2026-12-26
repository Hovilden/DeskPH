//! Lector propio de temperatura de CPU.
//!
//! Usa el mÃ³dulo `AMDFamily17` de LibreHardwareMonitor (MPL-2.0) a travÃ©s del
//! driver PawnIO, sin arrancar la aplicaciÃ³n LibreHardwareMonitor ni su
//! servidor web. El helper se ejecuta como tarea elevada y deja la lectura en
//! `%LOCALAPPDATA%\DeskPH\cpu_temp.txt`.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_AGE_MS: u64 = 5_000;

pub fn temp_file() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DeskPH")
        .join("cpu_temp.txt")
}

pub fn stop_file() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DeskPH")
        .join("cpu_helper_stop")
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Lee la Ãºltima temperatura escrita por el helper. Devuelve `None` si el
/// archivo no existe, estÃ¡ incompleto o es mÃ¡s viejo que 5 segundos.
pub fn read_helper_temp() -> Option<f32> {
    let text = std::fs::read_to_string(temp_file()).ok()?;
    let mut parts = text.split_whitespace();
    let stamp: u64 = parts.next()?.parse().ok()?;
    let temp: f32 = parts.next()?.parse().ok()?;
    if now_ms().saturating_sub(stamp) > MAX_AGE_MS {
        return None;
    }
    if (10.0..115.0).contains(&temp) {
        Some(temp)
    } else {
        None
    }
}

pub fn run_helper() -> i32 {
    #[cfg(windows)]
    {
        windows_impl::run()
    }
    #[cfg(not(windows))]
    {
        1
    }
}

#[cfg(windows)]
mod windows_impl {
    use super::{now_ms, stop_file, temp_file};
    use std::path::PathBuf;
    use std::time::Duration;
    use windows::core::{s, HSTRING, PCSTR};
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows::Win32::System::Threading::CreateMutexW;

    type FnOpen = unsafe extern "system" fn(*mut HANDLE) -> i32;
    type FnLoad = unsafe extern "system" fn(HANDLE, *const u8, usize) -> i32;
    type FnExecute =
        unsafe extern "system" fn(HANDLE, PCSTR, *const u64, usize, *mut u64, usize, *mut usize) -> i32;
    type FnClose = unsafe extern "system" fn(HANDLE) -> i32;

    struct PawnIo {
        module: windows::Win32::Foundation::HMODULE,
        handle: HANDLE,
        execute: FnExecute,
        close: FnClose,
    }

    impl Drop for PawnIo {
        fn drop(&mut self) {
            unsafe {
                let _ = (self.close)(self.handle);
                let _ = windows::Win32::Foundation::FreeLibrary(self.module);
            }
        }
    }

    impl PawnIo {
        fn open() -> Option<Self> {
            let mut candidates: Vec<PathBuf> = Vec::new();
            if let Ok(exe) = std::env::current_exe() {
                let mut dir = exe.parent();
                for _ in 0..8 {
                    let Some(current) = dir else { break };
                    candidates.push(current.join("tools").join("PawnIO").join("PawnIOLib.dll"));
                    dir = current.parent();
                }
            }
            candidates.push(PathBuf::from(r"C:\Program Files\PawnIO\PawnIOLib.dll"));
            candidates.push(PathBuf::from(r"C:\Program Files (x86)\PawnIO\PawnIOLib.dll"));
            let path = candidates.into_iter().find(|p| p.is_file())?;
            let wide = HSTRING::from(path.to_string_lossy().as_ref());
            let module = unsafe { LoadLibraryW(&wide) }.ok()?;
            unsafe {
                let open: FnOpen = std::mem::transmute(GetProcAddress(module, s!("pawnio_open"))?);
                let load: FnLoad = std::mem::transmute(GetProcAddress(module, s!("pawnio_load"))?);
                let execute: FnExecute =
                    std::mem::transmute(GetProcAddress(module, s!("pawnio_execute"))?);
                let close: FnClose = std::mem::transmute(GetProcAddress(module, s!("pawnio_close"))?);
                let mut handle = HANDLE::default();
                if open(&mut handle) != 0 || handle.is_invalid() {
                    let _ = windows::Win32::Foundation::FreeLibrary(module);
                    return None;
                }
                let blob = include_bytes!("../resources/AMDFamily17.bin");
                if load(handle, blob.as_ptr(), blob.len()) != 0 {
                    let _ = close(handle);
                    let _ = windows::Win32::Foundation::FreeLibrary(module);
                    return None;
                }
                Some(Self { module, handle, execute, close })
            }
        }

        fn read_smn(&self, offset: u32) -> Option<u32> {
            let input = [offset as u64];
            let mut output = [0u64; 1];
            let mut written = 0usize;
            let hr = unsafe {
                (self.execute)(
                    self.handle,
                    s!("ioctl_read_smn"),
                    input.as_ptr(),
                    1,
                    output.as_mut_ptr(),
                    1,
                    &mut written,
                )
            };
            if hr == 0 && written >= 1 {
                Some(output[0] as u32)
            } else {
                None
            }
        }

        fn cpu_temp(&self) -> Option<f32> {
            let raw = self.read_smn(0x0005_9800)?;
            let mut temp = ((raw >> 21) as f32) * 0.125;
            let offset = (raw & 0x0008_0000) != 0 || (raw & 0x0003_0000) == 0x0003_0000;
            if offset {
                temp -= 49.0;
            }
            if (10.0..115.0).contains(&temp) {
                Some(temp)
            } else {
                None
            }
        }
    }

    fn write_temp(temp: Option<f32>) {
        if let Some(temp) = temp {
            let path = temp_file();
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(path, format!("{} {:.1}\n", now_ms(), temp));
        }
    }

    pub fn run() -> i32 {
        // Una sola instancia del helper.
        let mutex_name = HSTRING::from("DeskPH_CPUHelper");
        let mutex = unsafe { CreateMutexW(None, true, &mutex_name) }.ok();
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            return 0;
        }
        let _mutex = mutex;

        let stop = stop_file();
        let _ = std::fs::remove_file(&stop);

        let mut reader: Option<PawnIo> = None;
        loop {
            if stop.exists() {
                break;
            }
            if reader.is_none() {
                reader = PawnIo::open();
            }
            match reader.as_ref().and_then(|r| r.cpu_temp()) {
                Some(temp) => write_temp(Some(temp)),
                None => {
                    reader = None;
                    std::thread::sleep(Duration::from_secs(5));
                    continue;
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        0
    }
}

