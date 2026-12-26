# Diseño — inicio minimizado, iconos de reproducción y versión Linux (2026-12-06)

## Intento

Tres ampliaciones de Stream Deck Studio:

1. Opción **"Iniciar minimizado en la bandeja"** en el editor de escritorio: al
   arrancar no se muestra la ventana; el proceso sigue vivo, con icono en la
   bandeja y conexión TCP/ADB activa con el móvil. El usuario la elige porque
   el panel es un dispositivo de escritorio que debe quedar "siempre listo"
   sin estorbar la pantalla.
2. En el móvil, los widgets de música deben mostrar el icono de **pausa** mientras
   hay reproducción y el de **play** cuando está en pausa/parado, como en un
   reproductor normal. El toque sigue alternando reproducción.
3. Distribución para **Linux** en forma de AppImage, con scripts de build e
   instalación que instalen las dependencias necesarias (incluido `adb` y su
   regla udev para el Huawei Y6).

## Objetivos

- La opción de inicio minimizado persiste en la configuración y es visible en
  APARIENCIA; si no hay bandeja disponible, se muestra la ventana igualmente.
- El cambio de icono en el móvil usa la telemetría existente (`media.status`),
  sin cambiar el protocolo ni la versión de configuración.
- La fuente del escritorio compila en Linux sin APIs de Windows y se entregan
  `linux/build-appimage.sh`, `linux/Dockerfile`, `linux/install.sh`, un archivo
  udev y `linux/README-linux.md`.
- Volver a generar el ZIP en Descargas con todos los cambios.

## No objetivos / anti-objetivos

- No generar un ELF compilado en esta máquina si el entorno no lo permite; no
  prometer un AppImage probado en Linux desde Windows.
- No cambiar el formato `config.json` de forma incompatible (la opción nueva
  usa `#[serde(default)]`).
- No añadir tipos de widget ni modificar el protocolo PC↔móvil.
- No soportar macOS.

## Restricciones descubiertas

- Este equipo es Windows y **no tiene WSL ni Docker ni enlazador ELF**. El target
  `x86_64-unknown-linux-gnu` está instalado pero no sirve sin sysroot glibc.
- El código actual usa WinRT (`windows_media.rs`), `FindWindowW`,
  `cmd.exe`/`start`, `winres` y dependencias `windows`/`rfd` condicionadas a
  Windows en partes distintas. `build.rs` ya protege `winres` con `#[cfg(windows)]`.
- `tray-icon 0.21` en Linux usa `muda` con GTK y la feature por defecto
  `libxdo`; requiere GTK3 + appindicator en el sistema de destino.
- Slint 1.19 trae el backend winit (X11/Wayland); con `renderer-software` no
  necesita GPU.

## Enfoques considerados

1. **Elegido — fuente portable + scripts AppImage**: adaptar el código a Linux y
   entregar scripts de build/Dockerfile/instalador. El usuario construye el
   AppImage en Linux/WSL/Docker. Trade-off: no hay binario Linux ya compilado en
   el ZIP, pero el proceso es reproducible y documentado. Se intentará además
   una cross-compilación musl desde Windows; si falla, se descarta sin afectar
   al entregable.
2. **Solo compilar en destino**: `install.sh` instala Rust y dependencias y
   llama a `cargo build`. Más simple, pero exige toolchain en la máquina Linux y
   no da AppImage.
3. **Cross-compilación musl desde Windows como entregable principal**: raster de
   dependencias C/GTK; el propio AppImage tool tampoco se puede ejecutar aquí.
   Se descarta como camino principal.

## Diseño

### 1. Inicio minimizado (escritorio)

- `Config` (o `Settings`) gana `start_minimized: bool`, `#[serde(default)]`,
  `false` por defecto. Campo PC-only: no viaja al móvil.
- `startup.rs` pasa a ser multiplataforma: Windows mantiene el acceso
  `Stream Deck Studio.lnk`; Linux usa `~/.config/autostart/streamdeck-studio.desktop`
  (XDG autostart) (decisión del usuario: "Iniciar con el sistema" también en
  Linux). La etiqueta del interruptor se calcula en Rust y se expone a Slint
  (`autostart-label`), para que diga "Iniciar con Windows" o
  "Iniciar con el sistema" según la plataforma.
- Slint: interruptor `Iniciar minimizado en la bandeja` junto al de autostart,
  con callback `set-start-minimized(bool)`.
