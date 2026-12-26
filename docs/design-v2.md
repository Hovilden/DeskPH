# Stream Deck Studio — Diseño v2 (Rust + Slint)

Fecha: 2026-12-06
Estado: Fase 2 implementada + extras (checklist, pomodoro, temperatura CPU real y arrastre nativo).
Dispositivo: Huawei Y6 SCL-L03, Android 5.1.1, 720×1280, 1 GB RAM, sin root.
PC: Windows 11, Ryzen 5 5500, 16 GB RAM, GTX 1650 SUPER.

## 1. Intención

Convertir el Huawei Y6 en un panel táctil dedicado al PC, con una **app de escritorio nativa en Rust + Slint** que sustituya al agente Node y al panel web. La app debe ser visible como una aplicación de Windows, no una URL, y el móvil debe funcionar en horizontal.

## 2. Objetivos

- App de escritorio Rust + Slint, ventana nativa, bandeja y arranque con Windows.
- Editor visual de tiles y vista previa en vivo.
- Telemetría del PC: CPU, GPU, RAM, disco, temperaturas, OpenCode y medios.
- Acciones: apps/URLs/comandos, volumen, mute, bloquear y suspender.
- Panel Android nativo en horizontal, con los mismos tiles.
- Comunicación USB con `adb forward`, sin web ni Wi-Fi.
- Base extensible para páginas, grid y widgets de Fase 2.

## 3. No objetivos

- Panel web o servidor HTTP accesible desde el móvil.
- Cuenta en la nube, telemetría propia o dependencia de servicios externos.
- ROM alternativo o root.
- Cambiar el logo/animación de arranque de Huawei.
- Copiar los 151 widgets de PhoneBox.

## 4. Por qué Rust + Slint

- Nativo y ligero, como AudioCallH; sin Chromium ni WebView.
- Un solo ejecutable; bajo consumo de RAM.
- La UI de Slint permite una ventana propia y una vista previa.
- Se descartaron Tauri/Electron por usar WebView/Chromium y WPF por el coste del editor y el stack .NET.
- El agente Node se conserva solo como referencia/fallback; no se ejecuta junto a la app Rust.

## 5. Arquitectura actual (Fase 2)

```
[desktop/ Rust + Slint]
  ui.rs        Editor de páginas/widgets, vista previa, bandeja, callbacks
  ui/app.slint Interfaz del editor y preview 6×4 / 4×6
  bridge.rs    ADB forward, TCP cliente, config/telemetría
  telemetry    sysinfo + nvidia-smi + LHM opcional + OpenCode + GSMTC + clima
  actions.rs   Apps, URLs, shell, teclas, volumen, bloqueo, suspensión
  adb.rs       Dispositivo, forward, lanzar app, batería
  config.rs    Páginas, widgets, ajustes, acciones, persistencia JSON v2
  startup.rs   Acceso de inicio de Windows
  windows_media.rs  GSMTC, carátula, volumen y teclas multimedia

[USB] adb forward tcp:8765 tcp:8765
[android-app/ Java] MainActivity + DeckService + DeckState
                    GridPageLayout + WidgetView + TileView
```

- El PC es cliente TCP; la app Android escucha en `127.0.0.1:8765`.
- La app Android envía `hello`, `ping` y `action`; el PC envía `config` y `telemetry`.
- Las acciones se resuelven en el PC por `id`; el móvil no ejecuta comandos.
- La configuración actual usa `pc-agent/config.json` para conservar los tiles existentes.

## 6. Fase 1 entregada

- App Rust release con ventana, editor, bandeja y autostart.
- Vista previa horizontal 640×360 con los tiles actuales.
- Telemetría real: CPU, GPU (temp/uso), RAM, disco, OpenCode, medios.
- Controles de medios, volumen, mute, bloquear y suspender.
- Tiles de app/URL/comando configurables desde el PC, con etiqueta, icono, ancho y visibilidad.
- App Android en `sensorLandscape`, con layout de 4 columnas y tiles compactos; todo el panel cabe en 1280×720.
- El acceso de inicio y el escritorio apuntan al ejecutable release; se retiró el acceso del agente Node.

## 7. Fase 2 — entregada

