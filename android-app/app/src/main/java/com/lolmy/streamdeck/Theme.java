package com.lolmy.streamdeck;

import android.animation.AnimatorInflater;
import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.view.View;

import org.json.JSONObject;

/**
 * Apariencia compartida con el PC (acento, opacidad, escala de texto).
 *
 * <p>Todo se resuelve en tiempo de ejecución con objetos baratos: no hay
 * bitmaps ni librerías, así que cabe de sobra en 1 GB de RAM.</p>
 */
public final class Theme {
    public static final int TEXT = 0xFFF1F1F5;
    public static final int MUTED = 0xFF9A9AAB;
    public static final int OK = 0xFF54D38A;
    public static final int WARN = 0xFFF3C969;
    public static final int BAD = 0xFFFF6B6B;
    public static final int DEFAULT_ACCENT = 0xFF840000;

    public static volatile int accent = DEFAULT_ACCENT;
    public static volatile float opacity = 0.9f;
    public static volatile float fontScale = 1f;
    /** Minutos sin tocar la pantalla antes de atenuarla; 0 = nunca. */
    public static volatile int dimMinutes = 3;
    /** Si false, el móvil no anima el cambio de página. */
    public static volatile boolean animations = true;
    /** Idioma de la interfaz: es, en, zh, ja. */
    public static volatile String language = "es";
    /** Mostrar la barra superior con hora, página, conexión y batería. */
    public static volatile boolean showTopBar = true;
    /** Qué mostrar al desconectarse el PC: clock, image o background. */
    public static volatile String disconnectMode = "clock";
    /** Escala del contenido de los widgets (0.7–1.3). */
    public static volatile float widgetScale = 1f;
    /** Cuadrícula configurable desde el PC. */
    public static volatile int gridLandscapeColumns = 6;
    public static volatile int gridLandscapeRows = 4;
    public static volatile int gridPortraitColumns = 4;
    public static volatile int gridPortraitRows = 6;
    /** Brillo de la ventana (0.1–1.0). */
    public static volatile float brightness = 1f;
    public static volatile float widgetOpacity = 0.88f;
    public static volatile float uiBrightness = 1f;
    /** Tema del editor (auto, light, dark); el móvil conserva su superficie oscura. */
    public static volatile String themeMode = "auto";
    /** Opciones de fondo del editor compartidas para futuras vistas móviles. */
    public static volatile boolean bgImageEnabled = false;
    public static volatile boolean bgTranslucentEnabled = false;
    public static volatile float bgImageBrightness = 1f;
    public static volatile float bgCardTransparency = 0.12f;
    public static volatile float bgCardBlur = 8f;
    public static volatile String bgTranslucentPerf = "high";
    public static volatile boolean roundedFrame = true;
    public static volatile String themeProfile = "crimson";
    public static volatile int surfaceTop = 0xFF1F1F24;
    public static volatile int surfaceBottom = 0xFF16161A;
    public static volatile int surfaceBorder = 0xFF2B2B31;

    private Theme() {
    }

