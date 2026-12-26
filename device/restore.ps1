$ErrorActionPreference = 'Stop'
$adb = 'adb'
$here = $PSScriptRoot
$listFile = Join-Path $here 'hide-safe.txt'

Write-Host "Restaurando paquetes ocultos..."
if (Test-Path $listFile) {
    $packages = Get-Content $listFile | Where-Object { $_ -and -not $_.StartsWith('#') }
    foreach ($package in $packages) {
        $package = $package.Trim()
        if (-not $package) { continue }
        & $adb shell "pm unhide $package" | Out-Null
    }
}

Write-Host "Restaurando ajustes..."
& $adb shell "settings put global window_animation_scale 1.0; settings put global transition_animation_scale 1.0; settings put global animator_duration_scale 1.0; settings put global stay_on_while_plugged_in 0; settings put system screen_off_timeout 30000; settings put system screen_brightness 128; settings put system screen_brightness_mode 1; settings put system accelerometer_rotation 1; settings put secure location_mode 3; settings put system sound_effects_enabled 1; settings put system haptic_feedback_enabled 1; settings put secure lockscreen.disabled 0; settings put global airplane_mode_on 0" | Out-Null
& $adb shell "am broadcast -a android.intent.action.AIRPLANE_MODE --ez state false" | Out-Null
& $adb shell "svc wifi enable; svc data enable" | Out-Null

Write-Host "Restaurado. La app Stream Deck sigue instalada; puedes desinstalarla con: adb uninstall com.lolmy.streamdeck"
