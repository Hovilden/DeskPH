# Fase 2 — Páginas, grid y widgets (Android)

Fecha: 2026-12-04
Estado: implementado, compilado, instalado y probado en el Huawei Y6.

## Resumen

Se sustituyó el panel plano de 4 tiles por un sistema de páginas con grid
configurable, navegación, orientación dinámica y widgets nativos. La app sigue
siendo Java nativo (sin WebView ni librerías externas), con `minSdk 22` y el
paquete `com.lolmy.streamdeck`.

## Cambios principales

### Modelo y estado

- `Page.java`: página con `id`, `name`, `landscape[]` y `portrait[]`. Si una
  orientación no tiene widgets se usa la otra para no dejar la pantalla vacía.
- `Widget.java`: refleja el esquema Rust (`id`, `type`, `x`, `y`, `w`, `h`,
  `label`, `icon`, `metric`, `color`, `action`, `options`).
  - `options` puede venir como objeto o como string (el editor Rust guarda
    notas/texto/temporizador como string). Para temporizadores se interpreta
    ese string como minutos.
- `DeckState.java`:
  - Parsea el mensaje `config` completo: `settings`, `pages` y `tiles`.
  - Guarda `orientation` normalizada a `"landscape"`, `"portrait"` o `"auto"`.
  - Si no hay `pages` (o está vacío), genera una página de respaldo desde
    `tiles`, conservando los tipos legacy (`opencode`, `media`, `system`,
    `controls`, `app`).
  - Mantiene historial circular de 90 muestras de CPU/GPU/RAM para las
    gráficas; la telemetría sigue actualizando la carátula de medios.
  - Las listas se publican inmutables y `configVersion` avisa a la Activity.

### UI y layout

- `GridPageLayout.java` (ViewGroup nativo): rejilla **6×4 en horizontal** y
  **4×6 en vertical**; coloca cada widget por `x/y/w/h` con celdas y separación
  de 4 dp. Los widgets fuera de rango se ajustan al borde.
- `WidgetView.java`: renderizador de widgets:
  - `clock`: hora y fecha locales.
  - `stat`: CPU, GPU, RAM, disco, red, clima, uptime, tokens/modelo/estado de
    OpenCode, batería del móvil y `media.volume` (leído con CoreAudio).
  - `chart`: sparkline de CPU/GPU/RAM con el historial de `DeckState`.
  - `media`, `opencode`, `controls`, `app`, `system`: delegan en `TileView`
    para reutilizar la lógica existente. Si `media`/`opencode` ocupan una sola
    fila se usa una variante compacta para evitar recortes.
  - `notes` y `text`: texto desde `options` (string u objeto).
  - `timer`: temporizador local; tocar inicia/pausa, mantener pulsado
    reinicia. El estado se conserva por id al cambiar de página.
  - `processes`: lista de procesos principales con CPU.
- `MainActivity.java`:
  - Barra superior con hora, nombre de página, estado del PC y batería.
  - Indicador de páginas con puntos (activo en color acento).
  - Navegación por swipe horizontal y por teclas de volumen (arriba/anterior,
    abajo/siguiente).
  - Aplica `settings.orientation`: `landscape` → sensor landscape,
    `portrait` → sensor portrait, `auto` → full sensor.
  - Reconstruye el grid al cambiar configuración u orientación, conservando la
    página actual por id.
  - Fondo `bg_landscape` o `bg_portrait` según la orientación real.
- `TileView.java`: ahora acepta también `Widget`; se ajustaron las filas de
  `system` y `controls` a pesos verticales para que quepan en celdas pequeñas.
- `DeckService.java`: pasa el objeto `config` completo a `DeckState`.
- `res/layout/activity_main.xml`: barra superior, host del grid, mensaje de
  espera/página vacía e indicador de páginas.

## Compatibilidad de protocolo

- Mensaje v2 esperado:
  ```json
  {"type":"config","settings":{"orientation":"landscape"},"pages":[...],"tiles":[...]}
  ```
- Si `pages` no existe, se usa `tiles`. El resto de la conexión USB, `hello`,
  `ping`, `telemetry` y el envío de acciones por id no cambia.
- `system` se mantiene como tipo soportado porque las páginas por defecto del
  escritorio lo usan.

## Compilación

Comando ejecutado:

```powershell
cd android-app
.\gradlew.bat clean assembleDebug
```

Resultado: **BUILD SUCCESSFUL**.

APK generado:

```
android-app/app/build/outputs/apk/debug/app-debug.apk
```

El APK se instaló con `adb install -r` y se probaron las 5 páginas, el swipe, las acciones y la carátula del reproductor en el Y6.

`lintDebug` también termina correctamente; solo queda el aviso preexistente
`ExpiredTargetSdkVersion` (`targetSdk 28`, intencional para el Android 5.1 del
Y6) y warnings de i18n/iconos. No hay errores de API nueva ni de recursos.

## Limitaciones conocidas

- La carátula depende del reproductor; GSMTC puede no exponerla en algunas apps.
- El volumen se lee con CoreAudio y puede mostrar `—` si no hay un dispositivo de salida activo.
- El estado del temporizador vive en memoria: sobrevive cambios de página y de
  orientación, pero se reinicia si se reinicia el proceso de la app.
- La página de respaldo legacy se limita a una sola página.
- No se modificó `desktop/` ni `pc-agent/`.
