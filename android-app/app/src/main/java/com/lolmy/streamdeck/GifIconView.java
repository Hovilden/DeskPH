package com.lolmy.streamdeck;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Rect;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.View;

import java.io.ByteArrayInputStream;

/**
 * Icono GIF animado sin android.graphics.Movie (que provoca SIGSEGV en algunos
 * GIFs bajo Android 5.1). Decodifica los fotogramas con {@link GifDecoder} y
 * los dibuja escalados al tamaño del view.
 */
public class GifIconView extends View {
    private static final int MAX_FRAME_PX = 128;
    private static final int TICK_MS = 30;

    private final Bitmap[] frames;
    private final int[] delays;
    private final Paint paint = new Paint(Paint.FILTER_BITMAP_FLAG);
    private final Rect dest = new Rect();
    private final Handler handler = new Handler(Looper.getMainLooper());
    private int index;
    private long frameStartedAt;
    private boolean running;

    private final Runnable tick = new Runnable() {
        @Override
        public void run() {
            if (!running || frames.length < 2) return;
            long now = SystemClock.uptimeMillis();
            if (now - frameStartedAt >= delays[index]) {
                index = (index + 1) % frames.length;
                frameStartedAt = now;
            }
            invalidate();
            handler.postDelayed(this, TICK_MS);
        }
    };

    public GifIconView(Context context, byte[] data) {
        super(context);
        Bitmap[] decoded = new Bitmap[0];
        int[] times = new int[0];
        if (data != null && data.length > 0) {
            try {
                GifDecoder decoder = new GifDecoder();
                int status = decoder.read(new ByteArrayInputStream(data));
                if (status == GifDecoder.STATUS_OK) {
                    int count = decoder.getFrameCount();
                    if (count > 0) {
                        decoded = new Bitmap[count];
                        times = new int[count];
                        for (int i = 0; i < count; i++) {
                            Bitmap frame = decoder.getFrame(i);
                            if (frame == null) {
                                decoded[i] = null;
                                times[i] = 100;
                                continue;
                            }
                            int max = Math.max(frame.getWidth(), frame.getHeight());
                            if (max > MAX_FRAME_PX) {
                                float scale = MAX_FRAME_PX / (float) max;
                                int w = Math.max(1, Math.round(frame.getWidth() * scale));
                                int h = Math.max(1, Math.round(frame.getHeight() * scale));
                                Bitmap small = Bitmap.createScaledBitmap(frame, w, h, true);
                                decoded[i] = small;
                            } else {
                                decoded[i] = frame;
                            }
                            int delay = decoder.getDelay(i);
                            times[i] = delay > 0 ? delay : 100;
                        }
                    }
                }
            } catch (Exception | OutOfMemoryError ignored) {
                decoded = new Bitmap[0];
                times = new int[0];
            }
        }
        frames = decoded;
        delays = times;
    }

    @Override
    protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        running = true;
        frameStartedAt = SystemClock.uptimeMillis();
        if (frames.length > 1) handler.postDelayed(tick, TICK_MS);
    }

    @Override
    protected void onDetachedFromWindow() {
        running = false;
        handler.removeCallbacks(tick);
        super.onDetachedFromWindow();
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        if (frames.length == 0) return;
        Bitmap frame = frames[index];
        if (frame == null) return;
        int w = getWidth();
        int h = getHeight();
        if (w <= 0 || h <= 0) return;
        float scale = Math.min(w / (float) frame.getWidth(), h / (float) frame.getHeight());
        int dw = Math.round(frame.getWidth() * scale);
        int dh = Math.round(frame.getHeight() * scale);
        int left = (w - dw) / 2;
        int top = (h - dh) / 2;
        dest.set(left, top, left + dw, top + dh);
        canvas.drawBitmap(frame, null, dest, paint);
    }
}
