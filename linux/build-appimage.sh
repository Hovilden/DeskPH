#!/usr/bin/env bash
# Construye DeskPH-x86_64.AppImage desde el código fuente.
# Uso: bash linux/build-appimage.sh [directorio-de-salida]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:-$ROOT/linux/out}"
APPDIR="$ROOT/linux/AppDir"

echo "==> Compilando DeskPH (release)"
cargo build --release --manifest-path "$ROOT/desktop/Cargo.toml"

echo "==> Preparando AppDir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" \
         "$APPDIR/usr/share/applications" \
         "$APPDIR/usr/share/icons/hicolor/256x256/apps"

install -m 0755 "$ROOT/desktop/target/release/streamdeck-studio" \
                "$APPDIR/usr/bin/streamdeck-studio"
install -m 0644 "$ROOT/desktop/assets/icon.png" \
                "$APPDIR/usr/share/icons/hicolor/256x256/apps/streamdeck-studio.png"

cat > "$APPDIR/usr/share/applications/streamdeck-studio.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=DeskPH
Comment=Panel táctil para PC (Huawei Y6 por USB)
Exec=streamdeck-studio
Icon=streamdeck-studio
Categories=Utility;
Terminal=false
DESKTOP

cat > "$APPDIR/AppRun" <<'APPRUN'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="$HERE/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$HERE/usr/bin/streamdeck-studio" "$@"
APPRUN
chmod +x "$APPDIR/AppRun"

echo "==> Generando AppImage"
TOOL="${APPIMAGETOOL:-}"
if [ -z "$TOOL" ]; then
    if command -v appimagetool >/dev/null 2>&1; then
        TOOL="$(command -v appimagetool)"
    else
        TOOL="$ROOT/linux/appimagetool-x86_64.AppImage"
        if [ ! -x "$TOOL" ]; then
            curl -fL --retry 3 \
                -o "$TOOL" \
                https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-x86_64.AppImage
            chmod +x "$TOOL"
        fi
    fi
fi

mkdir -p "$OUT"
APPIMAGE="$OUT/DeskPH-x86_64.AppImage"
# APPIMAGE_EXTRACT_AND_RUN evita depender de FUSE dentro de contenedores.
APPIMAGE_EXTRACT_AND_RUN=1 "$TOOL" "$APPDIR" "$APPIMAGE"
chmod +x "$APPIMAGE"
echo "Listo: $APPIMAGE"
