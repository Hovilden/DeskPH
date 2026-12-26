#!/usr/bin/env bash
# Instala DeskPH en Linux (AppImage + dependencias + regla udev).
# Uso: bash linux/install.sh [opciones]
set -euo pipefail

USER_MODE=0
DEPS_ONLY=0
SKIP_UDEV=0
PREFIX=""
APPIMAGE=""
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

usage() {
    cat <<'USO'
Uso: bash linux/install.sh [opciones]

  --user            Instalar en ~/.local en vez de /usr/local (sin sudo).
  --deps-only       Solo instalar las dependencias del sistema.
  --prefix DIR      Directorio de instalación (por defecto /usr/local o ~/.local).
  --appimage PATH   AppImage a instalar (por defecto el de linux/out).
  --skip-udev       No instalar la regla udev para el móvil.
  --help            Mostrar esta ayuda.
USO
}

while [ $# -gt 0 ]; do
    case "$1" in
        --user) USER_MODE=1 ;;
        --deps-only) DEPS_ONLY=1 ;;
        --skip-udev) SKIP_UDEV=1 ;;
        --prefix) shift; PREFIX="${1:-}" ;;
        --appimage) shift; APPIMAGE="${1:-}" ;;
        --help|-h) usage; exit 0 ;;
        *) echo "Opción desconocida: $1" >&2; usage; exit 2 ;;
    esac
    shift
done

if [ "$USER_MODE" -eq 1 ]; then
    PREFIX="${PREFIX:-$HOME/.local}"
    DESKTOP_DIR="$HOME/.local/share/applications"
    ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
else
    PREFIX="${PREFIX:-/usr/local}"
    DESKTOP_DIR="/usr/share/applications"
    ICON_DIR="/usr/share/icons/hicolor/256x256/apps"
fi

SUDO=""
if [ "$(id -u)" -ne 0 ]; then
    if command -v sudo >/dev/null 2>&1; then
        SUDO="sudo"
    elif [ "$USER_MODE" -eq 1 ] || [ "$DEPS_ONLY" -eq 1 ]; then
        echo "Se necesita sudo para instalar dependencias del sistema." >&2
        exit 1
    fi
fi

install_deps() {
    echo "==> Instalando dependencias del sistema"
    if command -v apt-get >/dev/null 2>&1; then
        $SUDO apt-get update
        # adb existe como 'adb' en Ubuntu reciente y como 'android-tools-adb' en Debian.
        if ! $SUDO apt-get install -y --no-install-recommends adb 2>/dev/null; then
            $SUDO apt-get install -y --no-install-recommends android-tools-adb
        fi
        $SUDO apt-get install -y --no-install-recommends \
            libgtk-3-0 libayatana-appindicator3-1 libx11-6 libwayland-cursor0 \
            libxkbcommon0 libdbus-1-3 libfuse2 xdg-utils playerctl pulseaudio-utils
    elif command -v dnf >/dev/null 2>&1; then
        $SUDO dnf install -y android-tools gtk3 libappindicator-gtk3 \
            libX11 libwayland-client libxkbcommon dbus-libs fuse xdg-utils \
            playerctl pulseaudio-utils
    elif command -v pacman >/dev/null 2>&1; then
        $SUDO pacman -S --needed --noconfirm android-tools gtk3 libappindicator-gtk3 \
            libx11 wayland libxkbcommon dbus fuse2 xdg-utils playerctl pulseaudio
    else
        echo "Gestor de paquetes no reconocido; instala a mano: GTK3, appindicator, X11/Wayland, adb, playerctl." >&2
    fi
}

install_deps

if [ "$DEPS_ONLY" -eq 1 ]; then
    echo "Dependencias instaladas."
    exit 0
fi

if [ -z "$APPIMAGE" ]; then
    APPIMAGE="$(find "$SCRIPT_DIR" -maxdepth 2 -name '*AppImage' -type f -print -quit 2>/dev/null || true)"
fi
if [ -z "$APPIMAGE" ] || [ ! -f "$APPIMAGE" ]; then
    echo "No encontré el AppImage. Constrúyelo con bash linux/build-appimage.sh o pasa --appimage RUTA." >&2
    exit 1
fi

echo "==> Instalando AppImage en $PREFIX"
mkdir -p "$PREFIX/bin" "$DESKTOP_DIR" "$ICON_DIR"
install -m 0755 "$APPIMAGE" "$PREFIX/bin/DeskPH.AppImage"
ln -sfn "$PREFIX/bin/DeskPH.AppImage" "$PREFIX/bin/streamdeck-studio"
install -m 0644 "$SCRIPT_DIR/../desktop/assets/icon.png" "$ICON_DIR/streamdeck-studio.png"

cat > "$DESKTOP_DIR/streamdeck-studio.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=DeskPH
Comment=Panel táctil para PC (Huawei Y6 por USB)
Exec=$PREFIX/bin/streamdeck-studio
Icon=streamdeck-studio
Categories=Utility;
Terminal=false
DESKTOP

if command -v update-desktop-database >/dev/null 2>&1; then
    $SUDO update-desktop-database "$DESKTOP_DIR" 2>/dev/null || true
fi

install_udev_rule() {
    echo "==> Configurando permisos USB para el móvil"
    local ids=""
    if command -v lsusb >/dev/null 2>&1; then
        ids="$(lsusb | awk 'tolower($0) ~ /huawei/ {
            for (i = 1; i <= NF; i++)
                if ($i ~ /^[0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F]:[0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F]$/) {
                    print $i; exit
                }
        }' | head -n 1)"
    fi
    if [ -z "$ids" ]; then
        local dev vid pid
        for dev in /sys/bus/usb/devices/*; do
            [ -r "$dev/idVendor" ] || continue
            vid="$(tr -d '\n' < "$dev/idVendor")"
            pid="$(tr -d '\n' < "$dev/idProduct" 2>/dev/null || true)"
            if [ "$vid" = "12d1" ] && [ -n "$pid" ]; then
                ids="$vid:$pid"
                break
            fi
        done
    fi

    local rule
    if [ -n "$ids" ]; then
        local vid="${ids%%:*}" pid="${ids##*:}"
        echo "    Dispositivo detectado: $vid:$pid"
        rule="SUBSYSTEM==\"usb\", ATTR{idVendor}==\"$vid\", ATTR{idProduct}==\"$pid\", MODE=\"0666\", GROUP=\"plugdev\""
    else
        echo "    Móvil no conectado: uso regla genérica de Huawei (12d1)."
        rule="SUBSYSTEM==\"usb\", ATTR{idVendor}==\"12d1\", MODE=\"0666\", GROUP=\"plugdev\""
    fi
    printf '%s\n' "$rule" | $SUDO tee /etc/udev/rules.d/51-huawei-adb.rules >/dev/null
    if command -v udevadm >/dev/null 2>&1; then
        $SUDO udevadm control --reload-rules || true
        $SUDO udevadm trigger || true
    fi
}

if [ "$USER_MODE" -eq 0 ] && [ "$SKIP_UDEV" -eq 0 ]; then
    install_udev_rule
elif [ "$USER_MODE" -eq 1 ]; then
    echo "==> Modo usuario: omito la regla udev (necesita root). Ejecuta sin --user para instalarla."
fi

echo
echo "Instalación terminada. Ejecuta: streamdeck-studio"
echo "Conecta el móvil por USB y comprueba: adb devices"
echo "Si el móvil pide autorizar depuración USB, acéptala una vez."
