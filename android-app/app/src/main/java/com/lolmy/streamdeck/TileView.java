package com.lolmy.streamdeck;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import org.json.JSONObject;

import java.util.Locale;

public class TileView extends LinearLayout {
    public interface ActionSink {
        void onAction(String id);
    }

    private final String tileId;
    private final String tileType;
    private final String tileLabel;
    private final String tileIcon;
    private final String tileIconData;
    private final String tileProvider;
    private final ActionSink sink;
    private final boolean compact;

    private TextView tvOpenCodeStatus;
    private TextView tvOpenCodeTitle;
    private TextView tvOpenCodeMeta;
    private TextView tvOpenCodeTokens;

    private TextView tvMediaTitle;
    private TextView tvMediaArtist;
    private TextView tvMediaStatus;
    private ImageView artView;
    private TextView artPlaceholder;
    private IconView playIcon;
    private Bitmap lastArt;

    private BarView barCpu;
    private BarView barGpu;
    private BarView barRam;
    private BarView barDisk;
    private TextView tvCpu;
    private TextView tvGpu;
    private TextView tvRam;
    private TextView tvDisk;

    public TileView(Context context, Tile tile, ActionSink sink, boolean compact) {
        this(context, tile.id, tile.type, tile.label, tile.icon, null, "opencode", sink, compact);
    }

    public TileView(Context context, Widget widget, ActionSink sink, boolean compact) {
        this(context, widget.id, widget.kind, widget.label, widget.icon, widget.iconData,
                widget.optionString("provider", "opencode"), sink, compact);
    }

    private TileView(Context context, String id, String type, String label, String icon, String iconData,
                     String provider, ActionSink sink, boolean compact) {
        super(context);
        this.tileId = id;
        this.tileType = type;
        this.tileLabel = label == null ? "" : label;
        this.tileIcon = icon;
        this.tileIconData = iconData;
        this.tileProvider = provider;
        this.sink = sink;
        this.compact = compact;
        setOrientation(VERTICAL);
        setPadding(dp(compact ? 8 : 10), dp(compact ? 5 : 9),
                dp(compact ? 8 : 10), dp(compact ? 5 : 9));
        setBackground("app".equals(tileType) ? Theme.tileRipple(context) : Theme.tile(context));
        setMinimumHeight(dp(minHeightFor(tileType)));

        switch (tileType) {
            case "opencode":
                buildOpenCode();
                break;
            case "media":
                buildMedia();
                break;
            case "system":
                buildSystem();
                break;
            case "controls":
                buildControls();
                break;
            default:
                buildApp();
                break;
        }
    }

    public void update() {
        JSONObject data = DeckState.telemetry;
        switch (tileType) {
            case "opencode":
                updateOpenCode(data);
                break;
            case "media":
                updateMedia(data);
                break;
            case "system":
                updateSystem(data);
                break;
            default:
                break;
        }
    }

    private void buildOpenCode() {
        LinearLayout header = row();
        TextView label = text(tileLabel.toUpperCase(Locale.US), compact ? 10 : 11,
                Theme.MUTED, true);
        label.setLetterSpacing(0.08f);
        header.addView(label, new LinearLayout.LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f));
        tvOpenCodeStatus = text("SIN DATOS", compact ? 10 : 11, Theme.MUTED, true);
        header.addView(tvOpenCodeStatus);
        addView(header);

