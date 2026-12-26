package com.lolmy.streamdeck;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.Service;
import android.content.Intent;
import android.os.Build;
import android.os.IBinder;
import android.os.PowerManager;
import android.util.Log;

import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.ServerSocket;
import java.net.Socket;

public class DeckService extends Service {
    private static final String TAG = "DeckService";
    private static final int PORT = 8765;
    private static final String CHANNEL_ID = "deck_status";
    private static final int NOTIFICATION_ID = 1;

    private static volatile DeckService INSTANCE;

    private final Object writeLock = new Object();
    private volatile boolean running = false;
    private volatile ServerSocket serverSocket;
    private volatile Socket client;
    private volatile PrintWriter writer;
    private Thread serverThread;

    @Override
    public void onCreate() {
        super.onCreate();
        INSTANCE = this;
        Lang.init(this);
        createChannel();
        startForeground(NOTIFICATION_ID, buildNotification("Esperando conexión del PC"));
        startServer();
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (!running) startServer();
        return START_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    @Override
    public void onDestroy() {
        running = false;
        closeServerSocket();
        closeClient();
        DeckState.setConnected(false);
        INSTANCE = null;
        stopForeground(true);
        super.onDestroy();
    }

    private void createChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            NotificationManager manager = (NotificationManager)
                    getSystemService(NOTIFICATION_SERVICE);
            if (manager != null) {
                NotificationChannel channel = new NotificationChannel(
                        CHANNEL_ID, Lang.t("Estado del panel"), NotificationManager.IMPORTANCE_LOW);
                channel.setShowBadge(false);
                manager.createNotificationChannel(channel);
            }
        }
    }

    private Notification buildNotification(String text) {
        Notification.Builder builder = new Notification.Builder(this);
        builder.setContentTitle("DeskPH")
                .setContentText(Lang.t(text))
                .setSmallIcon(R.drawable.ic_stat_deck)
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setColor(getResources().getColor(R.color.accent));
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            builder.setChannelId(CHANNEL_ID);
        }
        return builder.build();
    }

    /** Keeps the notification text in sync with the connection state. */
    private void notifyStatus(String text) {
        try {
            NotificationManager manager = (NotificationManager)
                    getSystemService(NOTIFICATION_SERVICE);
            if (manager != null) {
                manager.notify(NOTIFICATION_ID, buildNotification(text));
            }
        } catch (Exception ignored) {
            // The status text is cosmetic; never break the connection for it.
        }
    }

    private void startServer() {
        if (running) return;
        running = true;
        serverThread = new Thread(() -> {
            while (running) {
                try {
                    ServerSocket ss = new ServerSocket();
                    ss.setReuseAddress(true);
                    ss.bind(new InetSocketAddress(InetAddress.getByName("127.0.0.1"), PORT));
                    serverSocket = ss;
                    Log.i(TAG, "Escuchando en 127.0.0.1:" + PORT);
                    while (running) {
                        Socket socket = ss.accept();
                        handleClient(socket);
                    }
                } catch (Exception error) {
                    if (running) {
                        Log.w(TAG, "Servidor: " + error.getMessage());
                        sleepQuietly(2000);
                    }
                } finally {
                    closeServerSocket();
                }
            }
        }, "deck-server");
        serverThread.start();
    }

    private void handleClient(Socket socket) {
        closeClient();
        client = socket;
        try {
            socket.setTcpNoDelay(true);
            // El PC envía telemetría cada segundo: 20 s de silencio = conexión muerta.
            socket.setSoTimeout(20000);
            BufferedReader reader = new BufferedReader(
                    new InputStreamReader(socket.getInputStream(), "UTF-8"));
            PrintWriter out = new PrintWriter(
                    new OutputStreamWriter(socket.getOutputStream(), "UTF-8"), true);
            synchronized (writeLock) {
                writer = out;
            }
            DeckState.setConnected(true);
            out.println("{\"type\":\"hello\",\"version\":\"1.0\"}");
            notifyStatus("Panel conectado al PC");
            wakeScreen();
            Log.i(TAG, "PC conectado");

            String line;
            while (running && (line = reader.readLine()) != null) {
                handleLine(line);
            }
        } catch (Exception error) {
            if (running) Log.i(TAG, "PC desconectado: " + error.getMessage());
        } finally {
            DeckState.setConnected(false);
            closeClient();
            notifyStatus("Esperando conexión del PC");
        }
    }

    private void handleLine(String line) {
        try {
            JSONObject object = new JSONObject(line);
            String type = object.optString("type", "");
            if ("config".equals(type)) {
                DeckState.setConfig(object, line.hashCode() ^ line.length());
            } else if ("telemetry".equals(type)) {
                DeckState.setTelemetry(object);
            } else if ("audio".equals(type)) {
                DeckState.setAudioPeak((float) object.optDouble("peak", 0d));
            } else if ("brightness".equals(type)) {
                DeckState.setLiveBrightness((float) object.optDouble("value", 1d));
            } else if ("ping".equals(type)) {
                sendRaw("{\"type\":\"pong\",\"ts\":" + System.currentTimeMillis() + "}");
            }
        } catch (Exception error) {
            Log.w(TAG, "Mensaje inválido: " + error.getMessage());
        }
    }

    private boolean sendRaw(String json) {
        synchronized (writeLock) {
            if (writer == null) return false;
            try {
                writer.println(json);
                writer.flush();
                return true;
            } catch (Exception error) {
                Log.w(TAG, "No se pudo enviar: " + error.getMessage());
                return false;
            }
        }
    }

    public static boolean sendAction(String id) {
        DeckService instance = INSTANCE;
        if (instance == null) return false;
        try {
            JSONObject object = new JSONObject();
            object.put("type", "action");
            object.put("id", id);
            return instance.sendRaw(object.toString());
        } catch (Exception error) {
            return false;
        }
    }

    /** Wakes the panel when the PC (re)connects after the clock-mode sleep. */
    @SuppressWarnings("deprecation")
    private void wakeScreen() {
        try {
            PowerManager power = (PowerManager) getSystemService(POWER_SERVICE);
            if (power == null) return;
            PowerManager.WakeLock lock = power.newWakeLock(
                    PowerManager.SCREEN_BRIGHT_WAKE_LOCK
                            | PowerManager.ACQUIRE_CAUSES_WAKEUP
                            | PowerManager.ON_AFTER_RELEASE,
                    "streamdeck:wake");
            lock.acquire(5000L);
        } catch (Exception error) {
            Log.w(TAG, "No se pudo despertar la pantalla: " + error.getMessage());
        }
    }

    private void closeClient() {
        synchronized (writeLock) {
            writer = null;
        }
        Socket socket = client;
        client = null;
        if (socket != null) {
            try {
                socket.close();
            } catch (Exception ignored) {
            }
        }
    }

    private void closeServerSocket() {
        ServerSocket ss = serverSocket;
        serverSocket = null;
        if (ss != null) {
            try {
                ss.close();
            } catch (Exception ignored) {
            }
        }
    }

    private void sleepQuietly(long millis) {
        try {
            Thread.sleep(millis);
        } catch (InterruptedException ignored) {
        }
    }
}
