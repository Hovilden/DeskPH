# Diseño — estética Crimson, visualizador de audio, paneles y carga (2026-12-10)

## Intento

Acercar DeskPH al lenguaje visual y a las capacidades de personalización de
Crimson.Hov sin convertirlo en otra app: marco de contenido oscuro, superficies
planas, radios chicos, densidad, animaciones cortas, perfiles de superficie,
paneles ajustables y un widget de sonido reactivo en tiempo real. También
corregir el slider de brillo y añadir el loader de Uiverse al cambiar de página
en el móvil.

## Decisiones del usuario

- Aprobó la propuesta completa.
- El visualizador de sonido debe consumir **poco**: usar el nivel de audio del
  sistema (peak) y generar las barras en el cliente, no captura/FFT completa.
- Se mantiene el modo oscuro; no se implementa tema claro.
- El widget de sonido es el widget extra permitido; no se añaden chat, puntos,
  macros ni otras funciones de Crimson.

## Lectura de Crimson.Hov v091.6

- Estructura: chrome de ventana + sidebar + panel de contenido interior.
- Fondo `#16161a`, tarjetas `#1f1f24`, bordes `#29292e`, texto `#e6e6e6`.
- Radios: control 4 px, panel 5 px, tarjeta 6 px, modal 8 px; marco de contenido
  8–12 px de separación y 8–10 px de radio.
- Manrope, etiquetas compactas en mayúsculas, densidad alta.
- Sidebar colapsable (216 → 56 px), transiciones de 0.3 s.
- Perfiles de superficie: original, rosewood, ember, forest, abyss, amber,
  creeper, midnight (además del acento).
- Animaciones: menús 0.16 s, modales 0.24 s, submenús, barra activa y acordeones.
- Rítmica: 8 estilos, 4 modos de color, barras, sensibilidad, suavizado, picos,
  luces y fondo. Es una referencia estética, no se porta la captura WASAPI.

## Objetivos

### 1. Estética Crimson en el editor

- Envolver centro + inspector en `#content-frame`: panel interior redondeado de
  10 px, borde de 1 px, fondo de chrome alrededor y sidebar sobre el chrome.
- Reducir radios globales: `--r-sm 4`, `--r-md 6`, `--r-lg 8`, `--r-xl 10`.
- Superficies planas y bordes finos; quitar gradientes y halos fuertes de los
  paneles, dejando el acento solo para estados y detalles.
- Ajustar tipografía/espaciado a Manrope denso tipo Crimson.
- Perfiles de superficie oscuros: `crimson` (por defecto), `rosewood`, `ember`,
  `forest`, `abyss`, `midnight`. Cambian fondo/chrome/paneles/líneas; el acento
  sigue siendo independiente. Se aplican al editor y al móvil.
- Animaciones cortas: acordeones de la paleta, menús, pestañas de Ajustes,
  fila activa de página, modales y transición de página.

### 2. Paneles ajustables

- Sidebar e inspector con ancho variable mediante separadores arrastrables
  (ratón), límites 190–360 px y 240–420 px.
- Botones en la barra superior para colapsar/expandir cada panel; el estado y
  los anchos se guardan en `localStorage`.
- En ventanas angostas se puede colapsar manualmente; no se fuerza un layout
  distinto.

### 3. Widget de sonido

- Nuevo tipo `sound` (3×1 por defecto) en Multimedia.
- Visualizador reactivo al **peak del dispositivo de audio por defecto**
  (`IAudioMeterInformation` de Windows), sin captura de flujo ni FFT.
- Estilos: Barras, Espejo, Onda, Círculo y Puntos.
- Configuración: modo de color (acento, degradado, arcoíris), número de barras
  (16/24/32/48), sensibilidad y suavizado.
- El PC calcula el peak en un hilo ligero; el móvil recibe mensajes pequeños
  `{"type":"audio","peak":...}` a ~10 Hz y dibuja en un `SoundView` nativo a
  ~30 fps. El editor dibuja el mismo comportamiento en un canvas.
- Sin audio: barras en reposo con un pulso mínimo, sin bloquear la UI.

### 4. Brillo estable y en vivo

- Slider de 1 % con pista rellena de acento, valor estable en un badge.
- Al arrastrar se envía un mensaje ligero `{"type":"brightness","value":...}` al
  móvil (~8–10 Hz), sin reenviar la configuración completa.
- Al soltar se guarda y se envía la configuración completa. Así el brillo no
  salta al final ni se pierde el valor.

### 5. Loader Uiverse

- Adaptar el loader `proud-octopus-27` a CSS propio en el editor y a una vista
  nativa en Android. Se muestra al cambiar de página en el móvil y en la vista
  previa del PC durante ~400 ms, con pulso de opacidad. Sin bloquear toques.
- Mantener el crédito solicitado en el CSS/HTML y en la clase Java.

## No objetivos

- No se implementa captura WASAPI por aplicación, mezclador de audio, chat,
  puntos, macros, alertas ni escenas de Crimson.
- No se añade tema claro.
- No se cambia el protocolo de configuración; solo se añaden mensajes pequeños
  de audio/brillo y campos opcionales de ajustes.

## Diseño técnico

- `Settings`: `theme_profile: String` (default `crimson`). Saneado a la lista.
- `WidgetView`: expone `options` (JSON) además de `options_text`.
- `preview::default_options("sound")` y plantilla `sound` 3×1.
- `audio_meter.rs` (Windows): hilo con COM/`IAudioMeterInformation`, publica
  peak en un `AtomicU32`; en otras plataformas devuelve 0.
- `Snapshot.audio_peak` y comando `get_audio_peak`.
- Bridge: loop de 100 ms; telemetría completa cada 1 s, audio cada ~100 ms,
  brillo en vivo al recibir el canal. Mantiene `pending` correcto.
- Android: `DeckState.audioPeak`, `DeckState.liveBrightness`; `DeckService`
  maneja `audio` y `brightness`; `MainActivity` aplica brillo; `SoundView` dibuja.
- `SkeletonLoaderView` nativo y overlay HTML en el editor.
- Perfiles: variables CSS por `body[data-profile]`; Android `Theme` adapta las
  superficies de las tarjetas.

## Verificación

- `node --check`, `cargo check`, `cargo build --release`, APK.
- Editor: marco/radios/perfiles, paneles arrastrables y colapsables, animaciones,
  loader, slider de brillo estable y en vivo, widget de sonido reaccionando.
- Móvil: brillo en vivo, visualizador con audio, loader al cambiar de página,
  perfiles y radios Crimson.
- Regenerar ZIP final con exe/APK y `config.json` saneado.
