package com.lolmy.streamdeck;

import android.animation.ObjectAnimator;
import android.app.Activity;
import android.app.admin.DevicePolicyManager;
import android.content.ComponentName;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.content.pm.ActivityInfo;
import android.content.res.Configuration;
import android.graphics.Bitmap;
import android.graphics.drawable.GradientDrawable;
import android.os.BatteryManager;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.provider.Settings;
import android.view.GestureDetector;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.view.animation.LinearInterpolator;
import android.view.animation.OvershootInterpolator;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.List;
import java.util.Locale;

public class MainActivity extends Activity {
    private static final long REFRESH_MS = 1000L;
    private static final long BATTERY_REFRESH_MS = 10_000L;
    private static final long CLOCK_SLEEP_TIMEOUT_MS = 30_000L;
    private static final int SWIPE_MIN_DP = 50;
    private static final float DIM_BRIGHTNESS = 0.05f;

    private final Handler handler = new Handler(Looper.getMainLooper());
    private final SimpleDateFormat timeFormat = new SimpleDateFormat("HH:mm", Locale.getDefault());
    private final SimpleDateFormat clockDateFormat =
            new SimpleDateFormat("EEEE d MMMM", Locale.getDefault());

    private ImageView bg;
    private TextView txtTime;
    private TextView txtConnection;
    private TextView txtBattery;
    private TextView txtPage;
    private TextView txtEmpty;
    private View accentLine;
    private View topBar;
    private ImageView disconnectImage;
    private GridPageLayout grid;
    private LinearLayout pageDots;
    private LinearLayout clockMode;
    private TextView clockTimeBig;
    private TextView clockDateBig;
    private TextView clockHint;
    private TextView pageToast;
    private SkeletonLoaderView pageSkeleton;
    private View uiTint;
    private GestureDetector gestureDetector;
    private final Runnable hidePageToast = () -> {
        if (pageToast != null) {
            pageToast.animate().cancel();
            pageToast.animate().alpha(0f).scaleX(0.92f).scaleY(0.92f)
                    .translationY(-dp(6)).setDuration(180L)
                    .withEndAction(() -> pageToast.setVisibility(View.GONE)).start();
        }
    };
    private ObjectAnimator emptyPulse;

    private long lastConfigVersion = -1L;
    private long lastBrightnessVersion = -1L;
    private int pageIndex = 0;
    private String lastPageId = null;
    private String appliedOrientation = null;
    private String lastBackgroundHash = null;
    private int lastBuiltPageIndex = -1;
    private String dotsKey = "";
    private long lastBatteryAt = 0L;
    private boolean linkLost = false;
    private boolean pageAnimating = false;
    private int pageAnimToken = 0;

    private long lastTouchAt = System.currentTimeMillis();
    private boolean dimmed = false;
    private long clockSince = 0L;
    private boolean clockVisible = false;
    private boolean sleeping = false;
    private boolean adminPrompted = false;

    private final Runnable refresh = new Runnable() {
        @Override
        public void run() {
            refreshUi();
            handler.postDelayed(this, REFRESH_MS);
        }
    };

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Lang.init(this);
        // Kiosco: puede mostrarse sobre el keyguard, pero la pantalla no se
        // fuerza encendida para siempre (el modo reloj apaga la pantalla).
        getWindow().addFlags(
                WindowManager.LayoutParams.FLAG_DISMISS_KEYGUARD
                        | WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED);
        setContentView(R.layout.activity_main);

        bg = (ImageView) findViewById(R.id.bg);
        grid = (GridPageLayout) findViewById(R.id.grid);
        pageDots = (LinearLayout) findViewById(R.id.page_dots);
        txtTime = (TextView) findViewById(R.id.txt_time);
        txtConnection = (TextView) findViewById(R.id.txt_connection);
        txtBattery = (TextView) findViewById(R.id.txt_battery);
        txtPage = (TextView) findViewById(R.id.txt_page);
        txtEmpty = (TextView) findViewById(R.id.txt_empty);
        accentLine = findViewById(R.id.accent_line);
        topBar = findViewById(R.id.top_bar);
        disconnectImage = (ImageView) findViewById(R.id.disconnect_image);
        clockMode = (LinearLayout) findViewById(R.id.clock_mode);
        clockTimeBig = (TextView) findViewById(R.id.clock_time_big);
        clockDateBig = (TextView) findViewById(R.id.clock_date_big);
        clockHint = (TextView) findViewById(R.id.clock_hint);
        pageToast = (TextView) findViewById(R.id.page_toast);
        pageSkeleton = (SkeletonLoaderView) findViewById(R.id.page_skeleton);
        uiTint = findViewById(R.id.ui_tint);

