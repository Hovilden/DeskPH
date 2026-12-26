package com.lolmy.streamdeck;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Path;
import android.util.AttributeSet;
import android.widget.FrameLayout;

/**
 * FrameLayout que recorta su contenido a un rectángulo redondeado. Se usa para
 * las esquinas del panel; {@code clipToOutline} no es fiable en algunos ROM
 * Android 5.1 y dejaba las esquinas cuadradas.
 */
public class RoundedFrameLayout extends FrameLayout {
    private final Path clipPath = new Path();
    private final float radius;

    public RoundedFrameLayout(Context context) {
        this(context, null);
    }

    public RoundedFrameLayout(Context context, AttributeSet attrs) {
        super(context, attrs);
        radius = 24f * context.getResources().getDisplayMetrics().density;
    }

    @Override
    protected void dispatchDraw(Canvas canvas) {
        int w = getWidth();
        int h = getHeight();
        if (w <= 0 || h <= 0) {
            super.dispatchDraw(canvas);
            return;
        }
        clipPath.reset();
        clipPath.addRoundRect(0f, 0f, w, h, radius, radius, Path.Direction.CW);
        canvas.save();
        canvas.clipPath(clipPath);
        super.dispatchDraw(canvas);
        canvas.restore();
    }
}
