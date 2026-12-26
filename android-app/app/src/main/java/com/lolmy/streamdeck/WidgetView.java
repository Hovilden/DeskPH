package com.lolmy.streamdeck;

import android.animation.ValueAnimator;
import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.BatteryManager;
import android.os.SystemClock;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.animation.OvershootInterpolator;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import org.json.JSONArray;
import org.json.JSONObject;

import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Calendar;
import java.util.Collections;
import java.util.Date;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * Native widget renderer for the Phase 2 grid.
 *
 * <p>Media, OpenCode, controls, system and app widgets delegate to the existing
 * {@link TileView} implementation so their behavior stays identical. The rest
 * are lightweight native views fed by {@link DeckState#telemetry}.</p>
 *
 * <p>Pensado para un móvil con 1 GB de RAM: no hay imágenes ni animaciones
 * continuas; los textos solo se actualizan cuando cambian.</p>
 */
public class WidgetView extends LinearLayout {
    private static final int KIND_NONE = 0;
    private static final int KIND_USAGE = 1;
    private static final int KIND_TEMP = 2;
    private static final int KIND_BATTERY = 3;
    private static final int KIND_NEUTRAL = 4;

    private final Widget widget;
    private final boolean compact;
    private final TileView.ActionSink sink;

    private final SimpleDateFormat clockTimeFormat =
            new SimpleDateFormat("HH:mm", Locale.getDefault());
    private final SimpleDateFormat clockDateFormat =
            new SimpleDateFormat("EEE d MMM", Locale.getDefault());

    private TextView statValue;
    private TextView statDetail;
    private BarView statBar;
    private float statBaseValueSize = 20f;
    private float statShownSize = -1f;
    private String statDetailText = "";
    private int statValueColor = 0;
    private int statKind = KIND_NONE;

    private TextView clockLabel;
    private TextView clockTime;
    private TextView clockDate;

    private TextView noteTitle;
    private TextView noteBody;

    private TextView timerValue;
    private TextView timerHint;
    private BarView timerBar;
    private TimerState timerState;
    private static final Map<String, TimerState> TIMERS = new HashMap<>();

    private TextView pomodoroValue;
    private TextView pomodoroHint;
    private BarView pomodoroBar;
    private PomodoroState pomodoroState;
    private static final Map<String, PomodoroState> POMODOROS = new HashMap<>();

    private TextView chartValue;
    private Sparkline chartSparkline;
    private final float[] chartBuffer = new float[90];

    private TextView mediaTitle;
    private TextView mediaSubtitle;
    private IconView mediaIcon;

    private TextView openCodeStatus;
    private TextView openCodeTitle;
    private TextView openCodeSubtitle;

    private TextView obsValue;
    private TextView obsDetail;

    private TextView weatherTemp;
    private TextView weatherDesc;
    private TextView weatherDetail;
    private TextView weatherRange;
    private WeatherIconView weatherIcon;
    private CalendarWidget calendarWidget;
    private ImageView widgetImage;

    private TextView[] processNames;
    private TextView[] processCpus;
    private ImageView[] processIcons;

    public WidgetView(Context context, Widget widget, boolean compact,
                      TileView.ActionSink sink) {
        super(context);
        this.widget = widget;
        this.compact = compact;
        this.sink = sink;
        setOrientation(VERTICAL);

        String kind = widget.kind;
        if (shouldDelegate(kind)) {
            addView(new TileView(context, widget, sink, compact || widget.h <= 1),
                    new LinearLayout.LayoutParams(
                            LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
            return;
        }

        setPadding(dp(9), dp(8), dp(9), dp(8));
        boolean tappable = isTappable(kind);
        setBackground(tappable ? Theme.tileRipple(context) : Theme.tile(context));

        if ("clock".equals(kind)) {
            buildClock();
        } else if ("stat".equals(kind)) {
            buildStat();
        } else if ("chart".equals(kind)) {
            buildChart();
        } else if ("notes".equals(kind)) {
            buildNotes(true);
        } else if ("timer".equals(kind)) {
            buildTimer();
        } else if ("checklist".equals(kind)) {
            buildChecklist();
        } else if ("pomodoro".equals(kind)) {
            buildPomodoro();
        } else if ("processes".equals(kind)) {
            buildProcesses();
        } else if ("media".equals(kind)) {
            buildMediaMini();
        } else if ("opencode".equals(kind)) {
            buildOpenCodeMini();
        } else if ("sound".equals(kind)) {
            buildSound();
        } else if (kind.startsWith("obs_")) {
            buildObs();
        } else if ("app".equals(kind)) {
            buildApp();
        } else if ("weather".equals(kind)) {
            buildWeather();
        } else if ("calendar".equals(kind)) {
            buildCalendar();
        } else if ("image".equals(kind)) {
            buildImage();
        } else if ("text".equals(kind)) {
            buildNotes(false);
        } else {
            buildTextFallback();
        }

        if ("stat".equals(kind)) {
            setGravity(Gravity.CENTER);
        } else if ("timer".equals(kind)) {
            setGravity(Gravity.CENTER);
        } else if ("media".equals(kind) || "opencode".equals(kind)) {
            setGravity(Gravity.CENTER_VERTICAL);
        }

        if (widget.hasAction && !"timer".equals(kind) && !"checklist".equals(kind)
                && !"pomodoro".equals(kind) && !"media".equals(kind) && !"image".equals(kind)
                && !kind.startsWith("obs_")) {
            setClickable(true);
            setOnClickListener(v -> {
                Theme.flash(this);
                sink.onAction(widget.id);
            });
        }
        if (isClickable()) Theme.pressEffect(this);
    }

    private boolean isTappable(String kind) {
        return "timer".equals(kind) || "pomodoro".equals(kind) || "media".equals(kind)
                || kind.startsWith("obs_")
                || (widget.hasAction && !"checklist".equals(kind));
    }

    private boolean shouldDelegate(String kind) {
        if ("controls".equals(kind) || "app".equals(kind) || "system".equals(kind)) {
            return true;
        }
        // A 1-row media/opencode widget is too small for TileView; use a mini
        // layout instead so the grid does not clip the content.
        return ("media".equals(kind) || "opencode".equals(kind)) && widget.h > 1;
    }

    public void update() {
        String kind = widget.kind;
        if ("clock".equals(kind)) {
            updateClock();
        } else if ("stat".equals(kind)) {
            updateStat();
        } else if ("chart".equals(kind)) {
            updateChart();
        } else if ("notes".equals(kind) || "text".equals(kind)) {
            updateNote();
        } else if ("timer".equals(kind)) {
            updateTimer();
        } else if ("pomodoro".equals(kind)) {
            updatePomodoro();
        } else if ("processes".equals(kind)) {
            updateProcesses();
        } else if ("media".equals(kind) && mediaTitle != null) {
            updateMediaMini();
        } else if ("opencode".equals(kind) && openCodeTitle != null) {
            updateOpenCodeMini();
        } else if (kind.startsWith("obs_") && obsValue != null) {
            updateObs();
        } else if ("weather".equals(kind) && weatherTemp != null) {
            updateWeather();
        } else if ("calendar".equals(kind) && calendarWidget != null) {
            calendarWidget.invalidate();
        }
    }

    // ---------------------------------------------------------------------
    // Clock

    private void buildClock() {
        setGravity(Gravity.CENTER);
        if (widget.h > 1 && !labelText().isEmpty()) {
            clockLabel = text(upper(labelText()), compact ? 9 : 10, Theme.MUTED, true);
            addView(clockLabel);
        }
        clockTime = text("--:--", compact ? 26 : 30, Theme.TEXT, true);
        clockTime.setIncludeFontPadding(false);
        clockTime.setGravity(Gravity.CENTER);
        addView(clockTime);
        clockDate = text("", compact ? 9 : 10, Theme.MUTED, false);
        clockDate.setGravity(Gravity.CENTER);
        addView(clockDate);
        if (clockLabel != null) clockLabel.setGravity(Gravity.CENTER);
        updateClock();
    }

    private void updateClock() {
        if (clockTime == null) return;
        Date now = new Date();
        setIfChanged(clockTime, clockTimeFormat.format(now));
        setIfChanged(clockDate, clockDateFormat.format(now));
    }

    // ---------------------------------------------------------------------
    // Stat

    private void buildStat() {
        statBaseValueSize = (widget.w >= 2 || widget.h >= 2)
                ? (compact ? 23f : 25f)
                : (compact ? 19f : 21f);

        TextView label = text(upper(labelText()), compact ? 9 : 10, Theme.MUTED, true);
        label.setLetterSpacing(0.05f);
        label.setMaxLines(1);
        label.setEllipsize(TextUtils.TruncateAt.END);
        addView(label);

        statValue = text("—", statBaseValueSize, Theme.TEXT, true);
        statValue.setIncludeFontPadding(false);
        statValue.setSingleLine(true);
        statValue.setEllipsize(TextUtils.TruncateAt.END);
        addView(statValue);

        statDetail = text("", compact ? 9 : 10, Theme.MUTED, false);
        statDetail.setSingleLine(true);
        statDetail.setEllipsize(TextUtils.TruncateAt.END);
        addView(statDetail);

        if (isBarMetric(effectiveMetric())) {
            statBar = new BarView(getContext());
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                    LayoutParams.MATCH_PARENT, dp(3));
            lp.topMargin = dp(3);
            lp.leftMargin = dp(4);
            lp.rightMargin = dp(4);
            addView(statBar, lp);
        }

        updateStat();
    }

    private static boolean isBarMetric(String metric) {
        switch (metric) {
            case "cpu":
            case "cpu.load":
            case "gpu":
            case "gpu.load":
            case "gpu.mem":
            case "ram":
            case "mem":
            case "memory":
            case "mem.used":
            case "disk":
            case "disk.used":
            case "media.volume":
            case "phone.battery":
            case "battery":
            case "battery.level":
            case "battery.phone":
                return true;
            default:
                return false;
        }
    }

    private void updateStat() {
        if (statValue == null) return;
        String metric = effectiveMetric();
        statValueColor = 0;
        statDetailText = "";
        String value = computeStatValue(metric);
        float level = levelFor(metric);

        setIfChanged(statValue, value);
        setIfChanged(statDetail, statDetailText);

        float size = statBaseValueSize;
        if (value.length() > 7) size -= 3f;
        if (value.length() > 11) size -= 3f;
        size = Math.max(10f, size);
        if (size != statShownSize) {
            statShownSize = size;
            statValue.setTextSize(size * Theme.fontScale);
        }

        int severe = severityColor(statKind, level);
        int valueColor;
        if (statValueColor != 0) {
            valueColor = statValueColor;
        } else if (hasCustomColor()) {
            valueColor = widgetColorOr(Theme.TEXT);
        } else {
            valueColor = severe != 0 ? severe : Theme.TEXT;
        }
        if (statValue.getCurrentTextColor() != valueColor) {
            statValue.setTextColor(valueColor);
        }

        if (statBar != null) {
            int barColor = hasCustomColor()
                    ? widgetColorOr(Theme.accent)
                    : (severe != 0 ? severe : Theme.accent);
            statBar.setValue(level >= 0f ? level / 100f : 0f, barColor);
        }
    }

    /** 0 si el valor es normal; si no, el color de aviso. */
    private static int severityColor(int kind, float level) {
        if (level < 0f) return 0;
        switch (kind) {
            case KIND_USAGE:
                return level >= 90f ? Theme.BAD : (level >= 70f ? Theme.WARN : 0);
            case KIND_TEMP:
                return level >= 85f ? Theme.BAD : (level >= 70f ? Theme.WARN : 0);
            case KIND_BATTERY:
                return level <= 15f ? Theme.BAD : (level <= 35f ? Theme.WARN : 0);
            default:
                return 0;
        }
    }

    /** Valor numérico (0-100 o °C) de la métrica para barras y colores de aviso. */
    private float levelFor(String metric) {
        statKind = KIND_NONE;
        JSONObject data = DeckState.telemetry;
        if (data == null) return -1f;
        JSONObject system = data.optJSONObject("system");
        JSONObject cpu = system != null ? system.optJSONObject("cpu") : null;
        JSONObject gpu = system != null ? system.optJSONObject("gpu") : null;
        JSONObject mem = system != null ? system.optJSONObject("mem") : null;
        JSONObject disk = system != null ? system.optJSONObject("disk") : null;

        switch (metric) {
            case "cpu":
            case "cpu.load":
                statKind = KIND_USAGE;
                return cpu != null ? cpu.optInt("loadPercent", -1) : -1f;
            case "cpu.temp":
                statKind = KIND_TEMP;
                return (float) optDouble(cpu, "tempC", -1);
            case "gpu":
            case "gpu.load":
                statKind = KIND_USAGE;
                if (gpu == null || !gpu.has("loadPercent") || gpu.isNull("loadPercent")) return -1f;
                return gpu.optInt("loadPercent", -1);
            case "gpu.temp":
                statKind = KIND_TEMP;
                return (float) optDouble(gpu, "tempC", -1);
            case "gpu.mem": {
                statKind = KIND_USAGE;
                double used = optDouble(gpu, "memUsedMb", -1);
                double total = optDouble(gpu, "memTotalMb", -1);
                return used >= 0 && total > 0 ? (float) (used * 100.0 / total) : -1f;
            }
            case "ram":
            case "mem":
            case "memory":
            case "mem.used":
                statKind = KIND_USAGE;
                return mem != null ? mem.optInt("usedPercent", -1) : -1f;
            case "disk":
            case "disk.used":
                statKind = KIND_USAGE;
                return disk != null ? disk.optInt("usedPercent", -1) : -1f;
            case "media.volume":
                statKind = KIND_NEUTRAL;
                return system != null ? system.optInt("volumePercent", -1) : -1f;
            case "phone.battery":
            case "battery":
            case "battery.level":
            case "battery.phone": {
                statKind = KIND_BATTERY;
                BatteryInfo battery = batteryInfo();
                return battery != null ? battery.percent : -1f;
            }
            default:
                return -1f;
        }
    }

    private String effectiveMetric() {
        String metric = widget.metric == null ? "" : widget.metric.trim().toLowerCase(Locale.US);
        return metric;
    }

    private String computeStatValue(String metric) {
        JSONObject data = DeckState.telemetry;
        JSONObject system = data != null ? data.optJSONObject("system") : null;
        JSONObject cpu = system != null ? system.optJSONObject("cpu") : null;
        JSONObject gpu = system != null ? system.optJSONObject("gpu") : null;
        JSONObject mem = system != null ? system.optJSONObject("mem") : null;
        JSONObject disk = system != null ? system.optJSONObject("disk") : null;
        JSONObject network = data != null ? data.optJSONObject("network") : null;
        JSONObject weather = data != null ? data.optJSONObject("weather") : null;
        JSONObject opencode = data != null ? data.optJSONObject("opencode") : null;

        switch (metric) {
            case "cpu":
            case "cpu.load": {
                if (cpu == null) return "—";
                int load = cpu.optInt("loadPercent", -1);
                statDetailText = formatTemp(optDouble(cpu, "tempC", Double.NaN));
                return load < 0 ? "—" : load + "%";
            }
            case "cpu.temp": {
                double temp = optDouble(cpu, "tempC", Double.NaN);
                statDetailText = "CPU";
                return formatTemp(temp).isEmpty() ? "—" : formatTemp(temp);
            }
            case "gpu":
            case "gpu.load": {
                if (gpu == null) {
                    statDetailText = "sin GPU";
                    return "n/d";
                }
                if (!gpu.has("loadPercent") || gpu.isNull("loadPercent")) {
                    statDetailText = "sin uso reportado";
                    return "—";
                }
                int load = gpu.optInt("loadPercent", -1);
                String temp = formatTemp(optDouble(gpu, "tempC", Double.NaN));
                if (!temp.isEmpty()) {
                    statDetailText = temp;
                } else {
                    statDetailText = shortText(gpu.optString("name", "GPU"), 20);
                }
                return load < 0 ? "—" : load + "%";
            }
            case "gpu.temp": {
                double temp = optDouble(gpu, "tempC", Double.NaN);
                statDetailText = gpu == null ? "sin GPU" : shortText(gpu.optString("name", "GPU"), 20);
                return formatTemp(temp).isEmpty() ? "—" : formatTemp(temp);
            }
            case "gpu.mem": {
                if (gpu == null) return "n/d";
                double used = optDouble(gpu, "memUsedMb", Double.NaN);
                double total = optDouble(gpu, "memTotalMb", Double.NaN);
                statDetailText = "VRAM";
                if (Double.isNaN(used) || Double.isNaN(total)) return "—";
                return formatMb(used) + " / " + formatMb(total);
            }
            case "ram":
            case "mem":
            case "memory":
            case "mem.used": {
                if (mem == null) return "—";
                int percent = mem.optInt("usedPercent", -1);
                long used = mem.optLong("usedBytes", 0);
                long total = mem.optLong("totalBytes", 0);
                if (total > 0) {
                    statDetailText = formatBytes(used) + " / " + formatBytes(total);
                }
                return percent < 0 ? "—" : percent + "%";
            }
            case "mem.used_bytes": {
                if (mem == null) return "—";
                long used = mem.optLong("usedBytes", 0);
                long total = mem.optLong("totalBytes", 0);
                statDetailText = "de " + formatBytes(total);
                return formatBytes(used);
            }
            case "disk":
            case "disk.used": {
                if (disk == null) return "—";
                int percent = disk.optInt("usedPercent", -1);
                long free = disk.optLong("freeBytes", 0);
                statDetailText = formatBytes(free) + " libres";
                return percent < 0 ? "—" : percent + "%";
            }
            case "disk.free": {
                if (disk == null) return "—";
                long free = disk.optLong("freeBytes", 0);
                long total = disk.optLong("totalBytes", 0);
                statDetailText = "de " + formatBytes(total);
                return formatBytes(free);
            }
            case "network.rx": {
                if (network == null) return "—";
                double rx = optDouble(network, "rxKbps", 0);
                double tx = optDouble(network, "txKbps", 0);
                statDetailText = "TX " + formatRate(tx);
                return formatRate(rx);
            }
            case "network.tx": {
                if (network == null) return "—";
                double rx = optDouble(network, "rxKbps", 0);
                double tx = optDouble(network, "txKbps", 0);
                statDetailText = "RX " + formatRate(rx);
                return formatRate(tx);
            }
            case "weather":
            case "weather.temp": {
                if (weather == null || !weather.optBoolean("ok", false)) return "—";
                double temp = optDouble(weather, "tempC", Double.NaN);
                statDetailText = weather.optString("description", "");
                return Double.isNaN(temp) ? "—" : Math.round(temp) + "°C";
            }
            case "weather.desc": {
                if (weather == null || !weather.optBoolean("ok", false)) return "—";
                statDetailText = Integer.toString(weather.optInt("humidity", 0)) + "% humedad";
                String description = weather.optString("description", "Clima");
                return shortText(description, 14);
            }
            case "weather.humidity": {
                if (weather == null || !weather.optBoolean("ok", false)) return "—";
                statDetailText = weather.optString("description", "");
                int humidity = weather.optInt("humidity", -1);
                return humidity < 0 ? "—" : humidity + "%";
            }
            case "weather.wind": {
                if (weather == null || !weather.optBoolean("ok", false)) return "—";
                double wind = optDouble(weather, "windKph", Double.NaN);
                statDetailText = weather.optString("description", "");
                return Double.isNaN(wind) ? "—" : String.format(Locale.US, "%.0f km/h", wind);
            }
            case "uptime":
            case "system.uptime": {
                if (system == null) return "—";
                long seconds = system.optLong("uptimeSeconds", 0);
                statDetailText = "PC encendido";
                return formatUptime(seconds);
            }
            case "opencode.tokens_input": {
                JSONObject tokens = openCodeTokens(opencode);
                statDetailText = "tokens entrada";
                return tokens == null ? "—" : compact(tokens.optLong("input", 0));
            }
            case "opencode.tokens_output": {
                JSONObject tokens = openCodeTokens(opencode);
                statDetailText = "tokens salida";
                return tokens == null ? "—" : compact(tokens.optLong("output", 0));
            }
            case "opencode.tokens_reasoning": {
                JSONObject tokens = openCodeTokens(opencode);
                statDetailText = "razonamiento";
                return tokens == null ? "—" : compact(tokens.optLong("reasoning", 0));
            }
            case "opencode.cache": {
                JSONObject tokens = openCodeTokens(opencode);
                statDetailText = "cache";
                return tokens == null ? "—" : compact(tokens.optLong("cacheRead", 0));
            }
            case "opencode.model": {
                if (opencode == null || !opencode.optBoolean("ok", false)) return "—";
                String model = opencode.optString("model", "");
                String variant = opencode.isNull("variant") ? "" : opencode.optString("variant", "");
                statDetailText = opencode.optString("provider", "");
                if (model.isEmpty()) return "—";
                return variant.isEmpty() ? model : model + " · " + variant;
            }
            case "opencode.status": {
                if (opencode == null || !opencode.optBoolean("ok", false)) {
                    statValueColor = Theme.BAD;
                    statDetailText = "sin conexión";
                    return "OFFLINE";
                }
                boolean active = opencode.optBoolean("active", false);
                statValueColor = active ? Theme.OK : Theme.MUTED;
                statDetailText = opencode.optString("title", "");
                return active ? "EN CURSO" : "INACTIVO";
            }
            case "opencode.cost": {
                if (opencode == null || !opencode.optBoolean("ok", false)) return "—";
                statDetailText = "sesión actual";
                return "$" + String.format(Locale.US, "%.2f", optDouble(opencode, "cost", 0));
            }
            case "opencode.title": {
                if (opencode == null) return "—";
                statDetailText = opencode.optString("model", "");
                return shortText(opencode.optString("title", "Sin sesión"), 24);
            }
            case "media.volume": {
                statDetailText = "volumen del PC";
                int volume = system != null ? system.optInt("volumePercent", -1) : -1;
                return volume >= 0 ? volume + "%" : "-";
            }
            case "media.title": {
                JSONObject media = data != null ? data.optJSONObject("media") : null;
                if (media == null || !media.optBoolean("active", false)) return "—";
                statDetailText = media.optString("artist", "");
                return shortText(media.optString("title", "Sin título"), 24);
            }
            case "phone.battery":
            case "battery":
            case "battery.level":
            case "battery.phone": {
                BatteryInfo battery = batteryInfo();
                if (battery == null) return "—";
                statDetailText = battery.charging ? "cargando" : "en batería";
                return battery.percent + "%";
            }
            default:
                statDetailText = metric.isEmpty() ? "sin métrica" : metric;
                return "—";
        }
    }

    // ---------------------------------------------------------------------
    // Chart

    private void buildChart() {
        LinearLayout header = row();
        TextView label = text(upper(labelText()), compact ? 9 : 10, Theme.MUTED, true);
        label.setSingleLine(true);
        label.setEllipsize(TextUtils.TruncateAt.END);
        header.addView(label, new LinearLayout.LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f));

        chartValue = text("—", compact ? 14 : 16, Theme.TEXT, true);
        chartValue.setGravity(Gravity.END);
        chartValue.setSingleLine(true);
        header.addView(chartValue);
        addView(header);

        chartSparkline = new Sparkline(getContext());
        LinearLayout.LayoutParams sparkLp = new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, 0, 1f);
        sparkLp.topMargin = dp(4);
        addView(chartSparkline, sparkLp);
        updateChart();
    }

    private void updateChart() {
        if (chartSparkline == null) return;
        String metric = effectiveMetric();
        String seriesMetric = metric;
        if (seriesMetric.isEmpty()) seriesMetric = "cpu.load";

        int count = DeckState.copyHistory(seriesMetric, chartBuffer);
        chartSparkline.setValues(chartBuffer, count, widgetColorOr(Theme.accent));

        statValueColor = 0;
        statDetailText = "";
        String value = computeStatValue(seriesMetric);
        setIfChanged(chartValue, value);
        chartValue.setTextColor(hasCustomColor() ? widgetColorOr(Theme.TEXT) : Theme.TEXT);
    }

    private static class Sparkline extends View {
        private final Paint linePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint fillPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint gridPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint dotPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Path linePath = new Path();
        private final Path fillPath = new Path();
        private final float[] values = new float[128];
        private int count = 0;
        private int color = 0;
        private int shaderHeight = -1;
        private int shaderColor = 0;
        private float lastX = -1f;
        private float lastY = -1f;
        private final float density;

        Sparkline(Context context) {
            super(context);
            density = context.getResources().getDisplayMetrics().density;
            linePaint.setStyle(Paint.Style.STROKE);
            linePaint.setStrokeWidth(Math.max(1f, density * 1.8f));
            linePaint.setStrokeJoin(Paint.Join.ROUND);
            linePaint.setStrokeCap(Paint.Cap.ROUND);
            fillPaint.setStyle(Paint.Style.FILL);
            dotPaint.setStyle(Paint.Style.FILL);
            gridPaint.setStyle(Paint.Style.STROKE);
            gridPaint.setStrokeWidth(Math.max(1f, density * 0.7f));
            gridPaint.setColor(0x1CFFFFFF);
        }

        void setValues(float[] source, int length, int lineColor) {
            count = Math.max(0, Math.min(length, values.length));
            if (source != null && count > 0) {
                System.arraycopy(source, 0, values, 0, count);
            }
            color = lineColor;
            linePaint.setColor(lineColor);
            dotPaint.setColor(lineColor);
            invalidate();
        }

        @Override
        protected void onDraw(Canvas canvas) {
            super.onDraw(canvas);
            int width = getWidth();
            int height = getHeight();
            if (width <= 0 || height <= 0) return;

            canvas.drawLine(0, height * 0.25f, width, height * 0.25f, gridPaint);
            canvas.drawLine(0, height * 0.5f, width, height * 0.5f, gridPaint);
            canvas.drawLine(0, height * 0.75f, width, height * 0.75f, gridPaint);
            if (count < 2) return;

            if (shaderHeight != height || shaderColor != color) {
                shaderHeight = height;
                shaderColor = color;
                fillPaint.setShader(new LinearGradient(0, 0, 0, height,
                        Theme.alpha(color, 0.42f), Theme.alpha(color, 0f),
                        Shader.TileMode.CLAMP));
            }

            // Margen para que el trazo y el punto final no se corten arriba/abajo.
            float pad = density * 3f;
            float usable = Math.max(1f, height - pad * 2f);

            linePath.reset();
            fillPath.reset();
            float step = (width - pad) / (float) (count - 1);
            boolean started = false;
            float firstX = 0f;
            float lastPointX = 0f;
            lastX = -1f;

            for (int i = 0; i < count; i++) {
                float value = values[i];
                if (value < 0f) {
                    if (started) {
                        closeFill(height, firstX, lastPointX);
                        started = false;
                    }
                    continue;
                }
                float x = i * step;
                float normalized = Math.max(0f, Math.min(100f, value)) / 100f;
                float y = pad + usable - normalized * usable;
                if (!started) {
                    linePath.moveTo(x, y);
                    fillPath.moveTo(x, y);
                    firstX = x;
                    started = true;
                } else {
                    linePath.lineTo(x, y);
                    fillPath.lineTo(x, y);
                }
                lastPointX = x;
                lastX = x;
                lastY = y;
            }

            if (started) closeFill(height, firstX, lastPointX);
            canvas.drawPath(fillPath, fillPaint);
            canvas.drawPath(linePath, linePaint);
            if (lastX >= 0f) canvas.drawCircle(lastX, lastY, density * 2.6f, dotPaint);
        }

        private void closeFill(int height, float firstX, float lastPointX) {
            if (lastPointX <= firstX) return;
            fillPath.lineTo(lastPointX, height);
            fillPath.lineTo(firstX, height);
            fillPath.close();
        }
    }

    // ---------------------------------------------------------------------
    // Notes / text

    private void buildNotes(boolean withTitle) {
        if (withTitle && widget.h > 1) {
            noteTitle = text(upper(labelText()), compact ? 9 : 10, Theme.MUTED, true);
            noteTitle.setSingleLine(true);
            noteTitle.setEllipsize(TextUtils.TruncateAt.END);
            addView(noteTitle);
        }
        noteBody = text("", compact ? 12 : 14, Theme.TEXT, false);
        noteBody.setLineSpacing(dp(1), 1f);
        noteBody.setMaxLines(60);
        noteBody.setEllipsize(TextUtils.TruncateAt.END);
        addView(noteBody, new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, 0, 1f));
        updateNote();
    }

    private void updateNote() {
        if (noteBody == null) return;
        String body = widget.text();
        if (body.isEmpty()) {
            if ("text".equals(widget.kind)) {
                body = widget.label;
            } else {
                body = "Sin notas";
            }
        }
        setIfChanged(noteBody, body);
    }

    private void buildTextFallback() {
        String body = widget.text();
        if (body.isEmpty()) body = labelText();
        noteBody = text(body, compact ? 12 : 13, Theme.TEXT, false);
        noteBody.setMaxLines(60);
        noteBody.setEllipsize(TextUtils.TruncateAt.END);
        addView(noteBody, new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, 0, 1f));
    }

    /** Visualizador de audio reactivo al peak del PC. */
    private void buildSound() {
        setPadding(dp(8), dp(5), dp(8), dp(5));
        TextView label = text(labelText().toUpperCase(Locale.getDefault()),
                compact ? 8 : 9, Theme.MUTED, true);
        label.setSingleLine(true);
        label.setLetterSpacing(0.08f);
        addView(label);
        SoundView visual = new SoundView(getContext(), widget.options);
        addView(visual, new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, 0, 1f));
    }

    /** Icono de una app/programa con su etiqueta debajo. */
    private void buildApp() {
        setGravity(Gravity.CENTER);
        if (DeckState.isGif(widget.iconData)) {
            GifIconView gif = new GifIconView(getContext(), DeckState.decodeIconBytes(widget.iconData));
            int size = Math.round(dp(compact ? 34 : 44) * Theme.widgetScale);
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(size, size);
            lp.bottomMargin = dp(3);
            addView(gif, lp);
        } else {
            android.graphics.Bitmap bitmap = DeckState.decodeSmallIcon(widget.iconData);
            if (bitmap != null) {
                ImageView image = new ImageView(getContext());
                image.setScaleType(ImageView.ScaleType.FIT_CENTER);
                image.setImageBitmap(bitmap);
                int size = Math.round(dp(compact ? 34 : 44) * Theme.widgetScale);
                LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(size, size);
                lp.bottomMargin = dp(3);
                addView(image, lp);
            } else if (widget.icon != null && !widget.icon.trim().isEmpty()) {
                TextView glyph = text(widget.icon.trim(), compact ? 26 : 32, Theme.TEXT, true);
                glyph.setGravity(Gravity.CENTER);
                addView(glyph);
            }
        }
        TextView label = text(labelText(), compact ? 9 : 10, Theme.TEXT, true);
        label.setGravity(Gravity.CENTER);
        label.setMaxLines(2);
        label.setEllipsize(TextUtils.TruncateAt.END);
        addView(label);
    }

    // ---------------------------------------------------------------------
    // Clima, calendario e imagen

    private void buildWeather() {
        setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout top = row();
        weatherIcon = new WeatherIconView(getContext());
        int iconSize = Math.round(dp(compact ? 30 : 36) * Theme.widgetScale);
        top.addView(weatherIcon, new LinearLayout.LayoutParams(iconSize, iconSize));
        weatherTemp = text("—", compact ? 26 : 31, Theme.TEXT, true);
        weatherTemp.setIncludeFontPadding(false);
        LinearLayout.LayoutParams tempLp = new LinearLayout.LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f);
        tempLp.leftMargin = dp(7);
        top.addView(weatherTemp, tempLp);
        weatherRange = text("", compact ? 8 : 9, Theme.MUTED, false);
        weatherRange.setGravity(Gravity.RIGHT);
        weatherRange.setMaxLines(2);
        top.addView(weatherRange, new LinearLayout.LayoutParams(
                LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT));
        addView(top);

        weatherDesc = text("", compact ? 9 : 10, Theme.MUTED, false);
        weatherDesc.setSingleLine(true);
        weatherDesc.setEllipsize(TextUtils.TruncateAt.END);
        addView(weatherDesc);
        weatherDetail = text("", compact ? 8 : 9, Theme.MUTED, false);
        weatherDetail.setSingleLine(true);
        weatherDetail.setEllipsize(TextUtils.TruncateAt.END);
        addView(weatherDetail);
        updateWeather();
    }

    private void updateWeather() {
        if (weatherTemp == null) return;
        JSONObject data = DeckState.telemetry;
        JSONObject weather = data != null ? data.optJSONObject("weather") : null;
        if (weather == null || !weather.optBoolean("ok", false)) {
            setIfChanged(weatherTemp, "—");
            setIfChanged(weatherDesc, "Clima no disponible");
            setIfChanged(weatherDetail, "");
            setIfChanged(weatherRange, "");
            if (weatherIcon != null) weatherIcon.setWeather(-1, true);
            return;
        }
        double temp = optDouble(weather, "tempC", Double.NaN);
        setIfChanged(weatherTemp, Double.isNaN(temp) ? "—" : Math.round(temp) + "°");
        setIfChanged(weatherDesc, weather.optString("description", ""));
        double maxValue = optDouble(weather, "tempMaxC", Double.NaN);
        double minValue = optDouble(weather, "tempMinC", Double.NaN);
        double feelsValue = optDouble(weather, "feelsLikeC", Double.NaN);
        String max = Double.isNaN(maxValue) ? "—" : Math.round(maxValue) + "°";
        String min = Double.isNaN(minValue) ? "—" : Math.round(minValue) + "°";
        String feels = Double.isNaN(feelsValue) ? "" : "ST " + Math.round(feelsValue) + "°";
        int rain = weather.optInt("precipProb", -1);
        setIfChanged(weatherRange, "↑" + max + "\n↓" + min);
        String detail = feels;
        if (rain >= 0) detail += (detail.isEmpty() ? "" : " · ") + Lang.t("Lluvia") + " " + rain + "%";
        setIfChanged(weatherDetail, detail);
        if (weatherIcon != null) {
            weatherIcon.setWeather(weather.optInt("code", -1), weather.optBoolean("isDay", true));
        }
    }

    private void buildCalendar() {
        setPadding(0, 0, 0, 0);
        calendarWidget = new CalendarWidget(getContext(), compact);
        addView(calendarWidget, new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
    }

    private void buildImage() {
        setPadding(0, 0, 0, 0);
        setGravity(Gravity.CENTER);
        setClipToOutline(true);
        if (widget.imageData != null && !widget.imageData.isEmpty()) {
            widgetImage = new ImageView(getContext());
            widgetImage.setScaleType(ImageView.ScaleType.CENTER_CROP);
            addView(widgetImage, new LinearLayout.LayoutParams(
                    LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
            updateImage();
            setClickable(true);
            setFocusable(true);
            setOnClickListener(v -> showImageDialog());
        } else {
            TextView empty = text("🖼", compact ? 26 : 32, Theme.MUTED, false);
            empty.setGravity(Gravity.CENTER);
            addView(empty);
            TextView label = text(labelText(), compact ? 9 : 10, Theme.MUTED, true);
            label.setGravity(Gravity.CENTER);
            addView(label);
        }
    }

    private void updateImage() {
        if (widgetImage == null) return;
        android.graphics.Bitmap bitmap = DeckState.decodeWidgetImage(widget.imageData);
        if (bitmap != null) widgetImage.setImageBitmap(bitmap);
    }

    /** Abre la imagen del widget como burbuja redondeada; se cierra al tocarla otra vez. */
    private void showImageDialog() {
        if (widgetImage == null || widgetImage.getDrawable() == null) return;
        Context ctx = getContext();
        if (!(ctx instanceof Activity)) return;
        final Activity activity = (Activity) ctx;
        final ViewGroup root = activity.findViewById(android.R.id.content);
        View existing = root.findViewWithTag("deskph-image-preview");
        if (existing != null) root.removeView(existing);

        final FrameLayout overlay = new FrameLayout(ctx);
        overlay.setTag("deskph-image-preview");
        overlay.setBackgroundColor(0xCC000000);
        overlay.setClickable(true);
        overlay.setOnClickListener(v -> root.removeView(overlay));

        FrameLayout bubble = new FrameLayout(ctx);
        GradientDrawable bg = new GradientDrawable();
        bg.setShape(GradientDrawable.RECTANGLE);
        bg.setColor(0xFF060609);
        bg.setCornerRadius(dp(22));
        bubble.setBackground(bg);
        bubble.setClipToOutline(true);
        bubble.setClickable(true);

        ImageView full = new ImageView(ctx);
        full.setScaleType(ImageView.ScaleType.FIT_CENTER);
        full.setImageDrawable(widgetImage.getDrawable());
        full.setOnClickListener(v -> root.removeView(overlay));
        bubble.addView(full, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));

        int maxW = Math.max(dp(80), root.getWidth() - dp(96));
        int maxH = Math.max(dp(80), root.getHeight() - dp(76));
        int intrinsicW = widgetImage.getDrawable().getIntrinsicWidth();
        int intrinsicH = widgetImage.getDrawable().getIntrinsicHeight();
        if (intrinsicW <= 0 || intrinsicH <= 0) {
            intrinsicW = maxW;
            intrinsicH = maxH;
        }
        float factor = Math.min(maxW / (float) intrinsicW, maxH / (float) intrinsicH);
        int bubbleW = Math.max(dp(80), Math.round(intrinsicW * factor));
        int bubbleH = Math.max(dp(80), Math.round(intrinsicH * factor));
        FrameLayout.LayoutParams bubbleLp = new FrameLayout.LayoutParams(
                bubbleW, bubbleH, Gravity.CENTER);
        overlay.addView(bubble, bubbleLp);
        root.addView(overlay, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));

        overlay.setAlpha(0f);
        bubble.setScaleX(0.82f);
        bubble.setScaleY(0.82f);
        overlay.animate().alpha(1f).setDuration(170L).start();
        bubble.animate().scaleX(1f).scaleY(1f).setDuration(300L)
                .setInterpolator(new OvershootInterpolator(1.15f)).start();
    }

    // ---------------------------------------------------------------------
    // Temporizador local (el estado vive en TIMERS y sigue corriendo
    // aunque la página no esté a la vista)

    private void buildTimer() {
        long durationMs = resolveTimerDuration();
        TimerState existing = TIMERS.get(widget.id);
        if (existing == null || existing.durationMs != durationMs) {
            existing = new TimerState(durationMs);
            TIMERS.put(widget.id, existing);
        }
        timerState = existing;

        setGravity(Gravity.CENTER);
        TextView label = text(upper(labelText()), compact ? 9 : 10, Theme.MUTED, true);
        label.setSingleLine(true);
        label.setGravity(Gravity.CENTER);
        addView(label);

        timerValue = text("--:--", compact ? 26 : 30, Theme.TEXT, true);
        timerValue.setIncludeFontPadding(false);
        timerValue.setSingleLine(true);
        timerValue.setGravity(Gravity.CENTER);
        addView(timerValue);

        timerHint = text("", 9, Theme.MUTED, false);
        timerHint.setSingleLine(true);
        timerHint.setGravity(Gravity.CENTER);
        addView(timerHint);

        timerBar = new BarView(getContext());
        LinearLayout.LayoutParams barLp = new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, dp(3));
        barLp.topMargin = dp(3);
        barLp.leftMargin = dp(4);
        barLp.rightMargin = dp(4);
        addView(timerBar, barLp);

        setClickable(true);
        setFocusable(true);
        setOnClickListener(v -> toggleTimer());
        setOnLongClickListener(v -> {
            timerState.running = false;
            timerState.finished = false;
            timerState.finishedAt = 0;
            timerState.remainingMs = timerState.durationMs;
            updateTimer();
            return true;
        });
        updateTimer();
    }

    private long resolveTimerDuration() {
        double minutes = widget.optionDouble("minutes", Double.NaN);
        if (!Double.isNaN(minutes) && minutes > 0) {
            return (long) (minutes * 60000);
        }
        String raw = widget.optionString("raw", null);
        if (raw != null) {
            try {
                double rawMinutes = Double.parseDouble(raw.trim().replace(',', '.'));
                if (rawMinutes > 0) return (long) (rawMinutes * 60000);
            } catch (NumberFormatException ignored) {
                // Not a numeric duration; use the default below.
            }
        }
        double seconds = widget.optionDouble("seconds", Double.NaN);
        if (!Double.isNaN(seconds) && seconds > 0) {
            return (long) (seconds * 1000);
        }
        double duration = widget.optionDouble("duration", Double.NaN);
        if (!Double.isNaN(duration) && duration > 0) {
            return (long) (duration * 1000);
        }
        return 5 * 60 * 1000L;
    }

    private void toggleTimer() {
        long now = SystemClock.elapsedRealtime();
        TimerState state = timerState;
        if (state.running) {
            state.remainingMs = Math.max(0, state.endAt - now);
            state.running = false;
        } else {
            if (state.remainingMs <= 0) state.remainingMs = state.durationMs;
            state.endAt = now + state.remainingMs;
            state.running = true;
            state.finished = false;
            state.finishedAt = 0;
        }
        updateTimer();
    }

    private void updateTimer() {
        if (timerValue == null || timerState == null) return;
        TimerState state = timerState;
        advanceTimer(state, SystemClock.elapsedRealtime());

        setIfChanged(timerValue, formatTimer(state.remainingMs));
        String hint;
        int color = Theme.TEXT;
        if (state.finished || state.remainingMs <= 0) {
            color = Theme.accent;
            hint = "¡terminó! · toca para reiniciar";
        } else if (state.running) {
            hint = "en marcha · toca para pausar";
        } else if (state.remainingMs < state.durationMs) {
            hint = "en pausa · toca para seguir";
        } else {
            hint = "toca para iniciar";
        }
        setIfChanged(timerHint, hint);
        if (timerValue.getCurrentTextColor() != color) timerValue.setTextColor(color);

        float left = state.durationMs > 0
                ? (float) state.remainingMs / (float) state.durationMs : 0f;
        timerBar.setValue(left, Theme.accent);
    }

    /** @return true si el temporizador acaba de terminar en este instante. */
    private static boolean advanceTimer(TimerState state, long now) {
        // Tras 15 s mostrando el final, vuelve a la duración original para
        // quedar listo hasta que se vuelva a activar.
        if (!state.running && state.finished && state.finishedAt > 0
                && now - state.finishedAt >= 15000L) {
            state.finished = false;
            state.finishedAt = 0;
            state.remainingMs = state.durationMs;
            state.endAt = now;
            return false;
        }
        if (!state.running) return false;
        long remaining = state.endAt - now;
        if (remaining > 0) {
            state.remainingMs = remaining;
            return false;
        }
        state.running = false;
        state.remainingMs = 0;
        state.finished = true;
        state.finishedAt = now;
        return true;
    }

    private String formatTimer(long millis) {
        long totalSeconds = (millis + 999) / 1000;
        return String.format(Locale.US, "%02d:%02d", totalSeconds / 60, totalSeconds % 60);
    }

    /**
     * Avanza todos los temporizadores y pomodoros aunque su página no esté a la
     * vista. Devuelve true si alguno terminó (y avisa con sonido y vibración).
     */
    static boolean tickBackground(Context context) {
        long now = SystemClock.elapsedRealtime();
        boolean finished = false;
        for (TimerState state : TIMERS.values()) {
            if (advanceTimer(state, now)) finished = true;
        }
        for (PomodoroState state : POMODOROS.values()) {
            if (advancePomodoro(state, now)) finished = true;
        }
        if (finished) Feedback.alert(context);
        return finished;
    }

    /** Elimina estados de widgets que ya no existen en la configuración. */
    static void retainStates(List<Page> pages) {
        Set<String> ids = new HashSet<>();
        for (Page page : pages) {
            for (Widget w : page.landscape) ids.add(w.id);
            for (Widget w : page.portrait) ids.add(w.id);
        }
        Iterator<String> timers = TIMERS.keySet().iterator();
        while (timers.hasNext()) {
            if (!ids.contains(timers.next())) timers.remove();
        }
        Iterator<String> pomodoros = POMODOROS.keySet().iterator();
        while (pomodoros.hasNext()) {
            if (!ids.contains(pomodoros.next())) pomodoros.remove();
        }
    }

    // ---------------------------------------------------------------------
    // Checklist

    private void buildChecklist() {
        setGravity(Gravity.TOP);
        List<String> items = checklistItems();

        final SharedPreferences prefs = getContext().getSharedPreferences(
                "streamdeck_checklists", Context.MODE_PRIVATE);
        final String key = "done_" + widget.id;
        Set<String> checked = new HashSet<>(prefs.getStringSet(
                key, Collections.<String>emptySet()));

        int doneCount = 0;
        for (String item : items) {
            if (checked.contains(item)) doneCount++;
        }

        LinearLayout header = row();
        TextView label = text(upper(labelText()), compact ? 9 : 10, Theme.MUTED, true);
        label.setSingleLine(true);
        header.addView(label, new LinearLayout.LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f));
        final TextView counter = text(items.isEmpty() ? "" : doneCount + "/" + items.size(),
                compact ? 9 : 10, doneCount == items.size() && !items.isEmpty()
                        ? Theme.OK : Theme.MUTED, true);
        header.addView(counter);
        addView(header);

        if (items.isEmpty()) {
            TextView empty = text("Añade elementos en el PC.", compact ? 10 : 11,
                    Theme.MUTED, false);
            empty.setGravity(Gravity.CENTER);
            addView(empty, new LinearLayout.LayoutParams(
                    LayoutParams.MATCH_PARENT, 0, 1f));
            return;
        }

        LinearLayout list = new LinearLayout(getContext());
        list.setOrientation(VERTICAL);
        addView(list, new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, 0, 1f));

        final int total = items.size();
        final List<TextView> marks = new ArrayList<>();
        final List<TextView> names = new ArrayList<>();
        final List<String> shownItems = new ArrayList<>();

        int shown = Math.min(items.size(), Math.max(3, widget.h * 3));
        for (int i = 0; i < shown; i++) {
            final String item = items.get(i);
            boolean isChecked = checked.contains(item);

            LinearLayout row = row();
            row.setClickable(true);
            row.setFocusable(true);
            row.setPadding(0, dp(1), 0, dp(1));

            final TextView mark = text(isChecked ? "✓" : "○",
                    compact ? 11 : 12,
                    isChecked ? Theme.accent : Theme.MUTED, true);
            mark.setGravity(Gravity.CENTER);

            final TextView name = text(item, compact ? 10 : 11,
                    isChecked ? Theme.MUTED : Theme.TEXT, false);
            name.setSingleLine(true);
            name.setEllipsize(TextUtils.TruncateAt.END);
            if (isChecked) {
                name.setPaintFlags(name.getPaintFlags() | Paint.STRIKE_THRU_TEXT_FLAG);
            }

            marks.add(mark);
            names.add(name);
            shownItems.add(item);

            row.addView(mark, new LinearLayout.LayoutParams(dp(18), LayoutParams.WRAP_CONTENT));
            row.addView(name, new LinearLayout.LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f));
            row.setOnClickListener(v -> {
                Set<String> now = new HashSet<>(prefs.getStringSet(
                        key, Collections.<String>emptySet()));
                boolean nowChecked = !now.contains(item);
                if (nowChecked) {
                    now.add(item);
                } else {
                    now.remove(item);
                }
                prefs.edit().putStringSet(key, now).apply();

                applyCheckState(mark, name, nowChecked);
                updateChecklistCounter(counter, now, shownItems, total);
            });
            row.setOnLongClickListener(v -> {
                // Mantener pulsado = desmarcar todo.
                prefs.edit().remove(key).apply();
                for (int n = 0; n < marks.size(); n++) {
                    applyCheckState(marks.get(n), names.get(n), false);
                }
                updateChecklistCounter(counter, new HashSet<String>(), shownItems, total);
                return true;
            });

            list.addView(row, new LinearLayout.LayoutParams(
                    LayoutParams.MATCH_PARENT, 0, 1f));
        }

        if (items.size() > shown) {
            TextView more = text("+" + (items.size() - shown) + " más",
                    9, Theme.MUTED, false);
            more.setGravity(Gravity.CENTER);
            list.addView(more);
        }
    }

    private void applyCheckState(TextView mark, TextView name, boolean checked) {
        mark.setText(checked ? "✓" : "○");
        mark.setTextColor(checked ? Theme.accent : Theme.MUTED);
        name.setTextColor(checked ? Theme.MUTED : Theme.TEXT);
        if (checked) {
            name.setPaintFlags(name.getPaintFlags() | Paint.STRIKE_THRU_TEXT_FLAG);
        } else {
            name.setPaintFlags(name.getPaintFlags() & ~Paint.STRIKE_THRU_TEXT_FLAG);
        }
    }

    private void updateChecklistCounter(TextView counter, Set<String> done,
                                        List<String> items, int total) {
        int count = 0;
        for (String item : checklistItems()) {
            if (done.contains(item)) count++;
        }
        counter.setText(count + "/" + total);
        counter.setTextColor(count == total ? Theme.OK : Theme.MUTED);
    }

    private List<String> checklistItems() {
        List<String> items = new ArrayList<>();
        JSONArray list = widget.options.optJSONArray("items");
        if (list != null) {
            for (int i = 0; i < list.length(); i++) {
                String item = list.optString(i, "").trim();
                if (!item.isEmpty()) items.add(item);
            }
        }
        if (items.isEmpty()) {
            String raw = widget.optionString("text", widget.optionString("raw", ""));
            if (raw != null) {
                for (String part : raw.split("\\r?\\n|\\|")) {
                    String item = part.trim();
                    if (!item.isEmpty()) items.add(item);
                }
            }
        }
        return items;
    }

    // ---------------------------------------------------------------------
    // Pomodoro

    private void buildPomodoro() {
        long[] durations = resolvePomodoroDurations();
        long workMs = durations[0];
        long breakMs = durations[1];

        PomodoroState existing = POMODOROS.get(widget.id);
        if (existing == null || existing.workMs != workMs || existing.breakMs != breakMs) {
            existing = new PomodoroState(workMs, breakMs);
            POMODOROS.put(widget.id, existing);
        }
        pomodoroState = existing;

        setGravity(Gravity.CENTER);
        TextView label = text(upper(labelText()), compact ? 9 : 10, Theme.MUTED, true);
        label.setSingleLine(true);
        label.setGravity(Gravity.CENTER);
        addView(label);

        pomodoroValue = text("--:--", compact ? 26 : 30, Theme.TEXT, true);
        pomodoroValue.setIncludeFontPadding(false);
        pomodoroValue.setSingleLine(true);
        pomodoroValue.setGravity(Gravity.CENTER);
        addView(pomodoroValue);

        pomodoroHint = text("", 9, Theme.MUTED, false);
        pomodoroHint.setSingleLine(true);
        pomodoroHint.setGravity(Gravity.CENTER);
        addView(pomodoroHint);

        pomodoroBar = new BarView(getContext());
        LinearLayout.LayoutParams barLp = new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, dp(3));
        barLp.topMargin = dp(3);
        barLp.leftMargin = dp(4);
        barLp.rightMargin = dp(4);
        addView(pomodoroBar, barLp);

        setClickable(true);
        setFocusable(true);
        setOnClickListener(v -> togglePomodoro());
        setOnLongClickListener(v -> {
            pomodoroState.running = false;
            pomodoroState.workPhase = true;
            pomodoroState.remainingMs = pomodoroState.workMs;
            pomodoroState.endAt = 0;
            pomodoroState.completed = 0;
            updatePomodoro();
            return true;
        });
        updatePomodoro();
    }

    private long[] resolvePomodoroDurations() {
        double work = widget.optionDouble("workMinutes", Double.NaN);
        double rest = widget.optionDouble("breakMinutes", Double.NaN);
        if (Double.isNaN(work) || Double.isNaN(rest)) {
            String raw = widget.optionString("raw", null);
            if (raw == null || raw.trim().isEmpty()) {
                raw = widget.optionString("text", "");
            }
            String[] parts = raw == null ? new String[0] : raw.trim().split("[|/,;]");
            try {
                if (parts.length > 0 && !parts[0].trim().isEmpty()) {
                    work = Double.parseDouble(parts[0].trim().replace(',', '.'));
                }
                if (parts.length > 1 && !parts[1].trim().isEmpty()) {
                    rest = Double.parseDouble(parts[1].trim().replace(',', '.'));
                }
            } catch (NumberFormatException ignored) {
                // Fall back to the defaults below.
            }
        }
        if (Double.isNaN(work) || work <= 0) work = 25;
        if (Double.isNaN(rest) || rest <= 0) rest = 5;
        long workMs = (long) (Math.min(work, 180) * 60000);
        long breakMs = (long) (Math.min(rest, 60) * 60000);
        return new long[]{workMs, breakMs};
    }

    private void togglePomodoro() {
        if (pomodoroState == null) return;
        long now = SystemClock.elapsedRealtime();
        PomodoroState state = pomodoroState;
        if (state.running) {
            state.remainingMs = Math.max(0, state.endAt - now);
            state.running = false;
        } else {
            if (state.remainingMs <= 0) {
                state.remainingMs = state.workPhase ? state.workMs : state.breakMs;
            }
            state.endAt = now + state.remainingMs;
            state.running = true;
        }
        updatePomodoro();
    }

    /** @return true si la fase acaba de cambiar (trabajo ⇄ descanso). */
    private static boolean advancePomodoro(PomodoroState state, long now) {
        if (!state.running) return false;
        long remaining = state.endAt - now;
        if (remaining > 0) {
            state.remainingMs = remaining;
            return false;
        }
        if (state.workPhase) state.completed++;
        state.workPhase = !state.workPhase;
        state.remainingMs = state.workPhase ? state.workMs : state.breakMs;
        state.endAt = now + state.remainingMs;
        return true;
    }

    private void updatePomodoro() {
        if (pomodoroValue == null || pomodoroState == null) return;
        PomodoroState state = pomodoroState;
        advancePomodoro(state, SystemClock.elapsedRealtime());

        boolean work = state.workPhase;
        setIfChanged(pomodoroValue, formatTimer(state.remainingMs));
        int color = work ? Theme.TEXT : Theme.OK;
        if (pomodoroValue.getCurrentTextColor() != color) pomodoroValue.setTextColor(color);

        String phase = work ? "trabajo" : "descanso";
        String action;
        if (state.running) {
            action = "toca para pausar";
        } else if (state.remainingMs < phaseDuration()) {
            action = "en pausa · toca para seguir";
        } else {
            action = "toca para iniciar";
        }
        String done = state.completed > 0 ? " · " + state.completed + " " + Lang.t("hechos") : "";
        setIfChanged(pomodoroHint, Lang.t(phase) + " · " + Lang.t(action) + done);

        long total = phaseDuration();
        float left = total > 0 ? (float) state.remainingMs / (float) total : 0f;
        pomodoroBar.setValue(left, work ? Theme.accent : Theme.OK);
    }

    private long phaseDuration() {
        return pomodoroState.workPhase ? pomodoroState.workMs : pomodoroState.breakMs;
    }

    // ---------------------------------------------------------------------
    // Processes

    private void buildProcesses() {
        TextView label = text(upper(labelText()), compact ? 9 : 10, Theme.MUTED, true);
        label.setSingleLine(true);
        addView(label);

        int rows = Math.max(3, Math.min(9, widget.h * 3));
        processNames = new TextView[rows];
        processCpus = new TextView[rows];
        processIcons = new ImageView[rows];
        for (int i = 0; i < rows; i++) {
            LinearLayout row = row();
            row.setPadding(0, dp(1), 0, dp(1));
            ImageView icon = new ImageView(getContext());
            icon.setScaleType(ImageView.ScaleType.FIT_CENTER);
            icon.setVisibility(View.GONE);
            row.addView(icon, new LinearLayout.LayoutParams(dp(15), dp(15)));

            TextView name = text("", compact ? 9 : 10, Theme.TEXT, false);
            name.setSingleLine(true);
            name.setEllipsize(TextUtils.TruncateAt.END);
            LinearLayout.LayoutParams nameLp = new LinearLayout.LayoutParams(
                    0, LayoutParams.WRAP_CONTENT, 1f);
            nameLp.leftMargin = dp(4);
            row.addView(name, nameLp);

            TextView cpu = text("", compact ? 9 : 10, Theme.MUTED, false);
            cpu.setGravity(Gravity.END);
            cpu.setSingleLine(true);
            row.addView(cpu, new LinearLayout.LayoutParams(dp(36), LayoutParams.WRAP_CONTENT));

            processIcons[i] = icon;
            processNames[i] = name;
            processCpus[i] = cpu;
            addView(row, new LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f));
        }
        updateProcesses();
    }

    private void updateProcesses() {
        if (processNames == null) return;
        JSONObject data = DeckState.telemetry;
        JSONArray processes = data != null ? data.optJSONArray("processes") : null;

        for (int i = 0; i < processNames.length; i++) {
            JSONObject process = processes != null && i < processes.length()
                    ? processes.optJSONObject(i) : null;
            if (process == null) {
                setIfChanged(processNames[i], "");
                setIfChanged(processCpus[i], "");
                if (processIcons != null) processIcons[i].setVisibility(View.GONE);
                continue;
            }
            setIfChanged(processNames[i], process.optString("name", ""));
            setIfChanged(processCpus[i],
                    String.format(Locale.US, "%.0f%%", process.optDouble("cpu", 0)));
            if (processIcons != null) {
                String iconData = process.isNull("icon") ? "" : process.optString("icon", "");
                android.graphics.Bitmap bitmap = DeckState.decodeSmallIcon(iconData);
                if (bitmap != null) {
                    processIcons[i].setImageBitmap(bitmap);
                    processIcons[i].setVisibility(View.VISIBLE);
                } else {
                    processIcons[i].setImageDrawable(null);
                    processIcons[i].setVisibility(View.GONE);
                }
            }
        }
    }

    // ---------------------------------------------------------------------
    // Small media / OpenCode variants used for 1-row widgets

    private void buildMediaMini() {
        setGravity(Gravity.CENTER_VERTICAL);
        setClickable(true);
        setFocusable(true);
        setOnClickListener(v -> {
            Theme.flash(this);
            sink.onAction("media_playpause");
        });

        LinearLayout row = row();
        mediaIcon = new IconView(getContext(), IconView.PLAY, Theme.accent);
        row.addView(mediaIcon, new LinearLayout.LayoutParams(dp(26), dp(26)));

        LinearLayout info = new LinearLayout(getContext());
        info.setOrientation(VERTICAL);
        info.setGravity(Gravity.CENTER_VERTICAL);
        info.setPadding(dp(6), 0, 0, 0);
        mediaTitle = text("Sin reproducción", compact ? 12 : 14, Theme.TEXT, true);
        mediaTitle.setSingleLine(true);
        mediaTitle.setEllipsize(TextUtils.TruncateAt.END);
        mediaSubtitle = text("", compact ? 9 : 10, Theme.MUTED, false);
        mediaSubtitle.setSingleLine(true);
        mediaSubtitle.setEllipsize(TextUtils.TruncateAt.END);
        info.addView(mediaTitle);
        info.addView(mediaSubtitle);
        row.addView(info, new LinearLayout.LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f));

        addView(row, new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
        updateMediaMini();
    }

    private void updateMediaMini() {
        if (mediaTitle == null) return;
        JSONObject data = DeckState.telemetry;
        JSONObject media = data != null ? data.optJSONObject("media") : null;
        if (media == null || !media.optBoolean("active", false)) {
            setIfChanged(mediaTitle, "Sin reproducción");
            setIfChanged(mediaSubtitle, "Abre Spotify o YouTube");
            mediaIcon.setType(IconView.PLAY);
            return;
        }
        setIfChanged(mediaTitle, media.optString("title", "Sin título"));
        String artist = media.optString("artist", "");
        String status = media.optString("status", "");
        mediaIcon.setType("Playing".equalsIgnoreCase(status) ? IconView.PAUSE : IconView.PLAY);
        setIfChanged(mediaSubtitle, artist.isEmpty() ? spanishStatus(status) : artist);
    }

    private static String spanishStatus(String status) {
        if ("Playing".equalsIgnoreCase(status)) return Lang.t("Reproduciendo");
        if ("Paused".equalsIgnoreCase(status)) return Lang.t("En pausa");
        if ("Stopped".equalsIgnoreCase(status)) return Lang.t("Detenido");
        return status;
    }

    private void buildObs() {
        setGravity(Gravity.CENTER);
        setClickable(true);
        setFocusable(true);
        setOnClickListener(v -> {
            Theme.flash(this);
            sink.onAction(widget.id);
        });
        TextView label = text(widget.label.isEmpty() ? "OBS" : widget.label,
                compact ? 9 : 10, Theme.MUTED, true);
        label.setAllCaps(true);
        label.setSingleLine(true);
        obsValue = text("—", compact ? 20 : 26, Theme.TEXT, true);
        obsValue.setSingleLine(true);
        obsValue.setEllipsize(TextUtils.TruncateAt.END);
        obsDetail = text("", compact ? 9 : 10, Theme.MUTED, false);
        obsDetail.setSingleLine(true);
        addView(label);
        addView(obsValue);
        addView(obsDetail);
        Theme.pressEffect(this);
        updateObs();
    }

    private void updateObs() {
        JSONObject data = DeckState.telemetry;
        JSONObject obs = data != null ? data.optJSONObject("obs") : null;
        boolean connected = obs != null && obs.optBoolean("connected", false);
        String kind = widget.kind;
        String option = widget.optionString("text", "").trim();
        String value;
        String detail;
        int color = Theme.TEXT;
        if ("obs_scene".equals(kind)) {
            String configured = option;
            String current = obs != null ? obs.optString("currentScene", "-") : "-";
            value = connected ? (configured.isEmpty() ? current : configured) : "-";
            detail = connected
                    ? (configured.isEmpty() ? "Siguiente escena" : "Toca para cambiar")
                    : "OBS desconectado";
            color = connected ? Theme.TEXT : Theme.MUTED;
        } else if ("obs_stream".equals(kind)) {
            boolean active = connected && obs.optBoolean("streaming", false);
            value = active ? "EN VIVO" : "OFF";
            detail = "Transmisión";
            color = active ? Theme.BAD : Theme.MUTED;
        } else if ("obs_record".equals(kind)) {
            boolean active = connected && obs.optBoolean("recording", false);
            value = active ? "REC" : "OFF";
            detail = "Grabación";
            color = active ? Theme.BAD : Theme.MUTED;
        } else if ("obs_audio".equals(kind)) {
            boolean found = false;
            boolean muted = false;
            if (obs != null && obs.optJSONArray("audioInputs") != null) {
                JSONArray list = obs.optJSONArray("audioInputs");
                for (int i = 0; i < list.length(); i++) {
                    JSONObject item = list.optJSONObject(i);
                    if (item != null && option.equals(item.optString("name", ""))) {
                        found = true;
                        muted = item.optBoolean("muted", false);
                        break;
                    }
                }
            }
            if (!connected) {
                value = "-";
                detail = "OBS desconectado";
                color = Theme.MUTED;
            } else if (!found) {
                value = "ELEGIR";
                detail = option.isEmpty() ? "Fuente de audio" : option;
                color = Theme.WARN;
            } else {
                value = muted ? "MUTE" : "SONIDO";
                detail = option;
                color = muted ? Theme.BAD : Theme.OK;
            }
        } else if ("obs_source".equals(kind)) {
            boolean found = false;
            boolean enabled = false;
            if (obs != null && obs.optJSONArray("sceneItems") != null) {
                JSONArray list = obs.optJSONArray("sceneItems");
                for (int i = 0; i < list.length(); i++) {
                    JSONObject item = list.optJSONObject(i);
                    if (item != null && option.equals(item.optString("name", ""))) {
                        found = true;
                        enabled = item.optBoolean("enabled", false);
                        break;
                    }
                }
            }
            if (!connected) {
                value = "-";
                detail = "OBS desconectado";
                color = Theme.MUTED;
            } else if (!found) {
                value = "ELEGIR";
                detail = option.isEmpty() ? "Fuente de la escena" : option;
                color = Theme.WARN;
            } else {
                value = enabled ? "VISIBLE" : "OCULTA";
                detail = option;
                color = enabled ? Theme.OK : Theme.MUTED;
            }
        } else {
            boolean active = connected && obs.optBoolean("virtualCam", false);
            value = active ? "ON" : "OFF";
            detail = "Cámara virtual";
            color = active ? Theme.OK : Theme.MUTED;
        }
        setIfChanged(obsValue, value);
        setIfChanged(obsDetail, detail);
        obsValue.setTextColor(color);
    }

    private void buildOpenCodeMini() {
        setGravity(Gravity.CENTER_VERTICAL);
        openCodeStatus = text("SIN DATOS", compact ? 9 : 10, Theme.MUTED, true);
        openCodeStatus.setSingleLine(true);
        addView(openCodeStatus);

        openCodeTitle = text("Esperando al PC…", compact ? 12 : 14, Theme.TEXT, true);
        openCodeTitle.setSingleLine(true);
        openCodeTitle.setEllipsize(TextUtils.TruncateAt.END);
        addView(openCodeTitle);

        openCodeSubtitle = text("", compact ? 9 : 10, Theme.MUTED, false);
        openCodeSubtitle.setSingleLine(true);
        openCodeSubtitle.setEllipsize(TextUtils.TruncateAt.END);
        addView(openCodeSubtitle);
        updateOpenCodeMini();
    }

    private void updateOpenCodeMini() {
        if (openCodeTitle == null) return;
        JSONObject data = DeckState.telemetry;
        JSONObject agent = DeckState.agent(data, widget.optionString("provider", "opencode"));
        if (agent == null || !agent.optBoolean("ok", false)) {
            String name = agent != null ? agent.optString("name", "Agente") : "Agente";
            setIfChanged(openCodeStatus, "SIN CONEXIÓN");
            openCodeStatus.setTextColor(Theme.BAD);
            setIfChanged(openCodeTitle, Lang.t(name) + " " + Lang.t("no disponible"));
            setIfChanged(openCodeSubtitle, agent != null ? agent.optString("error", "") : "");
            return;
        }
        boolean active = agent.optBoolean("active", false);
        setIfChanged(openCodeStatus, active ? "● EN CURSO" : "INACTIVO");
        openCodeStatus.setTextColor(active ? Theme.OK : Theme.MUTED);
        setIfChanged(openCodeTitle, agent.optString("title", "Sin sesión activa"));
        String model = agent.optString("model", "—");
        setIfChanged(openCodeSubtitle, model);
    }

    // ---------------------------------------------------------------------
    // Formatting and helpers

    private String labelText() {
        if (!widget.label.isEmpty()) return widget.label;
        String metric = widget.metric == null ? "" : widget.metric.trim();
        if (!metric.isEmpty()) return metric;
        return "Widget";
    }

    private String upper(String value) {
        return value.toUpperCase(Locale.getDefault());
    }

    private static double optDouble(JSONObject object, String key, double fallback) {
        if (object == null || !object.has(key) || object.isNull(key)) return fallback;
        return object.optDouble(key, fallback);
    }

    private static JSONObject openCodeTokens(JSONObject opencode) {
        if (opencode == null || !opencode.optBoolean("ok", false)) return null;
        return opencode.optJSONObject("tokens");
    }

    private String formatTemp(double temp) {
        if (Double.isNaN(temp) || temp <= 0) return "";
        return Math.round(temp) + "°C";
    }

    private String formatMb(double mb) {
        if (mb < 1024) return String.format(Locale.US, "%.0f MB", mb);
        return String.format(Locale.US, "%.1f GB", mb / 1024.0);
    }

    private String formatBytes(long bytes) {
        if (bytes <= 0) return "0 B";
        double kb = bytes / 1024.0;
        if (kb < 1024) return String.format(Locale.US, "%.0f KB", kb);
        double mb = kb / 1024.0;
        if (mb < 1024) return String.format(Locale.US, "%.0f MB", mb);
        return String.format(Locale.US, "%.1f GB", mb / 1024.0);
    }

    private String formatRate(double kbps) {
        if (kbps < 1024) return String.format(Locale.US, "%.0f KB/s", kbps);
        return String.format(Locale.US, "%.1f MB/s", kbps / 1024.0);
    }

    private String formatUptime(long seconds) {
        long days = seconds / 86400;
        long hours = (seconds % 86400) / 3600;
        long minutes = (seconds % 3600) / 60;
        if (days > 0) return days + "d " + hours + "h";
        if (hours > 0) return hours + "h " + minutes + "m";
        return minutes + "m";
    }

    private String compact(long value) {
        if (value < 1000) return String.valueOf(value);
        if (value < 1_000_000) return String.format(Locale.US, "%.1fk", value / 1000.0);
        return String.format(Locale.US, "%.1fM", value / 1_000_000.0);
    }

    private String shortText(String value, int max) {
        if (value == null) return "";
        if (value.length() <= max) return value;
        return value.substring(0, Math.max(0, max - 1)) + "…";
    }

    private boolean hasCustomColor() {
        if (widget.color == null || widget.color.isEmpty()) return false;
        try {
            Color.parseColor(widget.color);
            return true;
        } catch (IllegalArgumentException ignored) {
            return false;
        }
    }

    private int widgetColorOr(int fallbackColor) {
        if (hasCustomColor()) return Color.parseColor(widget.color);
        return fallbackColor;
    }

    /** Evita relayouts: solo toca el TextView cuando el texto realmente cambió. */
    private static void setIfChanged(TextView view, String value) {
        if (view == null) return;
        if (value == null) value = "";
        value = Lang.t(value);
        CharSequence current = view.getText();
        if (current == null || !value.contentEquals(current)) {
            view.setText(value);
        }
    }

    private BatteryInfo batteryInfo() {
        long now = SystemClock.elapsedRealtime();
        if (cachedBattery != null && now - cachedBatteryAt < 10_000L) return cachedBattery;
        Intent battery = getContext().registerReceiver(
                null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        if (battery == null) return null;
        int level = battery.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
        int scale = battery.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
        int status = battery.getIntExtra(BatteryManager.EXTRA_STATUS, -1);
        if (level < 0 || scale <= 0) return null;
        int percent = Math.round(level * 100f / scale);
        boolean charging = status == BatteryManager.BATTERY_STATUS_CHARGING
                || status == BatteryManager.BATTERY_STATUS_FULL;
        cachedBattery = new BatteryInfo(percent, charging);
        cachedBatteryAt = now;
        return cachedBattery;
    }

    private static BatteryInfo cachedBattery;
    private static long cachedBatteryAt;

    private static class BatteryInfo {
        final int percent;
        final boolean charging;

        BatteryInfo(int percent, boolean charging) {
            this.percent = percent;
            this.charging = charging;
        }
    }

    private static class TimerState {
        final long durationMs;
        long remainingMs;
        long endAt;
        long finishedAt;
        boolean running;
        boolean finished;

        TimerState(long durationMs) {
            this.durationMs = durationMs;
            this.remainingMs = durationMs;
        }
    }

    private static class PomodoroState {
        final long workMs;
        final long breakMs;
        boolean workPhase = true;
        long remainingMs;
        long endAt;
        boolean running;
        int completed;

        PomodoroState(long workMs, long breakMs) {
            this.workMs = workMs;
            this.breakMs = breakMs;
            this.remainingMs = workMs;
        }
    }

    /** Icono dibujado para el clima, sin depender de fuentes de emoji. */
    private static class WeatherIconView extends View {
        private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private int code = -1;
        private boolean day = true;

        WeatherIconView(Context context) {
            super(context);
            paint.setStyle(Paint.Style.FILL);
        }

        void setWeather(int code, boolean day) {
            if (this.code == code && this.day == day) return;
            this.code = code;
            this.day = day;
            invalidate();
        }

        @Override
        protected void onDraw(Canvas canvas) {
            super.onDraw(canvas);
            float w = getWidth();
            float h = getHeight();
            if (w <= 0 || h <= 0) return;
            float cx = w / 2f;
            float cy = h / 2f;
            float r = Math.min(w, h) * 0.22f;
            paint.setStrokeWidth(Math.max(2f, r * 0.18f));
            paint.setStrokeCap(Paint.Cap.ROUND);

            boolean rain = (code >= 51 && code <= 67) || (code >= 80 && code <= 82);
            boolean snow = (code >= 71 && code <= 77) || code >= 85 && code <= 86;
            boolean storm = code >= 95;
            boolean cloud = code == 2 || code == 3 || code == 45 || code == 48 || rain || snow || storm || code < 0;

            if (!cloud || (code == 0 || code == 1)) {
                paint.setColor(code == 0 || code == 1 ? Theme.WARN : Theme.MUTED);
                canvas.drawCircle(cx, cy, r, paint);
                paint.setStyle(Paint.Style.STROKE);
                for (int i = 0; i < 8; i++) {
                    double angle = Math.PI * 2 * i / 8;
                    float x1 = cx + (float) Math.cos(angle) * (r * 1.35f);
                    float y1 = cy + (float) Math.sin(angle) * (r * 1.35f);
                    float x2 = cx + (float) Math.cos(angle) * (r * 1.8f);
                    float y2 = cy + (float) Math.sin(angle) * (r * 1.8f);
                    canvas.drawLine(x1, y1, x2, y2, paint);
                }
                paint.setStyle(Paint.Style.FILL);
                if (!cloud) return;
            }

            paint.setColor(Theme.TEXT);
            float cloudY = cy + r * 0.35f;
            canvas.drawCircle(cx - r * 0.55f, cloudY, r * 0.62f, paint);
            canvas.drawCircle(cx + r * 0.1f, cloudY - r * 0.25f, r * 0.8f, paint);
            canvas.drawCircle(cx + r * 0.72f, cloudY, r * 0.55f, paint);
            canvas.drawRect(cx - r * 0.55f, cloudY, cx + r * 0.72f, cloudY + r * 0.62f, paint);

            paint.setStrokeWidth(Math.max(2f, r * 0.15f));
            paint.setColor(storm ? Theme.WARN : (snow ? Theme.TEXT : Theme.accent));
            if (rain) {
                for (int i = -1; i <= 1; i++) {
                    float x = cx + i * r * 0.75f;
                    canvas.drawLine(x, cloudY + r * 0.95f, x - r * 0.2f, cloudY + r * 1.55f, paint);
                }
            } else if (snow) {
                for (int i = -1; i <= 1; i++) {
                    canvas.drawCircle(cx + i * r * 0.75f, cloudY + r * 1.25f, r * 0.13f, paint);
                }
            } else if (storm) {
                Path bolt = new Path();
                bolt.moveTo(cx + r * 0.1f, cloudY + r * 0.85f);
                bolt.lineTo(cx - r * 0.35f, cloudY + r * 1.7f);
                bolt.lineTo(cx + r * 0.15f, cloudY + r * 1.7f);
                bolt.lineTo(cx - r * 0.1f, cloudY + r * 2.35f);
                bolt.lineTo(cx + r * 0.55f, cloudY + r * 1.45f);
                bolt.lineTo(cx + r * 0.1f, cloudY + r * 1.45f);
                bolt.close();
                canvas.drawPath(bolt, paint);
            }
        }
    }

    /** Calendario nativo: mes completo o día actual; toca para alternar. */
    private class CalendarWidget extends View {
        private final Paint textPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint mutedPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint accentPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint cellPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final boolean compact;
        private boolean monthView = true;

        CalendarWidget(Context context, boolean compact) {
            super(context);
            this.compact = compact;
            textPaint.setTypeface(Typeface.DEFAULT_BOLD);
            mutedPaint.setColor(Theme.MUTED);
            accentPaint.setColor(Theme.accent);
            setClickable(true);
            setFocusable(true);
            setOnClickListener(v -> {
                monthView = !monthView;
                invalidate();
            });
        }

        private float sp(float value) {
            return value * Theme.fontScale * Theme.widgetScale;
        }

        @Override
        protected void onDraw(Canvas canvas) {
            super.onDraw(canvas);
            int w = getWidth();
            int h = getHeight();
            if (w <= 0 || h <= 0) return;
            Calendar now = Calendar.getInstance();
            if (monthView) {
                drawMonth(canvas, w, h, now);
            } else {
                drawDay(canvas, w, h, now);
            }
        }

        private void drawMonth(Canvas canvas, int w, int h, Calendar now) {
            String month = new java.text.SimpleDateFormat("MMMM yyyy", Locale.getDefault())
                    .format(now.getTime());
            String monthText = month.toUpperCase(Locale.getDefault());
            textPaint.setTextAlign(Paint.Align.CENTER);
            float titleSize = Math.max(sp(compact ? 9 : 10), Math.min(w * 0.062f, h * 0.12f));
            textPaint.setColor(Theme.TEXT);
            textPaint.setTextSize(titleSize);
            while (titleSize > sp(8) && textPaint.measureText(monthText) > w - 12) {
                titleSize -= 0.5f;
                textPaint.setTextSize(titleSize);
            }
            canvas.drawText(monthText, w / 2f, titleSize + h * 0.015f, textPaint);

            float top = titleSize + h * 0.015f + sp(compact ? 5 : 7);
            float cellW = w / 7f;
            float weekH = Math.max(sp(8), Math.min((h - top) * 0.07f, cellW * 0.44f));
            float gridTop = top + weekH;
            float cellH = Math.max(1f, (h - gridTop) / 6f);
            String[] week = new java.text.DateFormatSymbols(Locale.getDefault()).getShortWeekdays();
            mutedPaint.setTextSize(Math.max(sp(compact ? 8 : 9), Math.min(cellW * 0.36f, weekH * 0.7f)));
            mutedPaint.setTextAlign(Paint.Align.CENTER);
            for (int i = 0; i < 7; i++) {
                int index = i + 2;
                if (index > 7) index -= 7;
                String label = week[index];
                if (label != null && !label.isEmpty()) {
                    canvas.drawText(label.substring(0, 1).toUpperCase(Locale.getDefault()),
                            cellW * i + cellW / 2f, top + weekH * 0.72f, mutedPaint);
                }
            }

            Calendar first = (Calendar) now.clone();
            first.set(Calendar.DAY_OF_MONTH, 1);
            int offset = (first.get(Calendar.DAY_OF_WEEK) + 5) % 7; // lunes = 0
            int days = first.getActualMaximum(Calendar.DAY_OF_MONTH);
            textPaint.setTextAlign(Paint.Align.CENTER);
            float daySize = Math.max(sp(compact ? 8 : 9), Math.min(cellW, cellH) * 0.48f);
            textPaint.setTextSize(daySize);
            for (int day = 1; day <= days; day++) {
                int index = offset + day - 1;
                int col = index % 7;
                int row = index / 7;
                float left = col * cellW + cellW * 0.07f;
                float right = (col + 1) * cellW - cellW * 0.07f;
                float cellTop = gridTop + row * cellH + cellH * 0.08f;
                float cellBottom = gridTop + (row + 1) * cellH - cellH * 0.08f;
                boolean today = day == now.get(Calendar.DAY_OF_MONTH);
                cellPaint.setColor(today ? Theme.accent : 0x12FFFFFF);
                canvas.drawRoundRect(left, cellTop, right, cellBottom,
                        cellW * 0.18f, cellH * 0.18f, cellPaint);
                textPaint.setColor(today ? 0xFFFFFFFF : Theme.TEXT);
                float baseline = (cellTop + cellBottom) / 2f + daySize * 0.35f;
                canvas.drawText(Integer.toString(day),
                        (left + right) / 2f, baseline, textPaint);
            }
        }

        private void drawDay(Canvas canvas, int w, int h, Calendar now) {
            textPaint.setTextAlign(Paint.Align.CENTER);
            textPaint.setColor(Theme.TEXT);
            textPaint.setTextSize(Math.min(w, h) * 0.38f);
            canvas.drawText(
                    Integer.toString(now.get(Calendar.DAY_OF_MONTH)),
                    w / 2f, h * 0.48f, textPaint);
            float subSize = Math.max(sp(11), Math.min(w, h) * 0.105f);
            subSize = Math.min(subSize, h * 0.14f);
            mutedPaint.setTextSize(subSize);
            mutedPaint.setTextAlign(Paint.Align.CENTER);
            String weekday = new java.text.SimpleDateFormat("EEEE", Locale.getDefault())
                    .format(now.getTime());
            canvas.drawText(weekday.toUpperCase(Locale.getDefault()), w / 2f, h * 0.67f, mutedPaint);
            String month = new java.text.SimpleDateFormat("MMMM", Locale.getDefault())
                    .format(now.getTime());
            canvas.drawText(month.toUpperCase(Locale.getDefault()), w / 2f, h * 0.82f, mutedPaint);
        }
    }

    private LinearLayout row() {
        LinearLayout row = new LinearLayout(getContext());
        row.setOrientation(HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        return row;
    }

    private TextView text(String value, float sp, int color, boolean bold) {
        TextView view = new TextView(getContext());
        view.setText(Lang.t(value));
        view.setTextSize(sp * Theme.fontScale * Theme.widgetScale);
        view.setTextColor(color);
        view.setIncludeFontPadding(false);
        if (bold) view.setTypeface(Typeface.DEFAULT_BOLD);
        return view;
    }

    private int dp(int value) {
        return Math.round(getResources().getDisplayMetrics().density * value);
    }
}
