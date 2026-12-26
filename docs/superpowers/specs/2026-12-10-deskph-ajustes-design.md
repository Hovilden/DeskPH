# Diseño — ajustes de OBS, editor, calendario, cuadrícula, brillo e iconos (2026-12-10)

## Intento

Cerrar una ronda de pulido de DeskPH: widgets OBS más útiles y configurables,
calendario legible y centrado, editor más limpio (menú de página, posición,
iconos, sin clic derecho ni textos sueltos), cuadrícula y brillo ajustables,
y una identidad visual uniforme en Windows y Android.

## Decisiones del usuario

- **Todo negro, incluidas las esquinas.** No se usa margen transparente ni se
  muestra el fondo del lanzador. El marco negro sigue siendo opaco; el
  redondeo se aplica al contenido y al propio marco (24 dp) sin transparencia.
- El resto de la propuesta fue aprobado: OBS con Transmisión, Grabación,
  Fuente de audio, Fuentes y Escena; cuadrícula editable; brillo desde el PC;
  menú ⋯ de página; iconos con GIF; calendario centrado; sin “Extra” al añadir
  widgets; sin textos “OpenCode…” ni “Acción ejecutada…”; sin clic derecho;
  iconos de Windows/Android unificados.

## Objetivos

- Widgets OBS: `obs_stream` (alterna emisión), `obs_record` (alterna
  grabación), `obs_audio` (mutea/desmutea una entrada elegida), `obs_source`
  (muestra/oculta una fuente elegida de la escena actual) y `obs_scene`
  (cambia a una escena elegida; vacío = siguiente). El editor muestra selects
  con las escenas/entradas/fuentes reales de OBS y estado en vivo.
- Calendario Android: título del mes centrado; vista de día con día, día de la
  semana y mes centrados y con tamaño proporcional al widget (mínimo legible).
- Añadir widget: se busca el mayor hueco libre y se reduce el widget a ese
  tamaño; nunca se crea una página “Extra”. Si la página está llena, se avisa.
- Editor: menú ⋯ junto al nombre de página con Duplicar/Eliminar; botones de
  posición en cruz y tamaño por filas etiquetadas; botones de icono con vista
  previa; sin menú contextual del navegador.
- Cuadrícula: ajustes independientes para horizontal y vertical (3–10 columnas,
  2–8 filas), aplicados en PC y Android; al cambiar se recolocan los widgets.
- Brillo: ajuste 10–100 % en Apariencia; Android aplica brillo de ventana y el
  atenuado automático lo restaura al despertar.
- Iconos: bandeja, barra de tareas, acceso directo (icono del exe) y launcher
  Android generados desde el mismo `icon-source.png`. GIF animado admitido en
  iconos personalizados (desktop y Android vía `android.graphics.Movie`).

## No objetivos

- No se añaden permisos de sistema para cambiar el brillo global de Android;
  se usa el brillo de la ventana de DeskPH.
- No se soportan GIF en widgets de imagen (siguen siendo JPEG estático).
- No se reordena el protocolo PC↔móvil; solo se amplían `settings` y `obs`.
- No se cambia el diseño del icono, solo se unifica su uso.

## Restricciones

- El móvil es un Huawei Y6 con Android 5.1 (API 22): no hay
  `AnimatedImageDrawable`; los GIF se animan con `Movie` y un `View` propio.
- La cuadrícula vive en Rust (preview, saneado, mover/redimensionar), en el
  frontend (CSS/medidas) y en Android (`GridPageLayout` y `DeckState`).
- OBS se consulta por polling cada 3 s; audio y fuentes añaden peticiones
  (`GetInputList`, `GetInputMute`, `GetSceneItemList`).

## Enfoques considerados

1. **Elegido — extender las capas actuales**: nuevos campos en `Settings`,
   nuevas consultas/acciones en `obs.rs`, selects en el editor, telemetría
   ampliada y widgets nativos Android. Mantiene el modelo y el protocolo.
2. Reutilizar el campo `options` como texto libre: menos UI, pero el usuario
   tendría que escribir nombres exactos; peor experiencia y frágil.
3. Crear un protocolo OBS aparte desde el frontend: duplicaría autenticación y
   conexión; se descarta.

## Diseño

### OBS

- `ObsStatus` añade `audio_inputs: [{name, muted}]` (solo entradas cuyo
  `GetInputMute` responde) y `scene_items: [{name, enabled}]` de la escena
  actual. El snapshot los expone como `obs.audioInputs` y `obs.sceneItems`.
