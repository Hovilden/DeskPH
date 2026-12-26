# DeskPH en Linux

La app de escritorio es Rust + Slint y también funciona en Linux (X11 o
Wayland). La conexión con el móvil sigue siendo **solo por USB** mediante
`adb forward`; no hay servidor HTTP ni Wi-Fi.

## 1. Construir el AppImage

### En una máquina Linux

Dependencias de compilación (Debian/Ubuntu):

```bash
sudo apt-get install -y build-essential pkg-config curl ca-certificates file \
  libfuse2 libgtk-3-dev libayatana-appindicator3-dev libx11-dev \
  libxkbcommon-dev libwayland-dev libdbus-1-dev libudev-dev xdg-utils
```

Luego, desde la raíz del proyecto:

```bash
bash linux/build-appimage.sh
# resultado: linux/out/DeskPH-x86_64.AppImage
```

El script compila `desktop/` en modo release, monta un `AppDir` con el icono y
el archivo `.desktop`, descarga `appimagetool` si hace falta y genera el
AppImage. Si ya tienes `appimagetool` en el PATH, lo usa directamente; también
puedes indicarlo con `APPIMAGETOOL=/ruta/appimagetool`.

### Con Docker (sin instalar nada en el anfitrión)

Desde la raíz del proyecto:

```bash
docker build -f linux/Dockerfile -t streamdeck-appimage .
mkdir -p linux/out
docker run --rm -v "$PWD/linux/out:/out" streamdeck-appimage
```

### Con WSL

Instala WSL 2 con Ubuntu, entra en él y sigue las instrucciones de "En una
máquina Linux". El AppImage resultante se puede copiar de vuelta a Windows.

> El AppImage usa GTK3 y appindicator **del sistema** (no los empaqueta) para
> la bandeja y el selector de imágenes. Por eso `install.sh` instala esos
> paquetes. Sin ellos el AppImage puede no arrancar.

## 2. Instalar

```bash
bash linux/install.sh                  # /usr/local + regla udev
bash linux/install.sh --user           # ~/.local (sin sudo; sin regla udev)
bash linux/install.sh --deps-only      # solo dependencias
bash linux/install.sh --appimage /ruta/DeskPH-x86_64.AppImage
bash linux/install.sh --skip-udev      # no tocar /etc/udev
```

El instalador detecta `apt`, `dnf` o `pacman` e instala: GTK3, appindicator,
X11/Wayland, `adb`, `playerctl` (música) y `pulseaudio-utils` (volumen).
Copia el AppImage, crea el enlace `streamdeck-studio`, el archivo `.desktop` y
el icono, y escribe `/etc/udev/rules.d/51-huawei-adb.rules`.

La regla udev se genera con el **VID:PID real del móvil conectado** (lo lee de
`lsusb`/sysfs). Si no está conectado, usa el VID genérico de Huawei (`12d1`).
Tras conectar el móvil, acepta la autorización de depuración USB una vez:

```bash
adb devices
```

## 3. Ejecutar

```bash
streamdeck-studio
```

Opciones del editor que afectan al arranque:

- **Iniciar con el sistema** (`startup.rs`): crea
  `~/.config/autostart/streamdeck-studio.desktop`. Dentro de un AppImage usa la
  ruta real del archivo (variable `APPIMAGE`), no la del montaje temporal.
- **Iniciar minimizado en la bandeja**: guardado en `config.json`; al arrancar,
  la ventana queda oculta y el icono de la bandeja permite mostrarla con doble
  clic. Si no hay bandeja, se muestra la ventana igualmente.

El archivo de configuración en Linux es
`~/.config/HuaweiStreamDeck/studio.json` (se crea automáticamente).

## 4. Solución de problemas

- **No aparece el icono de la bandeja**: instala `libayatana-appindicator3-1`
  y reinicia la sesión. En GNOME puede hacer falta la extensión
  "AppIndicator and KStatusNotifierItem Support".
- **`adb devices` no ve el móvil**: comprueba cable y depuración USB; vuelve a
  aceptar el diálogo del móvil; verifica la regla udev con
  `lsusb` y `adb devices`.
- **Sin música/volumen**: instala `playerctl` y `pulseaudio-utils`. Sin ellos
  el panel sigue funcionando, pero los widgets de música/volumen quedan en
  "n/d".
- **La ventana no se puede arrastrar desde la barra superior**: en Linux se
  conserva el marco nativo; usa la barra del gestor de ventanas.
- **FUSE al ejecutar el AppImage**: instala `libfuse2`, o extrae el AppImage
  con `DeskPH-x86_64.AppImage --appimage-extract`.
