package com.lolmy.streamdeck;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Shader;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.View;

import org.json.JSONObject;

/**
 * Visualizador de audio reactivo al peak del PC. Sin captura de audio en el
 * móvil: recibe un valor 0..1 por los mensajes ligeros del bridge y genera las
 * bandas con una envolvente determinista. Pensado para consumir poco en el Y6.
 */
public class SoundView extends View {
    private static final int TICK_MS = 40;

    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint fillPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF rect = new RectF();
    private final Path path = new Path();
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final String style;
    private final String colorMode;
    private final int barCount;
    private final float sensitivity;
    private final float smoothing;
    private final int color1;
    private final int color2;
    private final int color3;
    private final float[] levels;
    private final float[] peaks;
    private boolean running;
    private long startedAt;

    private final Runnable tick = new Runnable() {
        @Override
        public void run() {
            if (!running) return;
            invalidate();
            handler.postDelayed(this, TICK_MS);
        }
    };

    public SoundView(Context context, JSONObject options) {
        super(context);
        JSONObject opts = options == null ? new JSONObject() : options;
        style = opts.optString("style", "bars").trim().toLowerCase(java.util.Locale.US);
        colorMode = opts.optString("colorMode", "gradient").trim().toLowerCase(java.util.Locale.US);
        barCount = Math.max(8, Math.min(64, opts.optInt("barCount", 32)));
        sensitivity = Math.max(0.2f, Math.min(1.5f, opts.optInt("sensitivity", 100) / 100f));
        smoothing = Math.max(0f, Math.min(0.95f, opts.optInt("smoothing", 55) / 100f));
        color1 = Theme.parseColor(opts.optString("color1", ""), Theme.accent);
        color2 = Theme.parseColor(opts.optString("color2", ""), 0xFFFF8A00);
        color3 = Theme.parseColor(opts.optString("color3", ""), 0xFF8B5CF6);
        levels = new float[barCount];
        peaks = new float[barCount];
        startedAt = SystemClock.uptimeMillis();
    }

