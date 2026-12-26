$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$appDir = Join-Path $root 'android-app'

Push-Location $appDir
try {
    Write-Host "Compilando APK..."
    & .\gradlew.bat assembleDebug
    if ($LASTEXITCODE -ne 0) { throw "La compilación falló." }

    $apk = Join-Path $appDir 'app\build\outputs\apk\debug\app-debug.apk'
    Write-Host "Instalando en el móvil..."
    & adb install -r $apk
    if ($LASTEXITCODE -ne 0) { throw "La instalación falló. Revisa ADB y la autorización USB." }

    Write-Host "Abriendo Stream Deck..."
    & adb shell am start -n com.lolmy.streamdeck/.MainActivity | Out-Null
    Write-Host "Listo. Pulsa Home y elige Stream Deck > Siempre para fijarla como inicio."
} finally {
    Pop-Location
}
