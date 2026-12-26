package com.lolmy.streamdeck;

import android.content.Context;
import android.content.res.Configuration;
import android.util.AttributeSet;
import android.view.View;
import android.view.ViewGroup;

/**
 * Fixed grid used by the deck pages: 6x4 in landscape and 4x6 in portrait.
 * Widgets declare their cell position and size in {@link LayoutParams}.
 */
public class GridPageLayout extends ViewGroup {
    private final int gap;

    public GridPageLayout(Context context) {
        this(context, null);
    }

    public GridPageLayout(Context context, AttributeSet attrs) {
        super(context, attrs);
        gap = Math.round(context.getResources().getDisplayMetrics().density * 4f);
        setClipChildren(false);
        setClipToPadding(false);
    }

    private int columns() {
        return Theme.gridColumns(getResources().getConfiguration().orientation
                == Configuration.ORIENTATION_LANDSCAPE);
    }

    private int rows() {
        return Theme.gridRows(getResources().getConfiguration().orientation
                == Configuration.ORIENTATION_LANDSCAPE);
    }

    @Override
    protected void onMeasure(int widthMeasureSpec, int heightMeasureSpec) {
        int width = MeasureSpec.getSize(widthMeasureSpec);
        int height = MeasureSpec.getSize(heightMeasureSpec);
        setMeasuredDimension(
                resolveSize(width, widthMeasureSpec),
                resolveSize(height, heightMeasureSpec)
        );

        int columns = columns();
        int rows = rows();
        int availableWidth = Math.max(0, width - getPaddingLeft() - getPaddingRight());
        int availableHeight = Math.max(0, height - getPaddingTop() - getPaddingBottom());
        int cellWidth = Math.max(0, (availableWidth - gap * (columns - 1)) / columns);
        int cellHeight = Math.max(0, (availableHeight - gap * (rows - 1)) / rows);

        for (int i = 0; i < getChildCount(); i++) {
            View child = getChildAt(i);
            LayoutParams lp = layoutParamsFor(child);
            int w = clamp(lp.w, 1, columns);
            int h = clamp(lp.h, 1, rows);
            int childWidth = w * cellWidth + (w - 1) * gap;
            int childHeight = h * cellHeight + (h - 1) * gap;
            child.measure(
                    MeasureSpec.makeMeasureSpec(childWidth, MeasureSpec.EXACTLY),
                    MeasureSpec.makeMeasureSpec(childHeight, MeasureSpec.EXACTLY)
            );
        }
    }

    @Override
    protected void onLayout(boolean changed, int left, int top, int right, int bottom) {
        int columns = columns();
        int rows = rows();
        int availableWidth = Math.max(0, getWidth() - getPaddingLeft() - getPaddingRight());
        int availableHeight = Math.max(0, getHeight() - getPaddingTop() - getPaddingBottom());
        int cellWidth = Math.max(0, (availableWidth - gap * (columns - 1)) / columns);
        int cellHeight = Math.max(0, (availableHeight - gap * (rows - 1)) / rows);

        for (int i = 0; i < getChildCount(); i++) {
            View child = getChildAt(i);
            LayoutParams lp = layoutParamsFor(child);
            int w = clamp(lp.w, 1, columns);
            int h = clamp(lp.h, 1, rows);
            int x = clamp(lp.x, 0, columns - w);
            int y = clamp(lp.y, 0, rows - h);
            int childWidth = w * cellWidth + (w - 1) * gap;
            int childHeight = h * cellHeight + (h - 1) * gap;
            int childLeft = getPaddingLeft() + x * (cellWidth + gap);
            int childTop = getPaddingTop() + y * (cellHeight + gap);
            child.layout(childLeft, childTop, childLeft + childWidth, childTop + childHeight);
        }
    }

    private LayoutParams layoutParamsFor(View child) {
        ViewGroup.LayoutParams params = child.getLayoutParams();
        if (params instanceof LayoutParams) return (LayoutParams) params;
        return new LayoutParams(1, 1);
    }

    private static int clamp(int value, int min, int max) {
        return Math.max(min, Math.min(max, value));
    }

    @Override
    protected LayoutParams generateDefaultLayoutParams() {
        return new LayoutParams(1, 1);
    }

    @Override
    protected ViewGroup.LayoutParams generateLayoutParams(ViewGroup.LayoutParams params) {
        return new LayoutParams(1, 1);
    }

    @Override
    protected boolean checkLayoutParams(ViewGroup.LayoutParams params) {
        return params instanceof LayoutParams;
    }

    /** Cell position and span. */
    public static class LayoutParams extends ViewGroup.LayoutParams {
        public int x;
        public int y;
        public int w;
        public int h;

        public LayoutParams(int w, int h) {
            super(MATCH_PARENT, MATCH_PARENT);
            this.w = Math.max(1, w);
            this.h = Math.max(1, h);
        }

        public LayoutParams(int x, int y, int w, int h) {
            this(w, h);
            this.x = x;
            this.y = y;
        }
    }
}