    @Override
    protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        running = true;
        handler.postDelayed(tick, TICK_MS);
    }

    @Override
    protected void onDetachedFromWindow() {
        running = false;
        handler.removeCallbacks(tick);
        super.onDetachedFromWindow();
    }

    private void advance(float now) {
        float peak = DeckState.audioPeak;
        float smoothPeak = (float) Math.pow(peak, 0.75) * sensitivity;
        float attack = 0.45f + (1f - smoothing) * 0.35f;
        float decay = 0.07f + (1f - smoothing) * 0.10f;
        for (int i = 0; i < barCount; i++) {
            float f = (i + 1f) / barCount;
            float wave = 0.30f + 0.70f * (float) Math.pow(
                    Math.abs(Math.sin((i + 1) * 1.73f + now * 0.0023f)),
                    1.35f);
            float body = 1.12f - f * 0.42f;
            float target = smoothPeak * wave * body - 0.035f;
            // Reposo: una ondulación mínima mantiene el widget vivo sin audio.
            float idle = 0.16f + 0.10f
                    * (0.5f + 0.5f * (float) Math.sin(now * 0.0016f + i * 0.55f));
            target = Math.max(idle, Math.min(1f, target));
            float current = levels[i];
            float rate = target > current ? attack : decay;
            levels[i] = current + (target - current) * rate;
            if (levels[i] > peaks[i]) {
                peaks[i] = levels[i];
            } else {
                peaks[i] = Math.max(levels[i], peaks[i] - 0.012f);
            }
        }
    }

    private int colorAt(int index, float level, float now) {
        if ("rainbow".equals(colorMode)) {
            float hue = ((index * 8f) + now * 0.035f) % 360f;
            return Color.HSVToColor(new float[]{hue, 0.82f, 1f});
        }
        if ("gradient".equals(colorMode)) {
            float t = barCount <= 1 ? 0f : index / (float) (barCount - 1);
            if (t < 0.5f) return blend(color1, color2, t * 2f);
            return blend(color2, color3, (t - 0.5f) * 2f);
        }
        return blend(color1, 0xFFFFFFFF, Math.min(0.35f, level * 0.35f));
    }

    private static int blend(int a, int b, float t) {
        t = Math.max(0f, Math.min(1f, t));
        int ar = (a >> 16) & 0xff, ag = (a >> 8) & 0xff, ab = a & 0xff;
        int br = (b >> 16) & 0xff, bg = (b >> 8) & 0xff, bb = b & 0xff;
        return 0xff000000
                | (Math.round(ar + (br - ar) * t) << 16)
                | (Math.round(ag + (bg - ag) * t) << 8)
                | Math.round(ab + (bb - ab) * t);
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        int w = getWidth();
        int h = getHeight();
        if (w <= 0 || h <= 0) return;
        float now = SystemClock.uptimeMillis() - startedAt;
        advance(now);
        int pad = Math.max(2, Math.round(getResources().getDisplayMetrics().density * 5f));
        float left = pad;
        float top = pad;
        float right = w - pad;
        float bottom = h - pad;
        float width = right - left;
        float height = bottom - top;
        if (width <= 0 || height <= 0) return;

        if ("wave".equals(style)) {
            drawWave(canvas, left, top, right, bottom, now);
        } else if ("circle".equals(style)) {
            drawCircle(canvas, left, top, right, bottom, now);
        } else if ("dots".equals(style)) {
            drawDots(canvas, left, top, right, bottom, now);
        } else if ("mirror".equals(style)) {
            drawBars(canvas, left, top, right, bottom, now, true);
        } else {
            drawBars(canvas, left, top, right, bottom, now, false);
        }
    }

    private void drawBars(Canvas canvas, float left, float top, float right, float bottom,
                          float now, boolean mirror) {
        float gap = Math.max(1f, (right - left) * 0.006f);
        float slot = (right - left) / barCount;
        float barWidth = Math.max(1f, slot - gap);
        float mid = (top + bottom) / 2f;
        float maxHeight = (bottom - top) * (mirror ? 0.46f : 0.92f);
        for (int i = 0; i < barCount; i++) {
            float level = levels[i];
            float barHeight = Math.max(2f, maxHeight * level);
            float x = left + i * slot + gap / 2f;
            int color = colorAt(i, level, now);
            paint.setColor(color);
            if (mirror) {
                rect.set(x, mid - barHeight, x + barWidth, mid - 1f);
                canvas.drawRoundRect(rect, barWidth / 2f, barWidth / 2f, paint);
                rect.set(x, mid + 1f, x + barWidth, mid + barHeight);
                canvas.drawRoundRect(rect, barWidth / 2f, barWidth / 2f, paint);
            } else {
                rect.set(x, bottom - barHeight, x + barWidth, bottom);
                canvas.drawRoundRect(rect, barWidth / 2f, barWidth / 2f, paint);
            }
            if (!mirror) {
                paint.setColor(blend(color, 0xFFFFFFFF, 0.55f));
                canvas.drawCircle(x + barWidth / 2f, bottom - barHeight - 2f,
                        Math.max(1.2f, barWidth * 0.22f), paint);
            }
        }
    }

    private void drawWave(Canvas canvas, float left, float top, float right, float bottom,
                          float now) {
        path.reset();
        float mid = (top + bottom) / 2f;
        float maxHeight = (bottom - top) * 0.42f;
        int points = Math.max(24, barCount * 2);
        for (int i = 0; i < points; i++) {
            float t = i / (float) (points - 1);
            int index = Math.min(barCount - 1, Math.round(t * (barCount - 1)));
            float level = levels[index];
            float x = left + t * (right - left);
            float y = mid - level * maxHeight * (0.75f + 0.25f * (float) Math.sin(t * Math.PI));
            if (i == 0) path.moveTo(x, y);
            else path.lineTo(x, y);
        }
        int[] colors;
        if ("rainbow".equals(colorMode)) {
            colors = new int[]{0xFFFF4D4D, 0xFFFFB84D, 0xFF4DD964,
                    0xFF4DC7FF, 0xFF8B5CF6, 0xFFFF4DD2};
        } else if ("accent".equals(colorMode)) {
            colors = new int[]{color1, color1};
        } else {
            colors = new int[]{color1, color2, color3};
        }
        fillPaint.setStyle(Paint.Style.FILL);
        fillPaint.setShader(new LinearGradient(left, 0, right, 0,
                colors, null, Shader.TileMode.CLAMP));
        fillPaint.setAlpha(70);
        Path fill = new Path(path);
        fill.lineTo(right, bottom);
        fill.lineTo(left, bottom);
        fill.close();
        canvas.drawPath(fill, fillPaint);
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(Math.max(2f, (bottom - top) * 0.018f));
        paint.setStrokeCap(Paint.Cap.ROUND);
        paint.setShader(new LinearGradient(left, 0, right, 0,
                colors, null, Shader.TileMode.CLAMP));
        canvas.drawPath(path, paint);
        paint.setShader(null);
        paint.setStyle(Paint.Style.FILL);
    }

    private void drawCircle(Canvas canvas, float left, float top, float right, float bottom,
                            float now) {
        float cx = (left + right) / 2f;
        float cy = (top + bottom) / 2f;
        float radius = Math.min(right - left, bottom - top) * 0.22f;
        float barWidth = Math.max(2f, (right - left) * 0.018f);
        float maxLength = Math.min(right - left, bottom - top) * 0.24f;
        for (int i = 0; i < barCount; i++) {
            float angle = (float) (Math.PI * 2 * i / barCount - Math.PI / 2);
            float level = levels[i];
            float length = barWidth + maxLength * level;
            float x1 = cx + (float) Math.cos(angle) * radius;
            float y1 = cy + (float) Math.sin(angle) * radius;
            float x2 = cx + (float) Math.cos(angle) * (radius + length);
            float y2 = cy + (float) Math.sin(angle) * (radius + length);
            paint.setColor(colorAt(i, level, now));
            paint.setStrokeWidth(barWidth);
            paint.setStrokeCap(Paint.Cap.ROUND);
            paint.setStyle(Paint.Style.STROKE);
            canvas.drawLine(x1, y1, x2, y2, paint);
        }
        paint.setStyle(Paint.Style.FILL);
    }

    private void drawDots(Canvas canvas, float left, float top, float right, float bottom,
                          float now) {
        float slot = (right - left) / barCount;
        float maxHeight = (bottom - top) * 0.82f;
        for (int i = 0; i < barCount; i++) {
            float level = levels[i];
            float x = left + slot * (i + 0.5f);
            float y = bottom - maxHeight * level;
            float r = Math.max(1.5f, slot * 0.32f * (0.5f + level * 0.8f));
            paint.setColor(colorAt(i, level, now));
            canvas.drawCircle(x, y, r, paint);
        }
    }
}