- En `ui::run`: crear la bandeja **antes** de decidir; si la opción está activa
  y hay bandeja, no llamar a `window.show()`; en su lugar `window.hide()` y
  dejar los hilos de bridge/telemetría corriendo. Si no hay bandeja, mostrar
  la ventana normalmente (y avisar en `app_status`).
- En Windows se mantiene `FindWindowW` para mostrar/ocultar; en Linux se usará
  un `Weak<AppWindow>` guardado para `hide()`/`show()` desde la bandeja.

### 2. Icono play/pausa (móvil)

- `TileView`: guardar el `TextView` del botón central; en `updateMedia` mirar
  `media.optBoolean("active")` y `media.status` (insensible a mayúsculas):
  `Playing` → `⏸` (o `❚❚`), `Paused`/`Stopped`/sin reproducción → `▶`.
- `WidgetView` (variante compacta de 1 fila): mismo criterio en
  `updateMediaMini`; el `▶` actual es fijo.
- El `ActionSink` sigue enviando `media_playpause`; cambia solo el glifo.

### 3. Portabilidad Linux (escritorio)

- `Cargo.toml`: mover `windows` a `[target.'cfg(windows)'.dependencies]` y
  `rfd` también a secciones por plataforma; `tray-icon` sin cambios de feature
  (usa GTK en Linux).
- `windows_media.rs`: implementación real bajo `#[cfg(windows)]`; en Linux,
  alternativa ligera basada en `playerctl` si está instalado (estado y
  control), y `None`/sin contenido si no. Esto mantiene los widgets de música
  útiles sin WinRT.
- `actions.rs`: en Linux, `launch`/`open_url` con `xdg-open` (o ejecución
  directa) y `shell` con `sh -c`; en Windows se conserva `cmd.exe`.
- `ui.rs`: propiedad Slint `borderless` (true en Windows, false en Linux) para
  conservar la barra de título nativa en Linux (movimiento/redimensionado);
  las funciones Win32 ya tienen stubs `#[cfg(not(windows))]`, salvo
  mostrar/ocultar, que pasarán por el `Weak<AppWindow>`.
- `config_path` en Linux usa `dirs::config_dir()/HuaweiStreamDeck/studio.json`
  (la rama legacy `pc-agent/config.json` simplemente no existe en AppImage).

### 4. Entregables Linux

- `linux/build-appimage.sh`: compila release, arma `AppDir` con `.desktop`,
  icono y ejecutable, descarga una versión fijada de `appimagetool` y genera
  `StreamDeckStudio-x86_64.AppImage`. Debe funcionar con `bash -eu`.
- `linux/Dockerfile`: imagen Debian con rust/cargo, `pkg-config`,
  `libgtk-3-dev`, `libayatana-appindicator3-dev`, `libx11-dev`,
  `libwayland-dev`, `libxkbcommon-dev`, `libdbus-1-dev`, `curl`, `file` y
  corriendo `build-appimage.sh`; monta `/out` para recibir el AppImage.
- `linux/install.sh`: detecta apt/dnf/pacman; opciones `--deps-only`, `--user`,
  `--prefix`; instala dependencias de ejecución (GTK3, appindicator, X11,
  Wayland, `adb`), copia el AppImage, registra `.desktop` e icono, e instala
  la regla udev **detectando el VID:PID del móvil conectado** (`lsusb`/sysfs),
  con fallback genérico a Huawei `0x12d1` (decisión del usuario).
  La detección evita adivinar IDs y deja `adb` funcionando sin root.
- `linux/README-linux.md`: pasos para construir (nativo, Docker o WSL),
  instalar, ejecutar y solucionar problemas; deja claro que el AppImage usa
  GTK/appindicator del sistema.

### 5. Verificación

- Windows: `cargo check`, `cargo test`, `cargo build --release`,
  `gradlew assembleDebug`, y reinicio de la app (como en la ronda anterior).
- Linux: validar sintaxis con `bash -n` sobre los scripts; no se puede ejecutar
  el build aquí. Documentar el motivo.
- Regenerar el ZIP en Descargas con `desktop/dist`, `android-app/dist`,
  `linux/` y la documentación.

## Decisiones del constructor (call del autor)

- El icono de "en reproducción" será `❚❚` y el de pausa/parado `▶`; si el
  proyecto usa una fuente sin ese glifo, se acepta `||` como alternativa.
- La opción nueva se guarda en `Config`, no en `Settings` (no se envía al móvil).
- En Linux el AppImage no empaqueta GTK: depende de los paquetes del sistema
  que `install.sh` instala; es el trade-off para no inflar el AppImage.

## Lo que queda al constructor

Implementar los puntos 1–5 y comprobar que el ZIP final contiene todo.
