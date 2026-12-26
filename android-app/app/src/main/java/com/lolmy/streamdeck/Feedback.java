package com.lolmy.streamdeck;

import android.content.Context;
import android.media.AudioManager;
import android.media.ToneGenerator;
import android.os.Handler;
import android.os.Looper;
import android.os.Vibrator;

/** Aviso corto (pitido + vibración) para temporizadores y pomodoro. */
public final class Feedback {
    private static final Handler HANDLER = new Handler(Looper.getMainLooper());
    private static long lastAlertAt = 0L;

    private Feedback() {
    }

    public static void alert(Context context) {
        long now = System.currentTimeMillis();
        if (now - lastAlertAt < 1500L) return;
        lastAlertAt = now;

        try {
            final ToneGenerator tone = new ToneGenerator(AudioManager.STREAM_NOTIFICATION, 80);
            tone.startTone(ToneGenerator.TONE_PROP_BEEP2, 450);
            HANDLER.postDelayed(new Runnable() {
                @Override
                public void run() {
                    tone.release();
                }
            }, 900L);
        } catch (Exception ignored) {
            // Sin sonido: la vibración y el color siguen avisando.
        }

        try {
            Vibrator vibrator = (Vibrator) context.getSystemService(Context.VIBRATOR_SERVICE);
            if (vibrator != null && vibrator.hasVibrator()) {
                vibrator.vibrate(new long[]{0, 180, 120, 180}, -1);
            }
        } catch (Exception ignored) {
            // Falta el permiso o el dispositivo no vibra.
        }
    }
}