- Modelo `Page { id, name, portrait[], landscape[] }` con widgets `x/y/w/h`.
- Grid de 4×6 vertical y 6×4 horizontal; widgets de 1–N celdas.
- Editor con selección de página, crear, duplicar, renombrar y eliminar.
- Añadir/eliminar widgets, mover y redimensionar con flechas; página **Extra** automática si no hay hueco.
- Vista previa con orientación vertical/horizontal y datos en vivo.
- Plantillas: Inicio, Sistema, Música, Apps, OpenCode y Enfoque.
- Widgets:
  - Sistema: resumen, gráficas CPU/GPU/RAM/red, procesos, temperaturas.
  - Medios: now playing, carátula, controles, volumen.
  - OpenCode: sesión, modelo, tokens, estado.
  - Acciones: app/URL/comando y controles del sistema.
  - Día a día: reloj, clima, notas, temporizador, **checklist**, **pomodoro** y texto.
  - Batería/uptime y métricas de OpenCode.
- Apariencia: se aplica el fondo horizontal/vertical actual; falta el editor de acento/opacidad/tipografía.
- Protocolo v2: `config` con páginas, ajustes y widgets; el móvil conserva compatibilidad con `tiles`.
- El editor alterna la orientación de la vista previa; el móvil elige el layout según la orientación configurada.

La ventana usa una barra de título propia (`no-frame`) con arrastre, minimizar,
maximizar y cerrar a la bandeja. El arrastre se implementa en cliente: al pulsar
la barra se guarda la posición de la ventana y del cursor, y en cada movimiento se
actualiza `window.set_position`; no depende de `WM_NCLBUTTONDOWN` ni del marco nativo.

El lienzo permite arrastrar widgets y redimensionarlos desde una esquina roja;
los separadores laterales permiten ajustar el ancho de los paneles con el ratón.

## 7.1 Extras entregados (2026-12-06)

- Arrastre de ventana sin marco corregido con posición de ventana + cursor.
- Campos de texto (`TextInput`) centrados verticalmente.
- Temperatura CPU real: LibreHardwareMonitor 0.9.6 + PawnIO, web server local
  `127.0.0.1:8085`, tarea programada `StreamDeckCPU` al iniciar sesión. Verificada
  en escritorio y Android (p. ej. Ryzen 5 5500, 49–57 °C).
- Widget **Checklist**: elementos separados por `|` o saltos de línea; se marcan
  en el móvil y el estado se guarda en `SharedPreferences`.
- Widget **Pomodoro**: 25/5 minutos configurable (`25|5`), fases trabajo/descanso,
  pausa al tocar y reinicio con pulsación larga.
- Página **Enfoque** de serie con checklist, pomodoro, notas, reloj, timer y controles.
- La lista de páginas del editor admite seis páginas sin recortes y sigue siendo
  desplazable.

Pendiente: editor visual de apariencia, OBS, Smart Stack, macros de teclas y
mezclador de audio por aplicación.

## 8. Seguridad

- Sin web en el móvil; solo USB.
- `adb forward` a loopback.
- El móvil manda IDs; el PC resuelve acciones.
- Las credenciales de OpenCode se leen del servicio local; no se envían al móvil.
- No se ejecutan comandos arbitrarios desde el teléfono.

## 9. Riesgos

- `adbd` antiguo: el bridge reconecta y relanza la app si se cae.
- GSMTC puede no dar carátula en algunos reproductores; el resto de medios funciona.
- CPU temp depende de LHM/PawnIO en Ryzen; requiere aceptar una vez la instalación
  de PawnIO y dejar la tarea `StreamDeckCPU` activa.
- El Y6 tiene poca RAM; la app Android usa vistas nativas y sin WebView.
- La batería del Y6 está siempre enchufada; vigilar hinchazón/temperatura.

## 10. Criterio de aceptación de Fase 2

- 6 páginas configurables con grid y widgets redimensionables.
- Editor nativo con vista previa y guardado/envío al móvil.
- Al menos 15 widgets útiles funcionando con datos reales.
- Layout vertical y horizontal.
- Sin regresiones en la conexión USB ni en la autonomía del móvil.