- `actions::execute_obs` maneja los nuevos tipos leyendo `options` (texto):
  `obs_audio` → `ToggleInputMute`; `obs_source` → busca `sourceName` en la
  escena actual y `SetSceneItemEnabled` con el valor inverso; `obs_scene`
  conserva “vacío = siguiente”.
- `preview.rs` muestra estado y detalle por tipo; en el editor hay un bloque
  OBS con `<select>` (escena, entrada o fuente) y botón de actualizar.
- Android `buildObs`/`updateObs`: etiqueta, valor (EN VIVO/OFF, REC/OFF,
  MUTE/SONIDO, VISIBLE/OCULTA, escena), detalle con el nombre elegido.
- El widget `obs_vcam` deja de ofrecerse en la paleta; se mantiene por
  compatibilidad con configs antiguas.

### Calendario

- Android: título del mes centrado; cuadrícula centrada con márgenes
  proporcionales; vista de día con texto secundario a `max(11sp,
  min(w,h)*0.085)` y posiciones centradas.
- Desktop: título centrado y cuadrícula centrada verticalmente.

### Añadir widget

- `free_slot_fit` prueba tamaños desde el preferido hasta 1×1, elige el de
  mayor área que quepa y coloca el widget en ese hueco. Si no hay ninguno,
  devuelve error y el frontend muestra “No hay espacio en esta página”.
- Duplicar widget usa el mismo criterio.

### Editor

- Menú de página: botón ⋯ en la cabecera PÁGINA; menú con Duplicar/Eliminar;
  se retiran los botones sueltos de la izquierda y la fila de la derecha.
- Posición: cruz de flechas en cuadrícula 3×3; tamaño: dos filas “ANCHO −/+”
  y “ALTO −/+”, con el tamaño actual visible en la metadata.
- Icono: vista previa + “Elegir icono”/“Quitar”; textos de ayuda y aceptación
  de `.gif` hasta 3 MB (se guarda el GIF original como data URL).
- Se elimina `#agent-status` y la asignación de “Acción ejecutada” en el
  bridge. `contextmenu` se cancela globalmente.

### Cuadrícula y brillo

- `Settings`: `grid_landscape_columns`, `grid_landscape_rows`,
  `grid_portrait_columns`, `grid_portrait_rows` (por defecto 6/4 y 4/6) y
  `brightness` (10–100, por defecto 100).
- `preview::grid_size(settings, landscape)` y todos los usos pasan a leer los
  ajustes. Al cambiar la cuadrícula, se compactan/recolocan los widgets.
- Android `Theme`/`DeckState` leen estos campos; `GridPageLayout` usa las
  dimensiones configuradas. `DeckState.layoutTiles` también.
- Brillo: `set_brightness` guarda y envía; Android aplica
  `window.screenBrightness` (0.1–1.0) y el atenuado usa 0.05 temporalmente.

### Iconos

- `icon-source.png` es el master; se regeneran `icon.ico`, `icon.png`,
  `tray-simple.png`, iconos Tauri y mipmaps Android. La bandeja usa el mismo
  icono de la app (32/64 px).
- GIF: `pick_custom_icon` acepta `.gif`, valida y guarda
  `data:image/gif;base64,…`; el desktop lo anima con `<img>`. Android usa un
  `GifIconView` con `Movie` en los mismos puntos donde hoy usa
  `decodeSmallIcon`.

## Decisiones del constructor

- El marco exterior se mantiene negro y opaco; para que el redondeo se vea, el
  **contenido** se recorta con `RoundedFrameLayout` (24 dp) en lugar de confiar
  en `clipToOutline`, que falla en este ROM Android 5.1.
- Los GIF se decodifican con un `GifDecoder` Java puro y se dibujan fotograma a
  fotograma; `android.graphics.Movie` provocó un SIGSEGV en el Y6.
- `obs_audio` y `obs_source` actúan sobre una entrada/fuente concreta elegida
  en el editor; `obs_source` usa la escena actual de OBS.
- La cuadrícula admite 3–10 columnas y 2–8 filas por orientación. Al cambiarla,
  los widgets se recolocan o reducen para no salir del lienzo.
- El brillo se aplica como `screenBrightness` de la ventana (no requiere
  permisos del sistema) y el atenuado automático usa 0.05 temporalmente.

## Verificación

- `node --check`, `cargo check`, `cargo build --release`, `gradlew assembleDebug`.
- Probar en OBS real: escena fija, audio mute/unmute, fuente visible/oculta,
  stream/record sin iniciar emisión real (solo comprobar errores/estado).
- En el móvil: calendario (mes y día), cuadrícula nueva, brillo, borde negro
  redondeado, GIF de icono, widgets OBS y menú de página.
- Regenerar ZIP final con exe/APK y `config.json` saneado.