    /** Lee {@code settings} del mensaje config. Valores inválidos se ignoran. */
    public static void apply(JSONObject settings) {
        if (settings == null) return;
        String hex = settings.optString("accent", "");
        int parsed = parseColor(hex, DEFAULT_ACCENT);
        accent = parsed;
        opacity = clamp((float) settings.optDouble("opacity", 0.9), 0.3f, 1f);
        fontScale = clamp((float) settings.optDouble("font_scale", 1.0), 0.8f, 1.5f);
        dimMinutes = Math.max(0, Math.min(60, settings.optInt("dim_minutes", 3)));
        animations = settings.optBoolean("animations", true);
        String lang = settings.optString("language", "es").trim().toLowerCase(java.util.Locale.US);
        if (!"en".equals(lang) && !"zh".equals(lang) && !"ja".equals(lang)) lang = "es";
        language = lang;
        showTopBar = settings.optBoolean("show_top_bar", true);
        String mode = settings.optString("disconnect_mode", "clock").trim().toLowerCase(java.util.Locale.US);
        if (!"image".equals(mode) && !"background".equals(mode)) mode = "clock";
        disconnectMode = mode;
        widgetScale = clamp((float) settings.optDouble("widget_scale", 1.0), 0.7f, 1.3f);
        gridLandscapeColumns = clampInt(settings.optInt("grid_landscape_columns", 6), 3, 10);
        gridLandscapeRows = clampInt(settings.optInt("grid_landscape_rows", 4), 2, 8);
        gridPortraitColumns = clampInt(settings.optInt("grid_portrait_columns", 4), 3, 10);
        gridPortraitRows = clampInt(settings.optInt("grid_portrait_rows", 6), 2, 8);
        brightness = clamp(settings.optInt("brightness", 100) / 100f, 0.1f, 1f);
        widgetOpacity = clamp(settings.optInt("widget_opacity", 88) / 100f, 0.15f, 1f);
        uiBrightness = clamp(settings.optInt("ui_brightness", 100) / 100f, 0.6f, 1.4f);
        themeMode = settings.optString("theme_mode", "auto").trim().toLowerCase(java.util.Locale.US);
        if (!"light".equals(themeMode) && !"dark".equals(themeMode)) themeMode = "auto";
        bgImageEnabled = settings.optBoolean("bg_image_enabled", false);
        bgTranslucentEnabled = settings.optBoolean("bg_translucent_enabled", false) && !bgImageEnabled;
        bgImageBrightness = clamp(settings.optInt("bg_image_brightness", 100) / 100f, 0.2f, 1.5f);
        bgCardTransparency = clamp(settings.optInt("bg_card_transparency", 12) / 100f, 0f, 0.85f);
        bgCardBlur = clamp((float) settings.optDouble("bg_card_blur", 8), 0f, 24f);
        bgTranslucentPerf = settings.optString("bg_translucent_perf", "high").trim().toLowerCase(java.util.Locale.US);
        if (!"balanced".equals(bgTranslucentPerf) && !"low".equals(bgTranslucentPerf)) bgTranslucentPerf = "high";
        roundedFrame = settings.optBoolean("rounded_frame", true);
        themeProfile = settings.optString("theme_profile", "crimson").trim().toLowerCase(java.util.Locale.US);
        switch (themeProfile) {
            case "rosewood":
                surfaceTop = 0xFF2A1920;
                surfaceBottom = 0xFF1F1318;
                surfaceBorder = 0xFF3A262E;
                break;
            case "ember":
                surfaceTop = 0xFF2B1F18;
                surfaceBottom = 0xFF201712;
                surfaceBorder = 0xFF3D2C23;
                break;
            case "forest":
                surfaceTop = 0xFF1B2820;
                surfaceBottom = 0xFF141E18;
                surfaceBorder = 0xFF2A3B30;
                break;
            case "abyss":
                surfaceTop = 0xFF1A2029;
                surfaceBottom = 0xFF12181F;
                surfaceBorder = 0xFF293440;
                break;
            case "amethyst":
                surfaceTop = 0xFF241B2E;
                surfaceBottom = 0xFF1A1322;
                surfaceBorder = 0xFF342844;
                break;
            case "amber":
                surfaceTop = 0xFF2B2418;
                surfaceBottom = 0xFF201A10;
                surfaceBorder = 0xFF3E3523;
                break;
            case "creeper":
                surfaceTop = 0xFF1D2A1A;
                surfaceBottom = 0xFF141F13;
                surfaceBorder = 0xFF2C3F2A;
                break;
            case "midnight":
                surfaceTop = 0xFF111114;
                surfaceBottom = 0xFF0B0B0E;
                surfaceBorder = 0xFF232328;
                break;
            case "crimson":
            default:
                surfaceTop = 0xFF1F1F24;
                surfaceBottom = 0xFF16161A;
                surfaceBorder = 0xFF2B2B31;
                break;
        }
        if ("creeper".equals(themeProfile) && (parsed == 0xFFE53955 || parsed == 0xFF840000)) {
            accent = 0xFF4F9A2F;
        }
    }

