package com.lolmy.streamdeck;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.util.Base64;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * Snapshot of the configuration and telemetry received from the PC.
 *
 * <p>The service thread writes complete immutable page/widget lists and then
 * bumps {@link #configVersion}; the activity only reads them on the main
 * thread. This keeps the UI code free of JSON parsing.</p>
 */
public final class DeckState {
    private static final int HISTORY_SIZE = 90;
    private static final Object HISTORY_LOCK = new Object();

    private static final float[] CPU_HISTORY = new float[HISTORY_SIZE];
    private static final float[] GPU_HISTORY = new float[HISTORY_SIZE];
    private static final float[] RAM_HISTORY = new float[HISTORY_SIZE];
    private static int cpuHead = 0;
    private static int gpuHead = 0;
    private static int ramHead = 0;
    private static int cpuCount = 0;
    private static int gpuCount = 0;
    private static int ramCount = 0;

    public static volatile boolean connected = false;
    public static volatile long lastTelemetryAt = 0L;
    public static volatile JSONObject telemetry = null;
    /** Peak del audio del PC (0..1), llega en mensajes ligeros ~10 Hz. */
    public static volatile float audioPeak = 0f;
    /** Brillo en vivo pedido desde el slíder del PC (0..1). */
    public static volatile float liveBrightness = -1f;
    public static volatile long brightnessVersion = 0L;
    public static volatile List<Tile> tiles = Collections.emptyList();
    public static volatile List<Page> pages = Collections.emptyList();
    public static volatile String orientation = "landscape";
    public static volatile long configVersion = 0L;
    public static volatile Bitmap mediaArt = null;
    public static volatile String mediaArtHash = null;
    public static volatile Bitmap customBackground = null;
    public static volatile String backgroundHash = null;
    public static volatile Bitmap disconnectImage = null;
    public static volatile String disconnectHash = null;
    private static int lastConfigSignature = 0;
    private static final Map<String, Bitmap> SMALL_ICONS = new HashMap<>();
    private static final Map<String, Bitmap> WIDGET_IMAGES = new HashMap<>();

    private DeckState() {
    }

    public static void setConnected(boolean value) {
        connected = value;
    }

    /**
     * Parses the v2 config message. When {@code pages} is missing or empty the
     * legacy {@code tiles} array is converted into a fallback page.
     */
    public static void setConfig(JSONObject config) {
        setConfig(config, 0);
    }

    /**
     * @param signature huella del texto recibido; si es igual a la anterior no
     *                  se reconstruye la interfaz (evita parpadeos al reconectar).
     */
    public static void setConfig(JSONObject config, int signature) {
        if (config == null) return;
        if (signature != 0 && signature == lastConfigSignature && !pages.isEmpty()) {
            return;
        }
        lastConfigSignature = signature;

        JSONObject settings = config.optJSONObject("settings");
        Theme.apply(settings);
        String nextOrientation = normalizeOrientation(settings);

        List<Tile> nextTiles = parseTiles(config.optJSONArray("tiles"));
        List<Page> nextPages = parsePages(config.optJSONArray("pages"));
        if (nextPages.isEmpty()) {
            nextPages.add(fallbackPage(nextTiles));
        }

        pages = Collections.unmodifiableList(nextPages);
        tiles = Collections.unmodifiableList(nextTiles);
        orientation = nextOrientation;
        applyBackground(settings);
        applyDisconnectImage(settings);
        configVersion++;
    }

    private static void applyBackground(JSONObject settings) {
        String data = settings == null || settings.isNull("background_image")
                ? null
                : settings.optString("background_image", null);
        if (data != null && data.isEmpty()) data = null;
        String hash = data == null
                ? null
                : Integer.toHexString(data.hashCode()) + ":" + data.length();
        if (hash == null ? backgroundHash == null : hash.equals(backgroundHash)) {
            return;
        }
        backgroundHash = hash;
        if (data == null) {
            customBackground = null;
            return;
        }
        try {
            byte[] bytes = Base64.decode(data, Base64.DEFAULT);
            // RGB_565 y como máximo 1280 px: la mitad de memoria que ARGB_8888.
            customBackground = decodeScaled(bytes, 1280, Bitmap.Config.RGB_565);
        } catch (Exception | OutOfMemoryError ignored) {
            customBackground = null;
        }
    }

    /** Decodifica la imagen opcional de la pantalla de desconexión. */
    private static void applyDisconnectImage(JSONObject settings) {
        String data = settings == null || settings.isNull("disconnect_image")
                ? null
                : settings.optString("disconnect_image", null);
        if (data != null && data.isEmpty()) data = null;
        String hash = data == null
                ? null
                : Integer.toHexString(data.hashCode()) + ":" + data.length();
        if (hash == null ? disconnectHash == null : hash.equals(disconnectHash)) {
            return;
        }
        disconnectHash = hash;
        if (data == null) {
            disconnectImage = null;
            return;
        }
        try {
            byte[] bytes = Base64.decode(data, Base64.DEFAULT);
            disconnectImage = decodeScaled(bytes, 1600, Bitmap.Config.RGB_565);
        } catch (Exception | OutOfMemoryError ignored) {
            disconnectImage = null;
        }
    }

    /** Decodifica reduciendo la imagen para no gastar RAM en un móvil de 1 GB. */
    static Bitmap decodeScaled(byte[] bytes, int maxSide, Bitmap.Config config) {
        BitmapFactory.Options bounds = new BitmapFactory.Options();
        bounds.inJustDecodeBounds = true;
        BitmapFactory.decodeByteArray(bytes, 0, bytes.length, bounds);
        int largest = Math.max(bounds.outWidth, bounds.outHeight);
        int sample = 1;
        while (largest / (sample * 2) >= maxSide) sample *= 2;

        BitmapFactory.Options options = new BitmapFactory.Options();
        options.inSampleSize = sample;
        options.inPreferredConfig = config;
        return BitmapFactory.decodeByteArray(bytes, 0, bytes.length, options);
    }

    /**
     * Devuelve el agente seleccionado del array {@code agents}, con OpenCode
     * como respaldo para configuraciones antiguas.
     */
    public static JSONObject agent(JSONObject telemetry, String provider) {
        if (telemetry == null) return null;
        String wanted = provider == null || provider.isEmpty() ? "opencode" : provider.toLowerCase(Locale.US);
        JSONObject fallback = null;
        JSONArray agents = telemetry.optJSONArray("agents");
        if (agents != null) {
            for (int i = 0; i < agents.length(); i++) {
                JSONObject agent = agents.optJSONObject(i);
                if (agent == null) continue;
                String id = agent.optString("id", "").toLowerCase(Locale.US);
                if (id.equals(wanted)) return agent;
                if (id.equals("opencode")) fallback = agent;
            }
        }
        return fallback != null ? fallback : telemetry.optJSONObject("opencode");
    }

    /**
     * Decodifica y cachea un icono pequeño en base64 (iconos de procesos).
     */
    public static Bitmap decodeSmallIcon(String data) {
        if (data == null || data.isEmpty()) return null;
        if (data.startsWith("data:")) {
            int comma = data.indexOf(',');
            if (comma >= 0) data = data.substring(comma + 1);
        }
        String key = Integer.toHexString(data.hashCode()) + ":" + data.length();
        synchronized (SMALL_ICONS) {
            Bitmap cached = SMALL_ICONS.get(key);
            if (cached != null) return cached;
        }
        Bitmap bitmap = null;
        try {
            byte[] bytes = Base64.decode(data, Base64.DEFAULT);
            bitmap = decodeScaled(bytes, 128, Bitmap.Config.ARGB_8888);
        } catch (Exception | OutOfMemoryError ignored) {
            bitmap = null;
        }
        if (bitmap != null) {
            synchronized (SMALL_ICONS) {
                if (SMALL_ICONS.size() > 48) SMALL_ICONS.clear();
                SMALL_ICONS.put(key, bitmap);
            }
        }
        return bitmap;
    }

    public static boolean isGif(String data) {
        return data != null && data.startsWith("data:image/gif");
    }

    /** Bytes crudos de un icono en data URL (para GIF animados). */
    public static byte[] decodeIconBytes(String data) {
        if (data == null || data.isEmpty()) return null;
        String raw = data;
        if (raw.startsWith("data:")) {
            int comma = raw.indexOf(',');
            if (comma >= 0) raw = raw.substring(comma + 1);
        }
        try {
            return Base64.decode(raw, Base64.DEFAULT);
        } catch (Exception | OutOfMemoryError ignored) {
            return null;
        }
    }

    /** Decodifica la imagen de un widget (máximo ~1024 px) con caché. */
    public static Bitmap decodeWidgetImage(String data) {
        if (data == null || data.isEmpty()) return null;
        String key = Integer.toHexString(data.hashCode()) + ":" + data.length();
        synchronized (WIDGET_IMAGES) {
            Bitmap cached = WIDGET_IMAGES.get(key);
            if (cached != null) return cached;
        }
        String raw = data;
        if (raw.startsWith("data:")) {
            int comma = raw.indexOf(',');
            if (comma >= 0) raw = raw.substring(comma + 1);
        }
        Bitmap bitmap = null;
        try {
            byte[] bytes = Base64.decode(raw, Base64.DEFAULT);
            bitmap = decodeScaled(bytes, 1024, Bitmap.Config.RGB_565);
        } catch (Exception | OutOfMemoryError ignored) {
            bitmap = null;
        }
        if (bitmap != null) {
            synchronized (WIDGET_IMAGES) {
                if (WIDGET_IMAGES.size() > 10) WIDGET_IMAGES.clear();
                WIDGET_IMAGES.put(key, bitmap);
            }
        }
        return bitmap;
    }

    private static String normalizeOrientation(JSONObject settings) {
        if (settings == null) return "landscape";
        String value = settings.optString("orientation", "landscape")
                .trim()
                .toLowerCase(Locale.US);
        if ("portrait".equals(value) || "vertical".equals(value)) return "portrait";
        if ("auto".equals(value) || "sensor".equals(value)
                || "fullsensor".equals(value) || "full_sensor".equals(value)) {
            return "auto";
        }
        return "landscape";
    }

    private static List<Page> parsePages(JSONArray array) {
        List<Page> result = new ArrayList<>();
        if (array == null) return result;
        for (int i = 0; i < array.length(); i++) {
            Page page = Page.fromJson(array.optJSONObject(i), i);
            if (page != null) result.add(page);
        }
        return result;
    }

    private static List<Tile> parseTiles(JSONArray array) {
        List<Tile> result = new ArrayList<>();
        if (array == null) return result;
        for (int i = 0; i < array.length(); i++) {
            JSONObject object = array.optJSONObject(i);
            if (object == null) continue;
            String id = object.optString("id", "");
            if (id.isEmpty()) continue;
            if (!object.optBoolean("visible", true)) continue;
            String icon = object.isNull("icon") ? null : object.optString("icon", null);
            result.add(new Tile(
                    id,
                    object.optString("type", "app"),
                    object.optString("label", id),
                    icon,
                    object.optInt("span", 1) == 2 ? 2 : 1,
                    true
            ));
        }
        return result;
    }

    private static Page fallbackPage(List<Tile> tiles) {
        if (tiles.isEmpty()) {
            return new Page("home", "Inicio", null, null);
        }
        return new Page(
                "home",
                "Inicio",
                layoutTiles(tiles, true),
                layoutTiles(tiles, false)
        );
    }

    /**
     * Simple packer used only for legacy configs without pages. Known tile
     * types keep their old shape; unknown types become app tiles.
     */
    private static List<Widget> layoutTiles(List<Tile> tiles, boolean landscape) {
        int columns = Theme.gridColumns(landscape);
        int rows = Theme.gridRows(landscape);
        List<Widget> widgets = new ArrayList<>();

        int x = 0;
        int y = 0;
        int rowHeight = 0;
        for (Tile tile : tiles) {
            String kind = legacyKind(tile.type);
            int width;
            int height;
            if (landscape) {
                if (isLargeLegacy(kind)) {
                    width = 3;
                    height = 2;
                } else {
                    width = tile.span >= 2 ? 2 : 1;
                    height = 1;
                }
            } else {
                if ("opencode".equals(kind) || "media".equals(kind)) {
                    width = 4;
                    height = 2;
                } else if ("system".equals(kind) || "controls".equals(kind)) {
                    width = 2;
                    height = 2;
                } else {
                    width = Math.min(tile.span >= 2 ? 2 : 1, columns);
                    height = 1;
                }
            }
            width = Math.min(width, columns);
            height = Math.min(height, rows);

            if (x + width > columns) {
                x = 0;
                y += rowHeight;
                rowHeight = 0;
            }
            if (y + height > rows) break;

            widgets.add(new Widget(
                    tile.id,
                    kind,
                    x,
                    y,
                    width,
                    height,
                    tile.label,
                    tile.icon,
                    null,
                    null,
                    null,
                    null,
                    new JSONObject(),
                    false
            ));
            x += width;
            rowHeight = Math.max(rowHeight, height);
        }
        return widgets;
    }

    private static boolean isLargeLegacy(String kind) {
        return "opencode".equals(kind)
                || "media".equals(kind)
                || "system".equals(kind)
                || "controls".equals(kind);
    }

    private static String legacyKind(String type) {
        String kind = type == null ? "app" : type;
        if ("opencode".equals(kind) || "media".equals(kind)
                || "system".equals(kind) || "controls".equals(kind)
                || "app".equals(kind)) {
            return kind;
        }
        return "app";
    }

    public static void setAudioPeak(float value) {
        audioPeak = Math.max(0f, Math.min(1f, value));
    }

    public static void setLiveBrightness(float value) {
        liveBrightness = Math.max(0.1f, Math.min(1f, value));
        brightnessVersion++;
        Theme.brightness = liveBrightness;
    }

    public static void setTelemetry(JSONObject object) {
        if (object == null) return;
        telemetry = object;
        lastTelemetryAt = System.currentTimeMillis();

        pushHistory(object);

        JSONObject media = object.optJSONObject("media");
        if (media == null || !media.optBoolean("active", false)) {
            mediaArt = null;
            mediaArtHash = null;
            return;
        }

        String art = media.isNull("art") ? null : media.optString("art", null);
        String hash = media.isNull("artHash") ? null : media.optString("artHash", null);

        if (art != null && !art.isEmpty()) {
            if (hash != null && hash.equals(mediaArtHash) && mediaArt != null) {
                return;
            }
            try {
                byte[] bytes = Base64.decode(art, Base64.DEFAULT);
                Bitmap bitmap = decodeScaled(bytes, 256, Bitmap.Config.RGB_565);
                if (bitmap != null) {
                    mediaArt = bitmap;
                    mediaArtHash = hash;
                }
            } catch (Exception | OutOfMemoryError ignored) {
                // Keep the previous artwork.
            }
        } else if (hash == null || hash.isEmpty()) {
            mediaArt = null;
            mediaArtHash = null;
        }
    }

    private static void pushHistory(JSONObject data) {
        float cpu = -1f;
        float gpu = -1f;
        float ram = -1f;

        JSONObject system = data.optJSONObject("system");
        if (system != null) {
            JSONObject cpuData = system.optJSONObject("cpu");
            if (cpuData != null) {
                cpu = (float) cpuData.optDouble("loadPercent", -1);
            }
            JSONObject gpuData = system.optJSONObject("gpu");
            if (gpuData != null && gpuData.has("loadPercent") && !gpuData.isNull("loadPercent")) {
                gpu = (float) gpuData.optDouble("loadPercent", -1);
            }
            JSONObject mem = system.optJSONObject("mem");
            if (mem != null) {
                ram = (float) mem.optDouble("usedPercent", -1);
            }
        }

        synchronized (HISTORY_LOCK) {
            CPU_HISTORY[cpuHead] = cpu;
            cpuHead = (cpuHead + 1) % HISTORY_SIZE;
            if (cpuCount < HISTORY_SIZE) cpuCount++;

            GPU_HISTORY[gpuHead] = gpu;
            gpuHead = (gpuHead + 1) % HISTORY_SIZE;
            if (gpuCount < HISTORY_SIZE) gpuCount++;

            RAM_HISTORY[ramHead] = ram;
            ramHead = (ramHead + 1) % HISTORY_SIZE;
            if (ramCount < HISTORY_SIZE) ramCount++;
        }
    }

    /**
     * Copies the most recent history samples for cpu/gpu/ram into {@code out}
     * and returns how many samples were written.
     */
    public static int copyHistory(String metric, float[] out) {
        if (out == null || out.length == 0) return 0;

        String value = metric == null ? "" : metric.toLowerCase(Locale.US);
        float[] series;
        int head;
        int count;
        synchronized (HISTORY_LOCK) {
            if (value.contains("gpu")) {
                series = GPU_HISTORY;
                head = gpuHead;
                count = gpuCount;
            } else if (value.contains("ram") || value.contains("mem")) {
                series = RAM_HISTORY;
                head = ramHead;
                count = ramCount;
            } else if (value.contains("cpu")) {
                series = CPU_HISTORY;
                head = cpuHead;
                count = cpuCount;
            } else {
                return 0;
            }

            int copy = Math.min(count, out.length);
            int skip = count - copy;
            int start = (head - count + skip + HISTORY_SIZE) % HISTORY_SIZE;
            for (int i = 0; i < copy; i++) {
                out[i] = series[(start + i) % HISTORY_SIZE];
            }
            return copy;
        }
    }
}
