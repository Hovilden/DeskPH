/*
From Uiverse.io by sahilxkhadka - https://uiverse.io/sahilxkhadka/proud-octopus-27
MIT License, Copyright (c) sahilxkhadka (Sahil Khadka)
*/
package com.lolmy.streamdeck;

import android.animation.ValueAnimator;
import android.content.Context;
import android.content.res.Configuration;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import android.util.AttributeSet;
import android.view.View;
import android.view.animation.LinearInterpolator;

import java.util.ArrayList;
import java.util.List;

/**
 * Adaptación nativa del loader de Uiverse, ahora repetido por cada widget de
 * la página. Es una sola vista liviana: dibuja las tarjetas y anima su
 * opacidad en conjunto, y se retira cuando el contenido ya está construido.
 */
public class SkeletonLoaderView extends View {
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF rect = new RectF();
    private final RectF bar = new RectF();
    private final List<int[]> cells = new ArrayList<>();
    private ValueAnimator animator;
    private final Runnable hide = () -> {
        if (animator != null) animator.cancel();
        animate().alpha(0f).setDuration(150L).withEndAction(() -> setVisibility(GONE)).start();
    };

    public SkeletonLoaderView(Context context) {
        this(context, null);
    }

    public SkeletonLoaderView(Context context, AttributeSet attrs) {
        super(context, attrs);
        setClickable(false);
        setFocusable(false);
    }

    public void play(List<Widget> widgets) {
        cells.clear();
        if (widgets != null) {
            for (Widget widget : widgets) {
                cells.add(new int[]{widget.x, widget.y, widget.w, widget.h});
            }
        }
        if (cells.isEmpty()) {
            setVisibility(GONE);
            return;
        }
        removeCallbacks(hide);
        setVisibility(VISIBLE);
        setAlpha(1f);
        if (animator != null) animator.cancel();
        animator = ValueAnimator.ofFloat(0.38f, 0.90f);
        animator.setDuration(850L);
        animator.setRepeatCount(ValueAnimator.INFINITE);
        animator.setRepeatMode(ValueAnimator.REVERSE);
        animator.setInterpolator(new LinearInterpolator());
        animator.addUpdateListener(value -> setAlpha((float) value.getAnimatedValue()));
        animator.start();
        postDelayed(hide, 430L);
    }

    @Override
    protected void onDetachedFromWindow() {
        if (animator != null) animator.cancel();
        removeCallbacks(hide);
        super.onDetachedFromWindow();
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        int width = getWidth();
        int height = getHeight();
        if (width <= 0 || height <= 0 || cells.isEmpty()) return;

        boolean landscape = getResources().getConfiguration().orientation
                == Configuration.ORIENTATION_LANDSCAPE;
        int columns = Theme.gridColumns(landscape);
        int rows = Theme.gridRows(landscape);
        float density = getResources().getDisplayMetrics().density;
        int gap = Math.round(density * 4f);
        float cellWidth = Math.max(0f, (width - gap * (columns - 1)) / (float) columns);
        float cellHeight = Math.max(0f, (height - gap * (rows - 1)) / (float) rows);
        if (cellWidth <= 0 || cellHeight <= 0) return;

        int shape = 0xFF6B6B72;
        for (int[] cell : cells) {
            int w = Math.max(1, Math.min(cell[2], columns));
            int h = Math.max(1, Math.min(cell[3], rows));
            int x = Math.max(0, Math.min(cell[0], columns - w));
            int y = Math.max(0, Math.min(cell[1], rows - h));
            float left = x * (cellWidth + gap);
            float top = y * (cellHeight + gap);
            float right = left + w * cellWidth + (w - 1) * gap;
            float bottom = top + h * cellHeight + (h - 1) * gap;
            rect.set(left, top, right, bottom);

            paint.setStyle(Paint.Style.FILL);
            paint.setColor(Theme.alpha(Theme.surfaceTop, 0.98f));
            float radius = 6f * density;
            canvas.drawRoundRect(rect, radius, radius, paint);
            paint.setStyle(Paint.Style.STROKE);
            paint.setStrokeWidth(Math.max(1f, density));
            paint.setColor(Theme.alpha(Theme.surfaceBorder, 0.9f));
            canvas.drawRoundRect(rect, radius, radius, paint);
            paint.setStyle(Paint.Style.FILL);

            float pad = Math.min(rect.width(), rect.height()) * 0.12f + density * 3f;
            float avatar = Math.min(rect.width() * 0.32f, rect.height() * 0.52f);
            avatar = Math.min(avatar, 44f * density);
            avatar = Math.max(avatar, 12f * density);
            float cx = rect.left + pad + avatar / 2f;
            float cy = rect.centerY();
            paint.setColor(shape);
            canvas.drawCircle(cx, cy, avatar / 2f, paint);

            float lineLeft = cx + avatar / 2f + 8f * density;
            float lineRight = rect.right - pad - Math.min(16f * density, rect.width() * 0.10f);
            if (lineRight > lineLeft + 8f * density) {
                float lineHeight = Math.max(4f * density,
                        Math.min(11f * density, rect.height() * 0.14f));
                float lineTop = cy - lineHeight - 3f * density;
                bar.set(lineLeft, lineTop, lineRight, lineTop + lineHeight);
                canvas.drawRoundRect(bar, lineHeight / 2f, lineHeight / 2f, paint);
                float shortRight = lineLeft + (lineRight - lineLeft) * 0.62f;
                bar.set(lineLeft, lineTop + lineHeight + 5f * density,
                        shortRight, lineTop + lineHeight * 2f + 5f * density);
                canvas.drawRoundRect(bar, lineHeight / 2f, lineHeight / 2f, paint);
            }

            float dot = Math.max(4f * density,
                    Math.min(10f * density, Math.min(rect.width(), rect.height()) * 0.10f));
            paint.setColor(shape);
            canvas.drawCircle(rect.right - pad - dot / 2f,
                    rect.bottom - pad - dot / 2f, dot / 2f, paint);
        }
    }
}