    public static int gridColumns(boolean landscape) {
        return landscape ? gridLandscapeColumns : gridPortraitColumns;
    }

    public static int gridRows(boolean landscape) {
        return landscape ? gridLandscapeRows : gridPortraitRows;
    }

    private static int clampInt(int value, int min, int max) {
        return Math.max(min, Math.min(max, value));
    }

    public static int parseColor(String hex, int fallback) {
        if (hex == null || hex.isEmpty()) return fallback;
        try {
            return Color.parseColor(hex.trim());
        } catch (IllegalArgumentException ignored) {
            return fallback;
        }
    }

    public static float clamp(float v, float min, float max) {
        return Math.max(min, Math.min(max, v));
    }

    /** Mismo color con otra opacidad (0..1). */
    public static int alpha(int color, float a) {
        int alpha = Math.round(clamp(a, 0f, 1f) * 255f);
        return (color & 0x00FFFFFF) | (alpha << 24);
    }

    /** Verde, ámbar o rojo según el porcentaje de uso. */
    public static int usageColor(float percent) {
        if (percent >= 90f) return BAD;
        if (percent >= 70f) return WARN;
        return OK;
    }

    /** Igual que {@link #usageColor} pero para temperaturas en °C. */
    public static int tempColor(float celsius) {
        if (celsius >= 85f) return BAD;
        if (celsius >= 70f) return WARN;
        return OK;
    }

    /** Batería: poca carga es lo malo. */
    public static int batteryColor(float percent) {
        if (percent <= 15f) return BAD;
        if (percent <= 35f) return WARN;
        return OK;
    }

    public static GradientDrawable tile(Context context) {
        float density = context.getResources().getDisplayMetrics().density;
        float a = clamp(widgetOpacity, 0.15f, 1f);
        GradientDrawable drawable = new GradientDrawable(
                GradientDrawable.Orientation.TOP_BOTTOM,
                new int[]{alpha(surfaceTop, a), alpha(surfaceBottom, a)});
        drawable.setShape(GradientDrawable.RECTANGLE);
        drawable.setCornerRadius(8f * density);
        drawable.setStroke(Math.max(1, Math.round(density)), surfaceBorder);
        return drawable;
    }

    public static Drawable tileRipple(Context context) {
        return new RippleDrawable(
                ColorStateList.valueOf(alpha(accent, 0.28f)), tile(context), null);
    }

    public static GradientDrawable button(Context context, boolean filled) {
        float density = context.getResources().getDisplayMetrics().density;
        GradientDrawable drawable = new GradientDrawable();
        drawable.setShape(GradientDrawable.RECTANGLE);
        drawable.setCornerRadius(6f * density);
        if (filled) {
            drawable.setColor(accent);
        } else {
            drawable.setColor(0x26FFFFFF);
            drawable.setStroke(Math.max(1, Math.round(density)), 0x33FFFFFF);
        }
        return drawable;
    }

    public static Drawable buttonRipple(Context context, boolean filled) {
        int ripple = filled ? 0x55FFFFFF : alpha(accent, 0.35f);
        return new RippleDrawable(
                ColorStateList.valueOf(ripple), button(context, filled), null);
    }

    /** Escala suave al pulsar. No hace nada si el recurso no se puede cargar. */
    public static void pressEffect(View view) {
        try {
            view.setStateListAnimator(AnimatorInflater.loadStateListAnimator(
                    view.getContext(), R.animator.press_scale));
        } catch (Exception ignored) {
            // Sin animación: el ripple sigue funcionando.
        }
    }

    /** Destello corto para confirmar que se envió una acción. */
    public static void flash(View view) {
        if (view == null) return;
        view.animate().cancel();
        view.setAlpha(0.55f);
        view.animate().alpha(1f).setDuration(240L).start();
    }
}
