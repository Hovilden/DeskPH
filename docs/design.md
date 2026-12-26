# Huawei Y6 Stream Deck — Diseño

Fecha: 2026-12-04
Estado: aprobado por el usuario (enfoque y alcance)
Dispositivo: Huawei Y6 SCL-L03, Android 5.1.1 (EMUI 3.1), 720x1280, 1 GB RAM, bootloader bloqueado.
PC: Windows 11, Ryzen 5 5500, 16 GB RAM, GTX 1650 SUPER.

## 1. Intención

Convertir el Huawei Y6 en un panel táctil dedicado (stream deck) que muestre el estado del PC y permita controlar aplicaciones, música y el estado de OpenCode. Debe ser nativo, ligero, conectado solo por USB, con bajo consumo y arranque automático.

## 2. Objetivos

- App Android nativa (Java, sin WebView) a pantalla completa, con la imagen elegida por el usuario de fondo.
- Agente en el PC (Node.js/TypeScript) que recolecta métricas y ejecuta acciones.
- Comunicación por USB con `adb forward`, sin Wi-Fi ni servidores expuestos a la red.
- Tiles configurables desde el PC: sistema, OpenCode (solo lectura), música, apps y controles.
- Modo kiosco: inicio automático, pantalla encendida, sin bloqueo, resistente a desconexiones.
- Debloat reversible y scripts de restauración.

## 3. No objetivos

- Enviar prompts a OpenCode desde el móvil (solo estado).
- Cambiar el logo o la animación de arranque de Huawei (requiere root).
- Instalar un ROM alternativo (bootloader bloqueado).
- Exponer el panel por Wi-Fi o LAN.
- Permitir shell arbitrario desde el móvil.

## 4. Anti-objetivos

- Que el móvil se vuelva lento o inestable por un debloat agresivo.
- Que la app consuma batería o RAM innecesaria.
- Que un comando del móvil pueda ejecutar cualquier cosa en el PC.

## 5. Restricciones

- Android 5.1.1 / API 22; sin runtime permissions modernas.
- 1 GB de RAM; evitar WebView, animaciones y librerías pesadas.
- Bootloader bloqueado; sin root; no se puede modificar `/system`.
- `adb reverse` falla en este adbd; se usa `adb forward`.
- El móvil debe seguir arrancando; no desinstalar paquetes core.
- El móvil se alimenta por el mismo cable USB.

## 6. Enfoques considerados

A. **App nativa Java + agente Node/TS + USB con `adb forward` (elegido).** Máximo rendimiento y control, sin web, bajo consumo.
B. **WebView con dashboard servido por el PC.** Descartado: más pesado, el usuario no lo quiere, depende de WebView y de un servidor.
C. **Python/Kivy en el móvil + agente Python.** Descartado: más peso en el dispositivo y peor integración nativa.

## 7. Arquitectura

```
[PC] Agente Node/TS
  - metrics: systeminformation + nvidia-smi + LibreHardwareMonitor opcional
  - media: PowerShell + WinRT GSMTC
  - opencode: API HTTP local con basic auth
  - actions: whitelist definida en config.json
  - adb bridge: adb forward, lanzar app, reconectar
  - config server: http://127.0.0.1:8766 (solo PC)
  - TCP client -> 127.0.0.1:8765
        |
        | USB: adb forward tcp:8765 tcp:8765
        v
[Android] App nativa
  - ServerSocket 127.0.0.1:8765
  - UI kiosco, tiles y fondo
  - foreground service + boot receiver
  - recibe telemetría/config, envía acciones
```

## 8. Protocolo

NDJSON sobre TCP.

- `hello` app -> PC: `{type, version, token}`
- `config` PC -> app: `{type, tiles:[...]}`
- `telemetry` PC -> app: `{type, ts, system, media, opencode}`
- `action` app -> PC: `{type, id}`
- `ack` / `error` PC -> app
- `ping` / `pong` cada 10 s

El móvil solo envía el `id` del tile. El PC resuelve la acción desde su configuración (launch, media, volume, lock, sleep, open_url, script). No se aceptan comandos arbitrarios desde el móvil.

## 9. UI

- 720x1280 vertical, fullscreen inmersivo.
- Fondo: imagen del usuario recortada en vertical + overlay oscuro para legibilidad.
- Barra superior: hora, batería, estado USB, temperaturas CPU/GPU.
- Grid de 2 columnas:
  - OpenCode: título de sesión, modelo, tokens, estado.
  - Música: carátula, título/artista, play/pausa, anterior/siguiente.
  - Sistema: CPU, GPU, RAM, disco.
  - Apps: tiles configurables desde el PC.
  - Controles: volumen, mute, bloquear, suspender.
- Sin animaciones; toques grandes; texto claro.
- Gesto oculto: mantener pulsada la esquina superior izquierda 3 s para abrir Ajustes de Android (mantenimiento).

## 10. Panel de configuración del PC

- `http://127.0.0.1:8766`, solo accesible desde el PC.
- Lista de tiles; agregar/editar/eliminar apps; label, comando, argumentos, icono opcional.
- Guarda `config.json`, recarga en caliente y envía la configuración al móvil.
- No se expone a la red.

## 11. Preparación del dispositivo (ya aplicada)

- Animaciones a 0, pantalla siempre encendida con carga, brillo 70, modo avión, ubicación off, bloqueo de pantalla desactivado.
- `pm hide` de bloat seguro (Google, carrier, multimedia Huawei); no se tocaron paquetes core.
- No se tocaron `com.android.location.fused` ni providers del sistema.
- Scripts `device/optimize.ps1` y `device/restore.ps1`.
- HiSuite desinstalado del PC.

## 12. Rollback

- `pm unhide` de la lista de paquetes ocultos.
- Restaurar los settings originales.
- Si la app falla: `adb shell am start -n com.android.settings/.Settings` o desinstalar la app; el launcher stock sigue disponible.

## 13. Build y ejecución

- `pc-agent`: `npm install && npm start`.
- `android-app`: `gradlew assembleDebug`, `adb install -r`.
- El agente hace `adb forward` y lanza la app; la app escucha en `127.0.0.1:8765`.

## 14. Plan de implementación

1. Scaffold del agente, config y panel local.
2. Métricas, OpenCode y media.
3. App Android: UI, socket, config dinámica y fondo.
4. Instalación, HOME por defecto y pruebas.
5. Documentación y ajustes finales.

## 15. Riesgos

- `adbd` antiguo: `adb forward` funciona; si se cae, el agente reconecta.
- GSMTC puede no exponer carátula en algunos reproductores; fallback a placeholder.
- Temperatura de CPU en Ryzen: LibreHardwareMonitor es opcional; si no está, se muestra n/d.
- Batería del Y6 (2200 mAh) siempre enchufada: vigilar hinchazón y temperatura.
