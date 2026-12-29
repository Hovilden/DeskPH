# DeskPH

Panel táctil dedicado para PC usando un Android viejo como pantalla táctil y una app de escritorio nativa en **Rust + Tauri 2** (HTML/CSS/JS). La conexión es por **USB** con `adb forward`: sin Wi-Fi, sin nube y sin cuentas.

## Descarga e instalación

Todo está en **[Releases](../../releases/latest)**:

| Archivo | Qué es |
|---|---|
| `DeskPH-v1.0.0-windows.zip` | App de escritorio para Windows (descomprimir y ejecutar `DeskPH.exe`) |
| `DeskPH-android-v1.0.0.apk` | App para el móvil (instalar por ADB o desde el móvil) |

1. En el móvil activa **Opciones de desarrollador → Depuración USB** y conéctalo por USB al PC.
2. Instala el APK: `adb install -r DeskPH-android-v1.0.0.apk` (necesitas **ADB** en el PATH del PC).
3. Descomprime el ZIP del PC y abre `DeskPH.exe`. El editor se conecta al móvil y guarda los cambios con **Guardar**.
4. Cerrar o minimizar la ventana la oculta en la bandeja; **Salir** cierra la app y apaga la pantalla del móvil.

## Dispositivos compatibles

- **PC:** Windows 10/11 de 64 bits (WebView2). El código compila en Linux con WebKit2GTK, pero no hay paquete listo.
- **Móvil o tablet:** Android **5.1 o superior** (API 22). Probado en **Huawei Y6 SCL-L03** (Android 5.1.1, 720×1280).
- **Conexión:** cable USB con depuración USB. No requiere root.

## ¿En qué se diferencia de PhoneBox?

- **Enfoque:** DeskPH es un panel de widgets y control para un Android viejo conectado siempre por USB; PhoneBox es una suite más amplia (más de 150 widgets, Wi-Fi/Tailscale, MQTT, Home Assistant y agentes para Windows, Linux y macOS).
- **Nativa y ligera:** escritorio en Rust/Tauri (~6,7 MB) con editor propio y app Android en Java sin WebView, pensada para Android 5.1 con pocos recursos.
- **Local y sin red:** solo USB (`adb forward`), sin servidor web del panel, sin cuenta y sin nube.
- **Integración con el PC:** telemetría real (CPU/GPU/RAM/disco/red), medios, **OBS WebSocket v5**, apps/comandos, sesiones de **OpenCode**, clima, calendario, imagen, notas, checklist, pomodoro y temporizador.
- **Estética:** 9 perfiles inspirados en CrimsonHov, marco fino integrado, modo claro/oscuro, fondo de imagen y translucidez, con una sección **Sobre DeskPH** (créditos, legal y gatito de donación).

## Compilar

```powershell
cd desktop\src-tauri
cargo build --release

cd ..\..\android-app
.\gradlew.bat assembleDebug
```

## Créditos

- Estética inspirada en **CrimsonHov** (v0.98.3).
- Loader: *From Uiverse.io by sahilxkhadka* — https://uiverse.io/sahilkhadka/proud-octopus-27 (MIT).
- Iconos Keyline (MIT) y fuente Manrope (OFL). Lector de temperatura CPU basado en el módulo `AMDFamily17` de LibreHardwareMonitor (MPL-2.0) y el driver PawnIO.
