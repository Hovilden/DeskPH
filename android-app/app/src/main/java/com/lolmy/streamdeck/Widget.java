package com.lolmy.streamdeck;

import org.json.JSONObject;

/**
 * One configurable widget placed inside a {@link Page} grid.
 *
 * <p>Mirrors the Rust {@code Widget} struct from desktop/src/config.rs. Widgets
 * are immutable once parsed; the activity rebuilds the views when a new config
 * version arrives.</p>
 */
public class Widget {
    public final String id;
    public final String kind;
    public final int x;
    public final int y;
    public final int w;
    public final int h;
    public final String label;
    public final String icon;
    public final String iconData;
    public final String imageData;
    public final String metric;
    public final String color;
    public final JSONObject options;
    public final boolean hasAction;

    public Widget(String id, String kind, int x, int y, int w, int h, String label,
                  String icon, String iconData, String imageData, String metric, String color,
                  JSONObject options, boolean hasAction) {
        this.id = id == null ? "" : id;
        this.kind = kind == null || kind.isEmpty() ? "text" : kind;
        this.x = x;
        this.y = y;
        this.w = Math.max(1, w);
        this.h = Math.max(1, h);
        this.label = label == null ? "" : label;
        this.icon = icon;
        this.iconData = iconData;
        this.imageData = imageData;
        this.metric = metric;
        this.color = color;
        this.options = options == null ? new JSONObject() : options;
        this.hasAction = hasAction;
    }

    public static Widget fromJson(JSONObject object, int index) {
        if (object == null) return null;

        String id = object.optString("id", "");
        if (id.isEmpty()) id = "widget_" + index;
        String kind = object.optString("type", "stat");
        String label = object.optString("label", id);
        String icon = object.isNull("icon") ? null : object.optString("icon", null);
        String iconData = null;
        if (object.has("iconData") && !object.isNull("iconData")) {
            iconData = object.optString("iconData", null);
        } else if (object.has("icon_data") && !object.isNull("icon_data")) {
            iconData = object.optString("icon_data", null);
        }
        String metric = object.isNull("metric") ? null : object.optString("metric", null);
        String color = object.isNull("color") ? null : object.optString("color", null);
        String imageData = null;
        if (object.has("imageData") && !object.isNull("imageData")) {
            imageData = object.optString("imageData", null);
        } else if (object.has("image_data") && !object.isNull("image_data")) {
            imageData = object.optString("image_data", null);
        }

        JSONObject options = object.optJSONObject("options");
        if (options == null) {
            options = new JSONObject();
            Object raw = object.opt("options");
            if (raw instanceof String) {
                String value = (String) raw;
                try {
                    options.put("text", value);
                    options.put("raw", value);
                    if ("timer".equals(kind)) {
                        double minutes = Double.parseDouble(value.trim().replace(',', '.'));
                        if (minutes > 0) options.put("minutes", minutes);
                    }
                } catch (Exception ignored) {
                    // Options are optional; a malformed value just means no text.
                }
            }
        }

        boolean hasAction = object.has("action") && !object.isNull("action");
        return new Widget(
                id,
                kind,
                object.optInt("x", 0),
                object.optInt("y", 0),
                object.optInt("w", 1),
                object.optInt("h", 1),
                label,
                icon,
                iconData,
                imageData,
                metric,
                color,
                options,
                hasAction
        );
    }

    public String optionString(String key, String fallback) {
        String value = options.optString(key, null);
        if (value == null && "provider".equals(key)) {
            value = options.optString("raw", null);
        }
        return value == null ? fallback : value;
    }

    public double optionDouble(String key, double fallback) {
        double value = options.optDouble(key, Double.NaN);
        return Double.isNaN(value) ? fallback : value;
    }

    /** Text used by notes / text widgets. Accepts common option names. */
    public String text() {
        String value = optionString("text", null);
        if (value == null) value = optionString("body", null);
        if (value == null) value = optionString("content", null);
        return value == null ? "" : value.replace('|', '\n');
    }
}
