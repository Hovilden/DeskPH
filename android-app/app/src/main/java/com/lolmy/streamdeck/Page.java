package com.lolmy.streamdeck;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/**
 * A deck page with a landscape and a portrait widget layout.
 */
public class Page {
    public final String id;
    public final String name;
    public final List<Widget> landscape;
    public final List<Widget> portrait;

    public Page(String id, String name, List<Widget> landscape, List<Widget> portrait) {
        this.id = id == null || id.isEmpty() ? "page" : id;
        this.name = name == null || name.isEmpty() ? "Página" : name;
        this.landscape = landscape == null
                ? Collections.<Widget>emptyList()
                : Collections.unmodifiableList(landscape);
        this.portrait = portrait == null
                ? Collections.<Widget>emptyList()
                : Collections.unmodifiableList(portrait);
    }

    public static Page fromJson(JSONObject object, int index) {
        if (object == null) return null;
        String id = object.optString("id", "");
        if (id.isEmpty()) id = "page_" + index;
        String name = object.optString("name", "Página " + (index + 1));
        return new Page(
                id,
                name,
                parseWidgets(object.optJSONArray("landscape")),
                parseWidgets(object.optJSONArray("portrait"))
        );
    }

    private static List<Widget> parseWidgets(JSONArray array) {
        List<Widget> widgets = new ArrayList<>();
        if (array == null) return widgets;
        for (int i = 0; i < array.length(); i++) {
            Widget widget = Widget.fromJson(array.optJSONObject(i), i);
            if (widget != null) widgets.add(widget);
        }
        return widgets;
    }

    /**
     * Widgets for the current orientation. If the configured orientation list
     * is empty (for example a config that only defines landscape), fall back to
     * the other list so the panel is never blank.
     */
    public List<Widget> widgets(boolean isLandscape) {
        List<Widget> primary = isLandscape ? landscape : portrait;
        if (!primary.isEmpty()) return primary;
        return isLandscape ? portrait : landscape;
    }
}