        clockMode.setOnTouchListener((view, event) -> {
            if (event.getAction() == MotionEvent.ACTION_DOWN) onClockInteraction();
            // Let child views (the admin hint) still receive taps.
            return false;
        });
        if (disconnectImage != null) {
            disconnectImage.setOnTouchListener((view, event) -> {
                if (event.getAction() == MotionEvent.ACTION_DOWN) onClockInteraction();
                return true;
            });
        }
        clockHint.setOnClickListener(view -> {
            adminPrompted = false;
            getSharedPreferences("deck", MODE_PRIVATE).edit()
                    .putBoolean("admin_prompted", false).apply();
            promptAdminIfNeeded();
        });
        updateKeepScreenOn(true);

        gestureDetector = new GestureDetector(this, new SwipeListener());

        updateBackground();
        applyOrientation();
        applyTheme();

        txtTime.setOnLongClickListener(v -> {
            try {
                startActivity(new Intent(Settings.ACTION_SETTINGS));
            } catch (Exception ignored) {
            }
            return true;
        });

        hideSystemUi();
        startService(new Intent(this, DeckService.class));
        handler.post(refresh);
    }

    @Override
    protected void onResume() {
        super.onResume();
        startService(new Intent(this, DeckService.class));
        hideSystemUi();
        wake();
        if (clockVisible) {
            clockSince = SystemClock.elapsedRealtime();
            sleeping = false;
            if (dimmed) setDimmed(false);
        }
        handler.removeCallbacks(refresh);
        handler.post(refresh);
    }

    @Override
    protected void onPause() {
        handler.removeCallbacks(refresh);
        stopEmptyPulse();
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        handler.removeCallbacks(refresh);
        stopEmptyPulse();
        super.onDestroy();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) hideSystemUi();
    }

    @Override
    public void onConfigurationChanged(Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        updateBackground();
        rebuildPages();
        hideSystemUi();
    }

    @Override
    public boolean dispatchTouchEvent(MotionEvent event) {
        lastTouchAt = System.currentTimeMillis();
        if (clockVisible) {
            clockSince = SystemClock.elapsedRealtime();
            if (sleeping) {
                sleeping = false;
                if (dimmed) setDimmed(false);
            }
        }
        if (dimmed) {
            // El primer toque recupera el brillo y sigue con la acción deseada.
            setDimmed(false);
        }
        if (gestureDetector != null) {
            gestureDetector.onTouchEvent(event);
        }
        return super.dispatchTouchEvent(event);
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_VOLUME_UP) {
            wake();
            if (event.getRepeatCount() == 0) previousPage();
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_VOLUME_DOWN) {
            wake();
            if (event.getRepeatCount() == 0) nextPage();
            return true;
        }
        return super.onKeyDown(keyCode, event);
    }

    @Override
    public boolean onKeyUp(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_VOLUME_UP
                || keyCode == KeyEvent.KEYCODE_VOLUME_DOWN) {
            return true;
        }
        return super.onKeyUp(keyCode, event);
    }

    @Override
    public void onBackPressed() {
        // Kiosco: la barra de navegación está oculta y no se sale con Atrás.
        View overlay = findViewById(android.R.id.content) != null
                ? findViewById(android.R.id.content).findViewWithTag("deskph-image-preview")
                : null;
        if (overlay != null && overlay.getParent() instanceof ViewGroup) {
            ((ViewGroup) overlay.getParent()).removeView(overlay);
        }
    }

    // ---------------------------------------------------------------------
    // Refresco periódico

    private void refreshUi() {
        long now = System.currentTimeMillis();

        setIfChanged(txtTime, timeFormat.format(new Date(now)));

        if (now - lastBatteryAt >= BATTERY_REFRESH_MS || lastBatteryAt == 0L) {
            lastBatteryAt = now;
            updateBattery();
        }

        boolean online = DeckState.connected && DeckState.lastTelemetryAt > 0
                && now - DeckState.lastTelemetryAt < 7000;
        if (online) {
            setIfChanged(txtConnection, "● EN LÍNEA");
            txtConnection.setTextColor(Theme.OK);
        } else if (DeckState.connected) {
            setIfChanged(txtConnection, "● CONECTADO");
            txtConnection.setTextColor(Theme.WARN);
        } else {
            setIfChanged(txtConnection, "● SIN PC");
            txtConnection.setTextColor(Theme.BAD);
        }
        updateLinkState(DeckState.connected && online);

        // Sin PC vivo: reloj a pantalla completa y apagado a los 30 s sin uso.
        boolean pcAlive = DeckState.connected
                && (DeckState.lastTelemetryAt == 0 || online);
        if (!pcAlive) {
            enterClockMode();
            updateClockOverlay();
            if (SystemClock.elapsedRealtime() - clockSince >= CLOCK_SLEEP_TIMEOUT_MS) {
                sleepScreen();
            }
        } else {
            exitClockMode();
        }

        if (DeckState.configVersion != lastConfigVersion) {
            lastConfigVersion = DeckState.configVersion;
            applyTheme();
            applyOrientation();
            updateBackground();
            rebuildPages();
            if (clockVisible) applyDisconnectScreen();
        }

        if (DeckState.brightnessVersion != lastBrightnessVersion) {
            lastBrightnessVersion = DeckState.brightnessVersion;
            applyBrightness();
        }

        // Los temporizadores siguen corriendo aunque su página no esté a la vista.
        if (WidgetView.tickBackground(this)) {
            wake();
        }

        if (!clockVisible) {
            updateDimState(now);
        }
        updateWidgets(grid);
    }

    private void updateBattery() {
        Intent battery = registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        if (battery == null) return;
        int level = battery.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
        int scale = battery.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
        int status = battery.getIntExtra(BatteryManager.EXTRA_STATUS, -1);
        int percent = scale > 0 ? Math.round(level * 100f / scale) : level;
        boolean charging = status == BatteryManager.BATTERY_STATUS_CHARGING
                || status == BatteryManager.BATTERY_STATUS_FULL;
        setIfChanged(txtBattery, (charging ? Lang.t("CARGA") : Lang.t("BAT")) + " " + percent + "%");
        txtBattery.setTextColor(charging ? Theme.OK : Theme.batteryColor(percent) == Theme.OK
                ? Theme.MUTED : Theme.batteryColor(percent));
    }

    /** Atenúa el contenido cuando el PC no responde para que no parezca vivo. */
    private void updateLinkState(boolean online) {
        boolean lost = !online && !DeckState.pages.isEmpty();
        if (lost == linkLost) return;
        linkLost = lost;
        if (pageAnimating) return;
        grid.animate().cancel();
        grid.animate().alpha(lost ? 0.55f : 1f).setDuration(300L).start();
    }

    private void updateDimState(long now) {
        int minutes = Theme.dimMinutes;
        if (minutes <= 0) {
            if (dimmed) setDimmed(false);
            return;
        }
        if (!dimmed && now - lastTouchAt > minutes * 60_000L) {
            setDimmed(true);
        }
    }

    private void wake() {
        lastTouchAt = System.currentTimeMillis();
        if (dimmed) setDimmed(false);
    }

    // ---------------------------------------------------------------------
    // Modo reloj y apagado de pantalla

    private void onClockInteraction() {
        clockSince = SystemClock.elapsedRealtime();
        if (sleeping) {
            sleeping = false;
            if (dimmed) setDimmed(false);
        }
        updateClockHint();
    }

    private void enterClockMode() {
        if (clockVisible) return;
        clockVisible = true;
        clockSince = SystemClock.elapsedRealtime();
        sleeping = false;
        clockMode.setVisibility(View.VISIBLE);
        applyDisconnectScreen();
        updateKeepScreenOn(false);
        updateClockHint();
        hideSystemUi();
    }

    private void exitClockMode() {
        if (!clockVisible) return;
        clockVisible = false;
        sleeping = false;
        clockMode.setVisibility(View.GONE);
        if (disconnectImage != null) {
            disconnectImage.setVisibility(View.GONE);
            disconnectImage.setImageDrawable(null);
            disconnectImage.setBackgroundColor(0xFF000000);
        }
        if (dimmed) setDimmed(false);
        updateKeepScreenOn(true);
    }

    /** Aplica el modo elegido (reloj, imagen o fondo) sin reiniciar el estado. */
    private void applyDisconnectScreen() {
        if (!clockVisible) return;
        String mode = Theme.disconnectMode;
        if ("clock".equals(mode)) {
            clockMode.setVisibility(View.VISIBLE);
            if (disconnectImage != null) disconnectImage.setVisibility(View.GONE);
            return;
        }
        clockMode.setVisibility(View.GONE);
        if (disconnectImage == null) return;
        Bitmap bitmap = "image".equals(mode) ? DeckState.disconnectImage : DeckState.customBackground;
        disconnectImage.setBackgroundColor(0xFF000000);
        if (bitmap != null) {
            disconnectImage.setImageBitmap(bitmap);
        } else {
            disconnectImage.setImageDrawable(null);
        }
        disconnectImage.setVisibility(View.VISIBLE);
    }

    private void updateClockOverlay() {
        if (!"clock".equals(Theme.disconnectMode)) return;
        Date now = new Date();
        setIfChanged(clockTimeBig, timeFormat.format(now));
        setIfChanged(clockDateBig, clockDateFormat.format(now));
    }

    private void updateKeepScreenOn(boolean on) {
        if (on) {
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        } else {
            getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        }
    }

    private ComponentName sleepAdmin() {
        return new ComponentName(this, SleepAdminReceiver.class);
    }

    private boolean isSleepAdminActive() {
        DevicePolicyManager dpm =
                (DevicePolicyManager) getSystemService(DEVICE_POLICY_SERVICE);
        return dpm != null && dpm.isAdminActive(sleepAdmin());
    }

    private void updateClockHint() {
        if (clockHint == null) return;
        clockHint.setTextColor(Theme.MUTED);
        clockHint.setText(isSleepAdminActive()
                ? Lang.t("Esperando al PC…")
                : Lang.t("Toca para permitir apagar la pantalla"));
    }

    private void promptAdminIfNeeded() {
        if (adminPrompted) return;
        if (isSleepAdminActive()) return;
        SharedPreferences prefs = getSharedPreferences("deck", MODE_PRIVATE);
        if (prefs.getBoolean("admin_prompted", false)) return;
        adminPrompted = true;
        prefs.edit().putBoolean("admin_prompted", true).apply();
        try {
            Intent intent = new Intent(DevicePolicyManager.ACTION_ADD_DEVICE_ADMIN);
            intent.putExtra(DevicePolicyManager.EXTRA_DEVICE_ADMIN, sleepAdmin());
            intent.putExtra(DevicePolicyManager.EXTRA_ADD_EXPLANATION,
                    "Solo se usa para apagar la pantalla cuando el PC no está conectado.");
            startActivity(intent);
        } catch (Exception ignored) {
            // El aviso del reloj sigue siendo pulsable.
        }
    }

    private void sleepScreen() {
        if (sleeping) return;
        sleeping = true;
        if (isSleepAdminActive()) {
            try {
                DevicePolicyManager dpm =
                        (DevicePolicyManager) getSystemService(DEVICE_POLICY_SERVICE);
                if (dpm != null) {
                    dpm.lockNow();
                    return;
                }
            } catch (Exception ignored) {
                // Sin admin se atenúa la pantalla como respaldo.
            }
        }
        promptAdminIfNeeded();
        setDimmed(true);
        if (clockVisible) {
            if ("clock".equals(Theme.disconnectMode)) {
                clockHint.setText(Lang.t("Pantalla atenuada · toca para volver"));
            }
        }
    }

    private void setDimmed(boolean value) {
        dimmed = value;
        applyBrightness();
    }

    private void applyBrightness() {
        try {
            WindowManager.LayoutParams params = getWindow().getAttributes();
            params.screenBrightness = dimmed ? DIM_BRIGHTNESS : Theme.brightness;
            getWindow().setAttributes(params);
        } catch (Exception ignored) {
            // Si el sistema rechaza el cambio, la pantalla sigue como estaba.
        }
    }

    private void setIfChanged(TextView view, String value) {
        if (view == null) return;
        value = Lang.t(value);
        CharSequence current = view.getText();
        if (current == null || !value.contentEquals(current)) {
            view.setText(value);
        }
    }

    /** Aplica el color de acento recibido del PC a la barra superior. */
    private void applyTheme() {
        if (accentLine != null) {
            GradientDrawable line = new GradientDrawable(
                    GradientDrawable.Orientation.LEFT_RIGHT,
                    new int[]{Theme.accent, Theme.alpha(Theme.accent, 0.05f)});
            accentLine.setBackground(line);
        }
        if (topBar != null) {
            topBar.setVisibility(Theme.showTopBar ? View.VISIBLE : View.GONE);
        }
        if (accentLine != null) {
            accentLine.setVisibility(Theme.showTopBar ? View.VISIBLE : View.GONE);
        }
        applyBrightness();
        applyUiBrightness();
        dotsKey = "";
    }

    /** Tinte global para el brillo de interfaz; no toca el brillo del panel. */
    private void applyUiBrightness() {
        if (uiTint == null) return;
        float value = Theme.uiBrightness;
        if (value >= 0.995f) {
            uiTint.setVisibility(View.GONE);
            return;
        }
        int alpha;
        if (value < 1f) {
            alpha = Math.round((1f - value) * 0.55f * 255f);
            uiTint.setBackgroundColor((alpha << 24));
        } else {
            alpha = Math.round((value - 1f) * 0.50f * 255f);
            uiTint.setBackgroundColor((alpha << 24) | 0xFFFFFF);
        }
        uiTint.setVisibility(View.VISIBLE);
    }

    /**
     * Applies settings.orientation from the PC config. The manifest default
     * (sensorLandscape) is only the pre-connection fallback.
     */
    private void applyOrientation() {
        String orientation = DeckState.orientation;
        if (orientation == null || orientation.isEmpty()) orientation = "landscape";
        if (orientation.equals(appliedOrientation)) return;

        int requested;
        switch (orientation) {
            case "portrait":
                requested = ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT;
                break;
            case "auto":
                requested = ActivityInfo.SCREEN_ORIENTATION_FULL_SENSOR;
                break;
            case "landscape":
            default:
                requested = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE;
                break;
        }

        try {
            setRequestedOrientation(requested);
            appliedOrientation = orientation;
        } catch (Exception ignored) {
            // Keep the current orientation if the platform rejects the request.
        }
    }

    // ---------------------------------------------------------------------
    // Páginas

    private void rebuildPages() {
        List<Page> pages = DeckState.pages;
        WidgetView.retainStates(pages);
        if (pages.isEmpty()) {
            pageIndex = 0;
            lastPageId = null;
            grid.removeAllViews();
            txtPage.setText(Lang.t("Sin página"));
            showEmpty("Esperando conexión del PC…", true);
            updateDots();
            return;
        }

        int target = -1;
        if (lastPageId != null) {
            for (int i = 0; i < pages.size(); i++) {
                if (lastPageId.equals(pages.get(i).id)) {
                    target = i;
                    break;
                }
            }
        }
        if (target < 0) {
            target = Math.max(0, Math.min(pageIndex, pages.size() - 1));
        }
        pageIndex = target;
        lastBuiltPageIndex = -1; // sin animación al reconstruir por un cambio de config
        buildPage();
    }

    private void buildPage() {
        List<Page> pages = DeckState.pages;
        if (pages.isEmpty()) {
            grid.removeAllViews();
            showEmpty("Esperando conexión del PC…", true);
            txtPage.setText(Lang.t("Sin página"));
            updateDots();
            return;
        }

        if (pageIndex < 0) pageIndex = 0;
        if (pageIndex >= pages.size()) pageIndex = pages.size() - 1;

        Page page = pages.get(pageIndex);
        lastPageId = page.id;
        List<Widget> widgets = page.widgets(isLandscape());

        grid.removeAllViews();
        if (widgets.isEmpty()) {
            showEmpty("Página vacía", false);
        } else {
            showEmpty(null, false);
            boolean compact = isLandscape();
            for (Widget widget : widgets) {
                WidgetView view = new WidgetView(this, widget, compact, this::sendAction);
                grid.addView(view, new GridPageLayout.LayoutParams(
                        widget.x, widget.y, widget.w, widget.h));
            }
        }

        txtPage.setText(page.name);
        updateDots();

        int previousIndex = lastBuiltPageIndex;
        lastBuiltPageIndex = pageIndex;
        showPageToast(page.name);
        if (previousIndex >= 0 && previousIndex != pageIndex && Theme.animations) {
            float direction = pageIndex > previousIndex ? 1f : -1f;
            if (pageSkeleton != null && !widgets.isEmpty()) {
                // Los esqueletos cubren la página mientras se construye; el
                // contenido entra con un fundido corto al retirarse.
                pageSkeleton.play(widgets);
                grid.animate().cancel();
                grid.setAlpha(0f);
                grid.setTranslationX(dp(18) * direction);
                grid.setScaleX(0.995f);
                grid.setScaleY(0.995f);
                grid.animate()
                        .alpha(linkLost ? 0.55f : 1f)
                        .translationX(0f)
                        .scaleX(1f)
                        .scaleY(1f)
                        .setStartDelay(360L)
                        .setDuration(220L)
                        .start();
            } else {
                animatePageIn(direction);
            }
            if (txtPage != null) {
                txtPage.setAlpha(0.2f);
                txtPage.animate().alpha(1f).setDuration(240L).start();
            }
        } else {
            cancelPageAnimation();
            grid.setAlpha(linkLost ? 0.55f : 1f);
            grid.setTranslationX(0f);
            grid.setScaleX(1f);
            grid.setScaleY(1f);
            if (txtPage != null) {
                txtPage.animate().cancel();
                txtPage.setAlpha(1f);
            }
        }
    }

    /**
     * Animación de cambio de página basada en frames propios.
     *
     * <p>No usa {@code ViewPropertyAnimator} para que siga funcionando aunque
     * la escala de animaciones del sistema esté a 0.</p>
     */
    private void animatePageIn(final float direction) {
        final int token = ++pageAnimToken;
        pageAnimating = true;
        grid.animate().cancel();
        final long start = SystemClock.uptimeMillis();
        final long duration = 320L;
        final float startX = dp(110) * direction;
        final float startAlpha = 0.08f;
        grid.setAlpha(startAlpha);
        grid.setTranslationX(startX);
        grid.setScaleX(0.97f);
        grid.setScaleY(0.97f);
        grid.postOnAnimation(new Runnable() {
            @Override
            public void run() {
                if (token != pageAnimToken) return;
                float t = Math.min(1f, (SystemClock.uptimeMillis() - start) / (float) duration);
                float e = 1f - (1f - t) * (1f - t) * (1f - t);
                grid.setAlpha(startAlpha + (1f - startAlpha) * e);
                grid.setTranslationX(startX * (1f - e));
                float scale = 0.97f + 0.03f * e;
                grid.setScaleX(scale);
                grid.setScaleY(scale);
                if (t < 1f) {
                    grid.postOnAnimation(this);
                } else {
                    pageAnimating = false;
                    grid.setAlpha(linkLost ? 0.55f : 1f);
                    grid.setTranslationX(0f);
                    grid.setScaleX(1f);
                    grid.setScaleY(1f);
                }
            }
        });
    }

    private void cancelPageAnimation() {
        pageAnimToken++;
        pageAnimating = false;
    }

    private void showEmpty(String message, boolean pulse) {
        if (message == null) {
            txtEmpty.setVisibility(View.GONE);
            stopEmptyPulse();
            return;
        }
        txtEmpty.setText(Lang.t(message));
        txtEmpty.setVisibility(View.VISIBLE);
        if (pulse) {
            startEmptyPulse();
        } else {
            stopEmptyPulse();
        }
    }

    private void startEmptyPulse() {
        if (emptyPulse != null) return;
        emptyPulse = ObjectAnimator.ofFloat(txtEmpty, "alpha", 1f, 0.45f);
        emptyPulse.setDuration(1100L);
        emptyPulse.setRepeatCount(ObjectAnimator.INFINITE);
        emptyPulse.setRepeatMode(ObjectAnimator.REVERSE);
        emptyPulse.setInterpolator(new LinearInterpolator());
        emptyPulse.start();
    }

    private void stopEmptyPulse() {
        if (emptyPulse != null) {
            emptyPulse.cancel();
            emptyPulse = null;
        }
        if (txtEmpty != null) txtEmpty.setAlpha(1f);
    }

    private void showPageToast(String name) {
        if (pageToast == null) return;
        if (Theme.showTopBar) {
            pageToast.removeCallbacks(hidePageToast);
            pageToast.setVisibility(View.GONE);
            pageToast.setAlpha(1f);
            return;
        }
        pageToast.setText(name);
        pageToast.setVisibility(View.VISIBLE);
        pageToast.bringToFront();
        pageToast.animate().cancel();
        pageToast.setAlpha(0f);
        pageToast.setScaleX(0.78f);
        pageToast.setScaleY(0.78f);
        pageToast.setTranslationY(-dp(10));
        pageToast.animate().alpha(1f).scaleX(1f).scaleY(1f).translationY(0f)
                .setDuration(260L)
                .setInterpolator(new OvershootInterpolator(1.2f))
                .start();
        pageToast.removeCallbacks(hidePageToast);
        pageToast.postDelayed(hidePageToast, 1400L);
    }

    private void updateDots() {
        if (pageDots == null) return;
        int count = DeckState.pages.size();
        String key = count + ":" + pageIndex + ":" + Theme.accent;
        if (key.equals(dotsKey)) return;
        dotsKey = key;

        if (pageDots.getChildCount() != count) {
            pageDots.removeAllViews();
            for (int i = 0; i < count; i++) {
                View dot = new View(this);
                LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(dp(5), dp(5));
                lp.setMargins(dp(2), 0, dp(2), 0);
                dot.setLayoutParams(lp);
                pageDots.addView(dot);
            }
        }

        for (int i = 0; i < count; i++) {
            View dot = pageDots.getChildAt(i);
            boolean active = i == pageIndex;
            ViewGroup.LayoutParams lp = dot.getLayoutParams();
            lp.width = active ? dp(14) : dp(5);
            lp.height = dp(5);
            dot.setLayoutParams(lp);

            GradientDrawable shape = new GradientDrawable();
            shape.setShape(GradientDrawable.RECTANGLE);
            shape.setCornerRadius(dp(3));
            shape.setColor(active ? Theme.accent : 0x55FFFFFF);
            dot.setBackground(shape);
        }
    }

    private void updateWidgets(View view) {
        if (view instanceof WidgetView) {
            ((WidgetView) view).update();
        } else if (view instanceof TileView) {
            ((TileView) view).update();
        }
        if (view instanceof ViewGroup) {
            ViewGroup group = (ViewGroup) view;
            for (int i = 0; i < group.getChildCount(); i++) {
                updateWidgets(group.getChildAt(i));
            }
        }
    }

    private void nextPage() {
        movePage(1);
    }

    private void previousPage() {
        movePage(-1);
    }

    private void movePage(int delta) {
        List<Page> pages = DeckState.pages;
        if (pages.size() < 2) return;
        pageIndex = (pageIndex + delta + pages.size()) % pages.size();
        buildPage();
    }

    private boolean isLandscape() {
        return getResources().getConfiguration().orientation
                == Configuration.ORIENTATION_LANDSCAPE;
    }

    private void updateBackground() {
        if (bg == null) return;
        String hash = DeckState.backgroundHash;
        if (hash == null) {
            lastBackgroundHash = null;
            bg.setImageDrawable(null);
            bg.setBackgroundColor(0xFF000000);
            return;
        }
        if (hash.equals(lastBackgroundHash) && DeckState.customBackground != null) {
            return;
        }
        lastBackgroundHash = hash;
        if (DeckState.customBackground != null) {
            bg.setImageBitmap(DeckState.customBackground);
        } else {
            bg.setImageDrawable(null);
            bg.setBackgroundColor(0xFF000000);
        }
    }

    private void hideSystemUi() {
        View decor = getWindow().getDecorView();
        decor.setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        | View.SYSTEM_UI_FLAG_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                        | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
        );
    }

    private void sendAction(String id) {
        if (!DeckService.sendAction(id)) {
            Toast.makeText(this, Lang.t("PC desconectado"), Toast.LENGTH_SHORT).show();
        }
    }

    private int dp(int value) {
        return Math.round(getResources().getDisplayMetrics().density * value);
    }

    private class SwipeListener extends GestureDetector.SimpleOnGestureListener {
        @Override
        public boolean onDown(MotionEvent event) {
            return true;
        }

        @Override
        public boolean onFling(MotionEvent first, MotionEvent second,
                               float velocityX, float velocityY) {
            if (first == null || second == null) return false;
            float dx = second.getX() - first.getX();
            float dy = second.getY() - first.getY();
            if (Math.abs(dx) < dp(SWIPE_MIN_DP)) return false;
            if (Math.abs(dx) < Math.abs(dy) * 1.2f) return false;
            if (dx < 0) {
                nextPage();
            } else {
                previousPage();
            }
            return true;
        }
    }
}
