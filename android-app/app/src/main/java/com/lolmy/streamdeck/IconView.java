package com.lolmy.streamdeck;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.view.View;

/**
 * Iconos dibujados con rutas (sin fuentes ni imágenes): la fuente del Android 5
 * no tiene símbolos como ⏮ o ⏸, así que se pintan a mano. Cuadrícula de 24×24.
 */
public class IconView extends View {
    public static final int PLAY = 0;
    public static final int PAUSE = 1;
    public static final int PREV = 2;
    public static final int NEXT = 3;
    public static final int VOL_UP = 4;
    public static final int VOL_DOWN = 5;
    public static final int MUTE = 6;
    public static final int LOCK = 7;
    public static final int SLEEP = 8;

    private final Paint fill = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint stroke = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path path = new Path();
    private final Path cut = new Path();
    private final RectF rect = new RectF();
    private int type;

    public IconView(Context context, int type, int color) {
        super(context);
        this.type = type;
        fill.setStyle(Paint.Style.FILL);
        stroke.setStyle(Paint.Style.STROKE);
        stroke.setStrokeCap(Paint.Cap.ROUND);
        stroke.setStrokeJoin(Paint.Join.ROUND);
        stroke.setStrokeWidth(2.2f);
        setColor(color);
    }

    public void setColor(int color) {
        fill.setColor(color);
        stroke.setColor(color);
        invalidate();
    }

    public void setType(int type) {
        if (this.type == type) return;
        this.type = type;
        invalidate();
    }

    @Override
    protected void onDraw(Canvas canvas) {
        int w = getWidth();
        int h = getHeight();
        if (w <= 0 || h <= 0) return;
        float scale = Math.min(w, h) / 24f;
        canvas.save();
        canvas.translate((w - 24f * scale) / 2f, (h - 24f * scale) / 2f);
        canvas.scale(scale, scale);
        switch (type) {
            case PLAY:
                triangle(canvas, 8f, 5f, 8f, 19f, 19f, 12f);
                break;
            case PAUSE:
                rounded(canvas, 6f, 5f, 10.5f, 19f);
                rounded(canvas, 13.5f, 5f, 18f, 19f);
                break;
            case PREV:
                triangle(canvas, 18f, 6f, 18f, 18f, 8.5f, 12f);
                rounded(canvas, 5f, 6f, 7.5f, 18f);
                break;
            case NEXT:
                triangle(canvas, 6f, 6f, 6f, 18f, 15.5f, 12f);
                rounded(canvas, 16.5f, 6f, 19f, 18f);
                break;
            case VOL_UP:
                speaker(canvas);
                canvas.drawLine(16f, 12f, 22f, 12f, stroke);
                canvas.drawLine(19f, 9f, 19f, 15f, stroke);
                break;
            case VOL_DOWN:
                speaker(canvas);
                canvas.drawLine(16f, 12f, 22f, 12f, stroke);
                break;
            case MUTE:
                speaker(canvas);
                canvas.drawLine(16f, 9f, 22f, 15f, stroke);
                canvas.drawLine(22f, 9f, 16f, 15f, stroke);
                break;
            case LOCK:
                rect.set(6f, 11f, 18f, 21f);
                canvas.drawRoundRect(rect, 2.5f, 2.5f, fill);
                rect.set(8.5f, 3f, 15.5f, 16f);
                canvas.drawArc(rect, 180f, 180f, false, stroke);
                canvas.drawLine(8.5f, 9.5f, 8.5f, 11f, stroke);
                canvas.drawLine(15.5f, 9.5f, 15.5f, 11f, stroke);
                break;
            case SLEEP:
                path.reset();
                path.addCircle(12f, 12f, 8f, Path.Direction.CW);
                cut.reset();
                cut.addCircle(16.5f, 8.5f, 7f, Path.Direction.CW);
                path.op(cut, Path.Op.DIFFERENCE);
                canvas.drawPath(path, fill);
                break;
            default:
                break;
        }
        canvas.restore();
    }

    private void triangle(Canvas canvas, float x1, float y1, float x2, float y2, float x3, float y3) {
        // Se dibuja con el canvas actual a través de una ruta reutilizada.
        path.reset();
        path.moveTo(x1, y1);
        path.lineTo(x2, y2);
        path.lineTo(x3, y3);
        path.close();
        canvas.drawPath(path, fill);
    }

    private void rounded(Canvas canvas, float l, float t, float r, float b) {
        rect.set(l, t, r, b);
        canvas.drawRoundRect(rect, 1.2f, 1.2f, fill);
    }

    private void speaker(Canvas canvas) {
        path.reset();
        path.moveTo(3f, 9f);
        path.lineTo(7f, 9f);
        path.lineTo(12f, 5f);
        path.lineTo(12f, 19f);
        path.lineTo(7f, 15f);
        path.lineTo(3f, 15f);
        path.close();
        canvas.drawPath(path, fill);
    }
}
