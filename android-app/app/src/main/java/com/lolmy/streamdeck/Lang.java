package com.lolmy.streamdeck;

import android.content.Context;
import android.content.res.AssetManager;

import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.util.Locale;

/**
 * Traducciones de la interfaz. El diccionario vive en {@code assets/i18n.json}
 * y es el mismo que usa el editor del PC.
 */
public final class Lang {
    private static JSONObject dict;
    private static boolean loaded;

    private Lang() {
    }

    public static synchronized void init(Context context) {
        if (loaded || context == null) return;
        loaded = true;
        try {
            AssetManager assets = context.getApplicationContext().getAssets();
            InputStream in = assets.open("i18n.json");
            ByteArrayOutputStream buffer = new ByteArrayOutputStream();
            byte[] chunk = new byte[8192];
            int read;
            while ((read = in.read(chunk)) > 0) buffer.write(chunk, 0, read);
            in.close();
            dict = new JSONObject(new String(buffer.toByteArray(), "UTF-8"));
        } catch (Exception ignored) {
            dict = null;
        }
    }

    /** Traduce un texto exacto. Si no hay idioma o entrada, devuelve el original. */
    public static String t(String text) {
        if (text == null || text.isEmpty() || dict == null) return text;
        String lang = Theme.language;
        if (lang == null || lang.isEmpty() || "es".equals(lang.toLowerCase(Locale.US))) return text;
        JSONObject entry = dict.optJSONObject(text);
        if (entry == null) return text;
        String value = entry.optString(lang, "");
        return value.isEmpty() ? text : value;
    }

    /** Traduce conservando un sufijo dinámico, p. ej. "12 aplicaciones". */
    public static String tCount(String text) {
        if (text == null || dict == null) return text;
        int space = text.indexOf(' ');
        if (space <= 0) return t(text);
        String number = text.substring(0, space);
        String rest = text.substring(space + 1);
        if (!number.matches("\\d+")) return t(text);
        String lang = Theme.language;
        if ("en".equals(lang)) return number + " apps";
        if ("zh".equals(lang)) return number + " 个应用";
        if ("ja".equals(lang)) return number + " 件のアプリ";
        return text;
    }
}