        tvOpenCodeTitle = text("Esperando al PC…", compact ? 14 : 15, Theme.TEXT, true);
        tvOpenCodeTitle.setMaxLines(2);
        tvOpenCodeTitle.setEllipsize(TextUtils.TruncateAt.END);
        LinearLayout.LayoutParams titleLp = new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT);
        titleLp.topMargin = dp(3);
        addView(tvOpenCodeTitle, titleLp);

        tvOpenCodeMeta = text("", compact ? 10 : 11, Theme.MUTED, false);
        tvOpenCodeMeta.setMaxLines(1);
        tvOpenCodeMeta.setEllipsize(TextUtils.TruncateAt.END);
        addView(tvOpenCodeMeta);

        tvOpenCodeTokens = text("", compact ? 9 : 10, Theme.TEXT, false);
        tvOpenCodeTokens.setTypeface(Typeface.MONOSPACE);
        addView(tvOpenCodeTokens);
    }

    private void buildMedia() {
        setGravity(Gravity.TOP);
        LinearLayout top = row();

        FrameLayout artFrame = new FrameLayout(getContext());
        GradientDrawable artBackground = new GradientDrawable();
        artBackground.setShape(GradientDrawable.RECTANGLE);
        artBackground.setColor(0xFF161620);
        artBackground.setCornerRadius(dp(12));
        artFrame.setBackground(artBackground);
        artFrame.setClipToOutline(true);
        artView = new ImageView(getContext());
        artView.setScaleType(ImageView.ScaleType.CENTER_CROP);
        artFrame.addView(artView,
                new FrameLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
        artPlaceholder = text("♪", compact ? 26 : 32, Theme.MUTED, false);
        artPlaceholder.setGravity(Gravity.CENTER);
        artFrame.addView(artPlaceholder,
                new FrameLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
        int artSize = dp(compact ? 64 : 84);
        LinearLayout.LayoutParams artLp = new LinearLayout.LayoutParams(artSize, artSize);
        artLp.setMargins(0, 0, dp(compact ? 10 : 14), 0);
        top.addView(artFrame, artLp);

        LinearLayout info = new LinearLayout(getContext());
        info.setOrientation(VERTICAL);
        info.setGravity(Gravity.CENTER_VERTICAL);

        tvMediaTitle = text("Sin reproducción", compact ? 15 : 17, Theme.TEXT, true);
        tvMediaTitle.setMaxLines(2);
        tvMediaTitle.setEllipsize(TextUtils.TruncateAt.END);
        tvMediaArtist = text("Esperando al PC…", compact ? 11 : 12, Theme.MUTED, false);
        tvMediaArtist.setMaxLines(1);
        tvMediaArtist.setEllipsize(TextUtils.TruncateAt.END);
        tvMediaStatus = text("—", compact ? 9 : 10, Theme.accent, true);
        tvMediaStatus.setLetterSpacing(0.08f);

        info.addView(tvMediaTitle);
        info.addView(tvMediaArtist);
        info.addView(tvMediaStatus);
        top.addView(info, new LinearLayout.LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f));
        LinearLayout.LayoutParams topLp = new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, 0, 1f);
        addView(top, topLp);

        LinearLayout buttons = row();
        buttons.setPadding(0, dp(compact ? 4 : 6), 0, 0);
        buttons.addView(mediaButton(IconView.PREV, "media_prev", false));
        FrameLayout play = mediaButton(IconView.PLAY, "media_playpause", true);
        playIcon = (IconView) play.getChildAt(0);
        buttons.addView(play);
        buttons.addView(mediaButton(IconView.NEXT, "media_next", false));
        addView(buttons);
    }

    private void buildSystem() {
        barCpu = new BarView(getContext());
        tvCpu = systemRow("CPU", barCpu);
        barGpu = new BarView(getContext());
        tvGpu = systemRow("GPU", barGpu);
        barRam = new BarView(getContext());
        tvRam = systemRow("RAM", barRam);
        barDisk = new BarView(getContext());
        tvDisk = systemRow("DISCO", barDisk);
    }

    private TextView systemRow(String labelText, BarView bar) {
        LinearLayout row = row();
        row.setPadding(0, dp(compact ? 1 : 3), 0, dp(compact ? 1 : 3));

        TextView label = text(labelText, compact ? 8 : 9, Theme.MUTED, true);
        label.setLetterSpacing(0.05f);
        row.addView(label, new LinearLayout.LayoutParams(dp(compact ? 32 : 36), LayoutParams.WRAP_CONTENT));

        LinearLayout.LayoutParams barLp = new LinearLayout.LayoutParams(0, dp(compact ? 4 : 5), 1f);
        barLp.setMargins(dp(compact ? 3 : 4), 0, dp(compact ? 3 : 4), 0);
        row.addView(bar, barLp);

        TextView value = text("—", compact ? 9 : 10, Theme.TEXT, false);
        value.setGravity(Gravity.END);
        row.addView(value, new LinearLayout.LayoutParams(dp(compact ? 56 : 62), LayoutParams.WRAP_CONTENT));
        addView(row, new LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f));
        return value;
    }

    private void buildControls() {
        addView(buttonRow(
                iconButton(IconView.VOL_DOWN, "VOL -", "volume_down"),
                iconButton(IconView.VOL_UP, "VOL +", "volume_up")
        ), new LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f));
        addView(buttonRow(
                iconButton(IconView.MUTE, "MUTE", "mute"),
                iconButton(IconView.LOCK, "BLOQ", "lock")
        ), new LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f));
        LinearLayout last = row();
        View sleep = iconButton(IconView.SLEEP, "SUSPENDER", "sleep");
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                0, LayoutParams.MATCH_PARENT, 1f);
        lp.setMargins(dp(compact ? 2 : 3), dp(compact ? 2 : 3),
                dp(compact ? 2 : 3), dp(compact ? 2 : 3));
        last.addView(sleep, lp);
        addView(last, new LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f));
    }

    private void buildApp() {
        setClickable(true);
        setFocusable(true);
        setGravity(Gravity.CENTER);
        setOnClickListener(v -> {
            Theme.flash(this);
            sink.onAction(tileId);
        });
        Theme.pressEffect(this);

        FrameLayout chip = new FrameLayout(getContext());
        GradientDrawable chipBackground = new GradientDrawable();
        chipBackground.setShape(GradientDrawable.RECTANGLE);
        chipBackground.setCornerRadius(dp(10));
        chipBackground.setColor(tileIconData != null && !tileIconData.isEmpty()
                ? 0x00000000
                : Theme.alpha(Theme.accent, 0.22f));
        chip.setBackground(chipBackground);
        TextView icon = text(tileIcon != null && !tileIcon.isEmpty() ? tileIcon : "◆",
                compact ? 18 : 22, Theme.TEXT, true);
        icon.setGravity(Gravity.CENTER);
        if (tileIconData != null && !tileIconData.isEmpty()) {
            if (DeckState.isGif(tileIconData)) {
                GifIconView gif = new GifIconView(getContext(), DeckState.decodeIconBytes(tileIconData));
                chip.addView(gif, new FrameLayout.LayoutParams(
                        LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
            } else {
                android.graphics.Bitmap bitmap = DeckState.decodeSmallIcon(tileIconData);
                if (bitmap != null) {
                    ImageView image = new ImageView(getContext());
                    image.setScaleType(ImageView.ScaleType.FIT_CENTER);
                    image.setImageBitmap(bitmap);
                    chip.addView(image, new FrameLayout.LayoutParams(
                            LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
                } else {
                    chip.addView(icon, new FrameLayout.LayoutParams(
                            LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
                }
            }
        } else {
            chip.addView(icon, new FrameLayout.LayoutParams(
                    LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
        }
        int chipSize = Math.round(dp(compact ? 32 : 40) * Theme.widgetScale);
        addView(chip, new LinearLayout.LayoutParams(chipSize, chipSize));

        TextView label = text(tileLabel, compact ? 12 : 14, Theme.TEXT, true);
        label.setGravity(Gravity.CENTER);
        label.setMaxLines(compact ? 1 : 2);
        label.setEllipsize(TextUtils.TruncateAt.END);
        LinearLayout.LayoutParams labelLp = new LinearLayout.LayoutParams(
                LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT);
        labelLp.topMargin = dp(compact ? 3 : 5);
        addView(label, labelLp);
    }

    private void updateOpenCode(JSONObject data) {
        if (data == null) {
            setOpenCode("SIN DATOS", Theme.MUTED, "Esperando al PC…", "", "");
            return;
        }
        JSONObject agent = DeckState.agent(data, tileProvider);
        if (agent == null || !agent.optBoolean("ok", false)) {
            String error = agent != null ? agent.optString("error", "") : "";
            String name = agent != null ? agent.optString("name", "Agente") : "Agente";
            setOpenCode("SIN CONEXIÓN", Theme.BAD, Lang.t(name) + " " + Lang.t("no disponible"), error, "");
            return;
        }
        boolean active = agent.optBoolean("active", false);
        String model = agent.optString("model", "—");
        String title = agent.optString("title", "Sin sesión activa");
        JSONObject tokens = agent.optJSONObject("tokens");
        long input = tokens != null ? tokens.optLong("input", 0) : 0;
        long output = tokens != null ? tokens.optLong("output", 0) : 0;
        long cache = tokens != null ? tokens.optLong("cacheRead", 0) : 0;

        setOpenCode(
                active ? "● EN CURSO" : "INACTIVO",
                active ? Theme.OK : Theme.MUTED,
                title,
                model,
                "IN " + compact(input) + "   OUT " + compact(output) + "   CACHE " + compact(cache)
        );
    }

    private void setOpenCode(String status, int statusColor, String title, String meta, String tokens) {
        setIfChanged(tvOpenCodeStatus, status);
        if (tvOpenCodeStatus.getCurrentTextColor() != statusColor) {
            tvOpenCodeStatus.setTextColor(statusColor);
        }
        setIfChanged(tvOpenCodeTitle, title);
        setIfChanged(tvOpenCodeMeta, meta);
        setIfChanged(tvOpenCodeTokens, tokens);
    }

    private void updateMedia(JSONObject data) {
        JSONObject media = data != null ? data.optJSONObject("media") : null;
        if (media == null || !media.optBoolean("active", false)) {
            setIfChanged(tvMediaTitle, "Sin reproducción");
            setIfChanged(tvMediaArtist, "Abre Spotify o YouTube");
            setIfChanged(tvMediaStatus, "—");
            playIcon.setType(IconView.PLAY);
            setArt(null);
            return;
        }
        setIfChanged(tvMediaTitle, media.optString("title", "Sin título"));
        setIfChanged(tvMediaArtist, media.optString("artist", ""));
        String status = media.optString("status", "");
        setIfChanged(tvMediaStatus, spanishStatus(status));
        playIcon.setType("Playing".equalsIgnoreCase(status) ? IconView.PAUSE : IconView.PLAY);
        setArt(DeckState.mediaArt);
    }

    private static String spanishStatus(String status) {
        if ("Playing".equalsIgnoreCase(status)) return "REPRODUCIENDO";
        if ("Paused".equalsIgnoreCase(status)) return "EN PAUSA";
        if ("Stopped".equalsIgnoreCase(status)) return "DETENIDO";
        return status.toUpperCase(Locale.US);
    }

    private void updateSystem(JSONObject data) {
        JSONObject system = data != null ? data.optJSONObject("system") : null;
        if (system == null) {
            setSystem(-1, Double.NaN, -1, Double.NaN, -1, -1);
            return;
        }

        JSONObject cpu = system.optJSONObject("cpu");
        int cpuLoad = cpu != null ? cpu.optInt("loadPercent", 0) : -1;
        double cpuTemp = cpu != null ? cpu.optDouble("tempC", Double.NaN) : Double.NaN;

        JSONObject gpu = system.optJSONObject("gpu");
        int gpuLoad = gpu != null && gpu.has("loadPercent") && !gpu.isNull("loadPercent")
                ? gpu.optInt("loadPercent", 0) : -1;
        double gpuTemp = gpu != null ? gpu.optDouble("tempC", Double.NaN) : Double.NaN;

        JSONObject mem = system.optJSONObject("mem");
        int memPercent = mem != null ? mem.optInt("usedPercent", 0) : -1;

        JSONObject disk = system.optJSONObject("disk");
        int diskPercent = disk != null ? disk.optInt("usedPercent", 0) : -1;

        setSystem(cpuLoad, cpuTemp, gpuLoad, gpuTemp, memPercent, diskPercent);
    }

    private void setSystem(int cpuLoad, double cpuTemp, int gpuLoad, double gpuTemp,
                           int memPercent, int diskPercent) {
        applyRow(tvCpu, barCpu, cpuLoad, tempSuffix(cpuTemp), "—");
        applyRow(tvGpu, barGpu, gpuLoad, tempSuffix(gpuTemp), "n/d");
        applyRow(tvRam, barRam, memPercent, "", "—");
        applyRow(tvDisk, barDisk, diskPercent, "", "—");
    }

    private void applyRow(TextView text, BarView bar, int percent, String suffix, String empty) {
        if (percent < 0) {
            setIfChanged(text, empty);
            bar.setValue(0f, Theme.accent);
        } else {
            setIfChanged(text, percent + "%" + suffix);
            bar.setValue(percent / 100f, barColor(percent));
        }
    }

    private int barColor(int percent) {
        if (percent >= 90) return Theme.BAD;
        if (percent >= 70) return Theme.WARN;
        return Theme.accent;
    }

    private void setArt(Bitmap art) {
        if (art == lastArt) return;
        lastArt = art;
        if (art != null) {
            artView.setImageBitmap(art);
            artPlaceholder.setVisibility(View.GONE);
        } else {
            artView.setImageDrawable(null);
            artPlaceholder.setVisibility(View.VISIBLE);
        }
    }

    /** Botón multimedia con icono; el hijo 0 del FrameLayout es el IconView. */
    private FrameLayout mediaButton(int icon, final String action, boolean accent) {
        final FrameLayout button = new FrameLayout(getContext());
        button.setBackground(Theme.buttonRipple(getContext(), accent));
        button.setClickable(true);
        button.setFocusable(true);
        button.setOnClickListener(v -> {
            Theme.flash(button);
            sink.onAction(action);
        });
        Theme.pressEffect(button);

        IconView iconView = new IconView(getContext(), icon, accent ? 0xFFFFFFFF : Theme.TEXT);
        button.addView(iconView, new FrameLayout.LayoutParams(
                dp(compact ? 18 : 22), dp(compact ? 18 : 22), Gravity.CENTER));

        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                0, dp(compact ? 30 : 36), 1f);
        lp.setMargins(dp(compact ? 2 : 3), 0, dp(compact ? 2 : 3), 0);
        button.setLayoutParams(lp);
        return button;
    }

    /** Botón de control: icono arriba y etiqueta pequeña debajo. */
    private View iconButton(int icon, String label, final String action) {
        final LinearLayout button = new LinearLayout(getContext());
        button.setOrientation(VERTICAL);
        button.setGravity(Gravity.CENTER);
        button.setBackground(Theme.buttonRipple(getContext(), false));
        button.setClickable(true);
        button.setFocusable(true);
        button.setOnClickListener(v -> {
            Theme.flash(button);
            sink.onAction(action);
        });
        Theme.pressEffect(button);

        int size = dp(compact ? 16 : 20);
        button.addView(new IconView(getContext(), icon, Theme.TEXT),
                new LinearLayout.LayoutParams(size, size));

        TextView caption = text(label, compact ? 7 : 8, Theme.MUTED, true);
        caption.setGravity(Gravity.CENTER);
        caption.setLetterSpacing(0.05f);
        caption.setSingleLine(true);
        LinearLayout.LayoutParams captionLp = new LinearLayout.LayoutParams(
                LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT);
        captionLp.topMargin = dp(1);
        button.addView(caption, captionLp);
        return button;
    }

    private LinearLayout buttonRow(View a, View b) {
        LinearLayout row = row();
        int margin = dp(compact ? 2 : 3);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                0, LayoutParams.MATCH_PARENT, 1f);
        lp.setMargins(margin, margin, margin, margin);
        a.setLayoutParams(lp);
        LinearLayout.LayoutParams lp2 = new LinearLayout.LayoutParams(
                0, LayoutParams.MATCH_PARENT, 1f);
        lp2.setMargins(margin, margin, margin, margin);
        b.setLayoutParams(lp2);
        row.addView(a);
        row.addView(b);
        return row;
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

    private static void setIfChanged(TextView view, String value) {
        if (view == null) return;
        if (value == null) value = "";
        value = Lang.t(value);
        CharSequence current = view.getText();
        if (current == null || !value.contentEquals(current)) {
            view.setText(value);
        }
    }

    private int minHeightFor(String type) {
        if (compact) {
            switch (type) {
                case "opencode": return 100;
                case "media": return 112;
                case "system": return 100;
                case "controls": return 114;
                default: return 72;
            }
        }
        switch (type) {
            case "opencode": return 110;
            case "media": return 140;
            case "system":
            case "controls": return 140;
            default: return 84;
        }
    }

    private String tempSuffix(double temp) {
        if (Double.isNaN(temp) || temp <= 0) return "";
        return " · " + Math.round(temp) + "°";
    }

    private String compact(long value) {
        if (value < 1000) return String.valueOf(value);
        if (value < 1_000_000) return String.format(Locale.US, "%.1fk", value / 1000.0);
        return String.format(Locale.US, "%.1fM", value / 1_000_000.0);
    }

    private int dp(int value) {
        return Math.round(getResources().getDisplayMetrics().density * value);
    }
}
