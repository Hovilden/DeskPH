use std::sync::atomic::{AtomicU32, Ordering};

/// Último peak del dispositivo de audio por defecto, como bits de f32.
static PEAK_BITS: AtomicU32 = AtomicU32::new(0);

pub fn level() -> f32 {
    f32::from_bits(PEAK_BITS.load(Ordering::Relaxed)).clamp(0.0, 1.0)
}

pub fn spawn() {
    #[cfg(windows)]
    {
        std::thread::spawn(move || {
            use windows::Win32::Media::Audio::{
                eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator,
            };
            use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
            use windows::Win32::System::Com::{
                CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
            };

            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            let mut meter: Option<IAudioMeterInformation> = None;
            loop {
                if meter.is_none() {
                    meter = unsafe {
                        (|| -> windows::core::Result<IAudioMeterInformation> {
                            let enumerator: IMMDeviceEnumerator =
                                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
                            let device =
                                enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
                            device.Activate(CLSCTX_ALL, None)
                        })()
                        .ok()
                    };
                }
                let reading = meter
                    .as_ref()
                    .map(|value| unsafe { value.GetPeakValue() });
                let peak = match reading {
                    Some(Ok(value)) => value,
                    Some(Err(_)) => {
                        // Si la lectura falla, se recrea el medidor para seguir
                        // el dispositivo predeterminado actual.
                        meter = None;
                        0.0
                    }
                    None => 0.0,
                };
                PEAK_BITS.store(peak.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(80));
            }
        });
    }
}
