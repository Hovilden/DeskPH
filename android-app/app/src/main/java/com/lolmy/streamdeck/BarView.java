package com.lolmy.streamdeck;

import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import android.view.View;

/** Barra de progreso fina con animación suave (más ligera que ProgressBar). */
public class BarView extends View {
    private final Paint track = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint fill = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF rect = new RectF();
    private float shown = 0f;
    private float target = 0f;
    private ValueAnimator animator;

    public BarView(Context context) {
        super(context);
        track.setColor(0x26FFFFFF);
        fill.setColor(Theme.accent);
    }

    /** @param fraction 0..1 */
    public void setValue(float fraction, int color) {
        float next = Theme.clamp(fraction, 0f, 1f);
        if (fill.getColor() != color) {
            fill.setColor(color);
            invalidate();
        }
        if (Math.abs(next - target) < 0.004f) return;
        target = next;
        if (animator != null) animator.cancel();
        animator = ValueAnimator.ofFloat(shown, target);
        animator.setDuration(420L);
        animator.addUpdateListener(new ValueAnimator.AnimatorUpdateListener() {
            @Override
            public void onAnimationUpdate(ValueAnimator animation) {
                shown = (Float) animation.getAnimatedValue();
                invalidate();
            }
        });
        animator.start();
    }

    @Override
    protected void onDetachedFromWindow() {
        if (animator != null) animator.cancel();
        super.onDetachedFromWindow();
    }

    @Override
    protected void onDraw(Canvas canvas) {
        float w = getWidth();
        float h = getHeight();
        if (w <= 0f || h <= 0f) return;
        float radius = h / 2f;
        rect.set(0f, 0f, w, h);
        canvas.drawRoundRect(rect, radius, radius, track);
        if (shown > 0.001f) {
            rect.set(0f, 0f, Math.max(h, w * shown), h);
            canvas.drawRoundRect(rect, radius, radius, fill);
        }
    }
}
