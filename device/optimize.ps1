$ErrorActionPreference = 'Stop'
$adb = 'adb'
$here = $PSScriptRoot
$listFile = Join-Path $here 'hide-safe.txt'

Write-Host "Comprobando dispositivo ADB..."
$devices = & $adb devices
if (-not ($devices -match "\tdevice\s*$")) {
    throw "No hay un dispositivo ADB autorizado. Activa Depuración USB y acepta el permiso."
}

Write-Host "Aplicando ajustes de panel..."
& $adb shell "settings put global window_animation_scale 1; settings put global transition_animation_scale 1; settings put global animator_duration_scale 1; settings put global stay_on_while_plugged_in 0; settings put system screen_off_timeout 600000; settings put system screen_brightness 70; settings put system screen_brightness_mode 0; settings put system accelerometer_rotation 0; settings put system user_rotation 0; settings put secure location_mode 0; settings put system sound_effects_enabled 0; settings put system haptic_feedback_enabled 0; settings put secure default_input_method com.google.android.inputmethod.latin/com.android.inputmethod.latin.LatinIME; settings put secure lockscreen.disabled 1; settings put global airplane_mode_on 1" | Out-Null
& $adb shell "am broadcast -a android.intent.action.AIRPLANE_MODE --ez state true" | Out-Null
& $adb shell "svc wifi disable; svc data disable" | Out-Null

$admin = (& $adb shell "dumpsys device_policy" | Out-String)
if ($admin -match 'com.google.android.gms') {
    Write-Warning "Google Play Services sigue como administrador de dispositivos. Desactívalo en Ajustes > Seguridad > Administradores de dispositivos y vuelve a ejecutar."
}

Write-Host "Ocultando bloat seguro (reversible)..."
$packages = Get-Content $listFile | Where-Object { $_ -and -not $_.StartsWith('#') }
foreach ($package in $packages) {
    $package = $package.Trim()
    if (-not $package) { continue }
    $result = (& $adb shell "pm hide $package" 2>&1 | Out-String).Trim()
    if ($result -match 'new hidden state: false') {
        Write-Warning "No se pudo ocultar $package (probablemente protegido o administrador activo)."
    }
}

Write-Host "Listo. Deja el móvil conectado y abre la app Stream Deck."
Write-Host "Para dejarla como inicio: pulsa Home, elige Stream Deck y marca Siempre."
