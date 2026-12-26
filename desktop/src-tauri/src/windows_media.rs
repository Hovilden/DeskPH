#[derive(Clone, Debug, Default)]
pub struct MediaInfo {
    pub ok: bool,
    pub active: bool,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub status: Option<String>,
    pub error: Option<String>,
}

#[cfg(windows)]
mod platform {
    use super::MediaInfo;
    use base64::Engine;
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus,
    };
    use windows::Storage::Streams::DataReader;
    use windows::Win32::UI::Input::KeyboardAndMouse::{keybd_event, KEYBD_EVENT_FLAGS};

    pub fn status() -> MediaInfo {
        match query() {
            Ok(info) => info,
            Err(error) => MediaInfo {
                ok: false,
                active: false,
                error: Some(error.to_string()),
                ..Default::default()
            },
        }
    }

    fn query() -> windows::core::Result<MediaInfo> {
        let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.get()?;
        let session = match manager.GetCurrentSession() {
            Ok(session) => session,
            Err(_) => {
                return Ok(MediaInfo {
                    ok: true,
                    active: false,
                    ..Default::default()
                })
            }
        };

        let properties = session.TryGetMediaPropertiesAsync()?.get()?;
        let playback = session.GetPlaybackInfo()?;
        let status = match playback.PlaybackStatus()? {
            GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing => "Playing",
            GlobalSystemMediaTransportControlsSessionPlaybackStatus::Paused => "Paused",
            GlobalSystemMediaTransportControlsSessionPlaybackStatus::Stopped => "Stopped",
            GlobalSystemMediaTransportControlsSessionPlaybackStatus::Opened => "Opened",
            GlobalSystemMediaTransportControlsSessionPlaybackStatus::Closed => "Closed",
            _ => "Unknown",
        };

        Ok(MediaInfo {
            ok: true,
            active: true,
            title: properties
                .Title()
                .ok()
                .map(|value| value.to_string())
                .filter(|value| !value.is_empty()),
            artist: properties
                .Artist()
                .ok()
                .map(|value| value.to_string())
                .filter(|value| !value.is_empty()),
            album: properties
                .AlbumTitle()
                .ok()
                .map(|value| value.to_string())
                .filter(|value| !value.is_empty()),
            status: Some(status.to_string()),
            error: None,
        })
    }

    pub fn volume_percent() -> Option<i32> {
        use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
        use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
        };
        unsafe {
            let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let result = (|| {
                let enumerator: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
                let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
                let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
                let scalar = volume.GetMasterVolumeLevelScalar().ok()?;
                Some((scalar * 100.0).round() as i32)
            })();
            if initialized {
                CoUninitialize();
            }
            result
        }
    }

    pub fn thumbnail() -> Option<String> {
        let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .ok()?
            .get()
            .ok()?;
        let session = manager.GetCurrentSession().ok()?;
        let properties = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
        let reference = properties.Thumbnail().ok()?;
        let stream = reference.OpenReadAsync().ok()?.get().ok()?;
        let size = stream.Size().ok()? as usize;
        if size == 0 || size > 4_000_000 {
            return None;
        }
        let reader = DataReader::CreateDataReader(&stream).ok()?;
        reader.LoadAsync(size as u32).ok()?.get().ok()?;
        let mut bytes = vec![0u8; size];
        reader.ReadBytes(&mut bytes).ok()?;
        let _ = reader.Close();
        crate::telemetry::shrink_art(&bytes)
            .or_else(|| Some(base64::engine::general_purpose::STANDARD.encode(&bytes)))
    }

    pub fn control(action: &str) -> windows::core::Result<()> {
        let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.get()?;
        let session = manager.GetCurrentSession()?;
        match action {
            "playpause" | "play_pause" => {
                session.TryTogglePlayPauseAsync()?.get()?;
            }
            "next" => {
                session.TrySkipNextAsync()?.get()?;
            }
            "previous" | "prev" => {
                session.TrySkipPreviousAsync()?.get()?;
            }
            "stop" => {
                session.TryStopAsync()?.get()?;
            }
            _ => {}
        }
        Ok(())
    }

    pub fn press_media_key(action: &str) {
        let vk = match action {
            "playpause" | "play_pause" => 0xB3,
            "next" => 0xB0,
            "previous" | "prev" => 0xB1,
            "stop" => 0xB2,
            _ => 0,
        };
        if vk == 0 {
            return;
        }
        unsafe {
            keybd_event(vk, 0, KEYBD_EVENT_FLAGS(0), 0);
            keybd_event(vk, 0, KEYBD_EVENT_FLAGS(2), 0);
        }
    }

    pub fn press_volume(vk: u8) {
        unsafe {
            keybd_event(vk, 0, KEYBD_EVENT_FLAGS(0), 0);
            keybd_event(vk, 0, KEYBD_EVENT_FLAGS(2), 0);
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::MediaInfo;
    use std::process::Command;

    fn run(command: &str, args: &[&str]) -> Option<String> {
        let output = Command::new(command).args(args).output().ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if text.is_empty() {
            None
        } else {
            Some(text)
        }
    }

    pub fn status() -> MediaInfo {
        // playerctl speaks MPRIS, so it works with browsers, Spotify, etc.
        let status = run("playerctl", &["status"]).unwrap_or_default();
        let playing = status.eq_ignore_ascii_case("Playing");
        let paused = status.eq_ignore_ascii_case("Paused");
        if !playing && !paused {
            return MediaInfo {
                ok: true,
                active: false,
                ..Default::default()
            };
        }
        let metadata = run(
            "playerctl",
            &["metadata", "--format", "{{title}}|{{artist}}|{{album}}"],
        )
        .unwrap_or_default();
        let mut parts = metadata.split('|');
        let clean = |value: Option<&str>| -> Option<String> {
            value
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        };
        MediaInfo {
            ok: true,
            active: true,
            title: clean(parts.next()),
            artist: clean(parts.next()),
            album: clean(parts.next()),
            status: Some(status),
            error: None,
        }
    }

    pub fn volume_percent() -> Option<i32> {
        let text = run("pactl", &["get-sink-volume", "@DEFAULT_SINK@"])?;
        text.split_whitespace()
            .find_map(|part| part.strip_suffix('%')?.parse::<i32>().ok())
    }

    pub fn thumbnail() -> Option<String> {
        // MPRIS art URLs are not necessarily local files; keep the placeholder.
        None
    }

    pub fn control(action: &str) -> Result<(), String> {
        let command = match action {
            "playpause" | "play_pause" => "play-pause",
            "next" => "next",
            "previous" | "prev" => "previous",
            "stop" => "stop",
            _ => return Ok(()),
        };
        run("playerctl", &[command]).map(|_| ()).ok_or_else(|| {
            "playerctl no disponible (instala playerctl para controlar la música)".into()
        })
    }

    pub fn press_media_key(_action: &str) {
        // control() already handles it through playerctl.
    }

    pub fn press_volume(vk: u8) {
        let action = match vk {
            0xAF => "+5%",  // volume up
            0xAE => "-5%",  // volume down
            0xAD => "toggle", // mute
            _ => return,
        };
        let _ = run("pactl", &["set-sink-volume", "@DEFAULT_SINK@", action])
            .or_else(|| run("pactl", &["set-sink-mute", "@DEFAULT_SINK@", action]));
    }
}

pub use platform::*;
