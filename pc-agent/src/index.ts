import net from "node:net";
import readline from "node:readline";
import { ConfigStore, publicConfig } from "./config";
import { AdbBridge } from "./adb";
import { MediaController, MediaStatus } from "./media";
import { getOpenCodeStatus, OpenCodeStatus } from "./opencode";
import { collectSystemMetrics, SystemMetrics } from "./metrics";
import { executeAction } from "./actions";
import { encode, parseIncoming } from "./protocol";
import { AgentStatus, ConfigServer } from "./configServer";

const EMPTY_MEDIA: MediaStatus = {
  ok: false,
  active: false,
  title: null,
  artist: null,
  album: null,
  status: null,
  art: null,
  artHash: null
};

const EMPTY_OPENCODE: OpenCodeStatus = {
  ok: false,
  active: false,
  title: null,
  model: null,
  provider: null,
  variant: null,
  tokens: { input: 0, output: 0, reasoning: 0, cacheRead: 0, cacheWrite: 0 },
  cost: 0,
  outcome: null,
  updated: null
};

const EMPTY_SYSTEM: SystemMetrics = {
  cpu: { loadPercent: 0, tempC: null, tempSource: null },
  gpu: null,
  mem: { usedBytes: 0, totalBytes: 0, usedPercent: 0 },
  disk: { mount: "C:", usedBytes: 0, totalBytes: 0, freeBytes: 0, usedPercent: 0 },
  uptimeSeconds: 0
};

class DeckAgent {
  private readonly store: ConfigStore;
  private readonly adb: AdbBridge;
  private readonly media: MediaController;
  private readonly configServer: ConfigServer;

  private socket: net.Socket | null = null;
  private connected = false;
  private deviceConnected = false;
  private appConnected = false;
  private connecting = false;
  private lastLaunch = 0;
  private stopping = false;

  private system: SystemMetrics = EMPTY_SYSTEM;
  private opencode: OpenCodeStatus = EMPTY_OPENCODE;
  private lastTelemetryAt: number | null = null;

  private watchTimer: NodeJS.Timeout | null = null;
  private connectionTimers: NodeJS.Timeout[] = [];
  private refreshSystemBusy = false;
  private refreshMediaBusy = false;
  private refreshOpenCodeBusy = false;

  constructor() {
    this.store = new ConfigStore();
    this.adb = new AdbBridge(this.store.value.adbPath);
    this.media = new MediaController();
    this.configServer = new ConfigServer(this.store, () => this.status());
  }

  start(): void {
    console.log("[agent] Huawei Stream Deck · agente del PC");
    console.log(`[agent] Configuración: ${this.store.file}`);
    this.configServer.start();

    this.store.on("change", () => {
      console.log("[config] Configuración recargada");
      this.sendConfig();
    });

    this.watchTimer = setInterval(() => void this.tickDevice(), 2000);
    void this.tickDevice();

    process.on("SIGINT", () => this.stop());
    process.on("SIGTERM", () => this.stop());
  }

  private status(): AgentStatus {
    return {
      deviceConnected: this.deviceConnected,
      appConnected: this.appConnected,
      opencode: this.opencode,
      media: this.media.getStatus(),
      system: this.system,
      lastTelemetryAt: this.lastTelemetryAt
    };
  }

  private async tickDevice(): Promise<void> {
    if (this.stopping || this.connecting || this.connected) return;
    this.connecting = true;
    try {
      const hasDevice = await this.adb.hasDevice();
      this.deviceConnected = hasDevice;
      if (!hasDevice) {
        this.appConnected = false;
        return;
      }

      await this.adb.ensureForward(this.store.value.port, this.store.value.port);
      if (this.connected) return;
      await this.tryConnect();
    } catch (error) {
      this.deviceConnected = false;
      console.warn(
        "[adb] No se pudo preparar la conexión:",
        error instanceof Error ? error.message : String(error)
      );
    } finally {
      this.connecting = false;
    }
  }

  private tryConnect(): Promise<void> {
    return new Promise((resolve) => {
      const socket = net.connect({
        host: "127.0.0.1",
        port: this.store.value.port
      });
      let settled = false;

      const fail = (): void => {
        if (settled) return;
        settled = true;
        socket.destroy();
        void this.maybeLaunchApp();
        resolve();
      };

      socket.setNoDelay(true);
      socket.setTimeout(2500);
      socket.once("connect", () => {
        if (settled) return;
        settled = true;
        socket.setTimeout(0);
        this.onConnected(socket);
        resolve();
      });
      socket.once("timeout", fail);
      socket.once("error", fail);
    });
  }

  private onConnected(socket: net.Socket): void {
    this.socket = socket;
    this.connected = true;
    this.appConnected = true;
    console.log("[app] Panel conectado por USB");

    const reader = readline.createInterface({ input: socket });
    reader.on("line", (line) => this.handleLine(line));
    reader.on("close", () => this.onDisconnected());
    socket.on("close", () => this.onDisconnected());
    socket.on("error", (error) => {
      console.warn("[app] Error de conexión:", error.message);
    });

    this.sendConfig();
    this.startConnectionTimers();
    void this.refreshSystem();
    void this.refreshMedia();
    void this.refreshOpenCode();
  }

  private onDisconnected(): void {
    if (!this.connected && !this.appConnected) return;
    this.connected = false;
    this.appConnected = false;
    this.socket = null;
    for (const timer of this.connectionTimers) clearInterval(timer);
    this.connectionTimers = [];
    console.log("[app] Panel desconectado; reintentando…");
  }

  private startConnectionTimers(): void {
    for (const timer of this.connectionTimers) clearInterval(timer);
    this.connectionTimers = [
      setInterval(() => void this.refreshSystem(), 1000),
      setInterval(() => void this.refreshMedia(), 3000),
      setInterval(() => void this.refreshOpenCode(), 2000),
      setInterval(() => this.sendTelemetry(), 1000),
      setInterval(() => this.send({ type: "ping", ts: Date.now() }), 10000)
    ];
  }

  private async refreshSystem(): Promise<void> {
    if (this.refreshSystemBusy) return;
    this.refreshSystemBusy = true;
    try {
      this.system = await collectSystemMetrics();
    } catch (error) {
      console.warn("[metrics] Error:", error instanceof Error ? error.message : String(error));
    } finally {
      this.refreshSystemBusy = false;
    }
  }

  private async refreshMedia(): Promise<void> {
    if (this.refreshMediaBusy) return;
    this.refreshMediaBusy = true;
    try {
      await this.media.refresh();
    } catch (error) {
      console.warn("[media] Error:", error instanceof Error ? error.message : String(error));
    } finally {
      this.refreshMediaBusy = false;
    }
  }

  private async refreshOpenCode(): Promise<void> {
    if (this.refreshOpenCodeBusy) return;
    this.refreshOpenCodeBusy = true;
    try {
      this.opencode = await getOpenCodeStatus();
    } catch (error) {
      console.warn("[opencode] Error:", error instanceof Error ? error.message : String(error));
    } finally {
      this.refreshOpenCodeBusy = false;
    }
  }

  private sendTelemetry(): void {
    if (!this.connected) return;
    const art = this.media.takeArt();
    const media = {
      ...this.media.getStatus(),
      art: art.art,
      artHash: art.artHash
    };
    this.send({
      type: "telemetry",
      ts: Date.now(),
      system: this.system,
      media,
      opencode: this.opencode
    });
    this.lastTelemetryAt = Date.now();
  }

  private sendConfig(): void {
    if (!this.connected) return;
    this.send({
      type: "config",
      tiles: publicConfig(this.store.value).tiles
    });
  }

  private handleLine(line: string): void {
    const message = parseIncoming(line);
    if (!message) return;

    if (message.type === "action" && typeof message.id === "string") {
      void this.handleAction(message.id);
      return;
    }

    if (message.type === "hello") {
      console.log(`[app] Hola desde el panel${message.version ? ` (v${message.version})` : ""}`);
      this.sendConfig();
      return;
    }

    if (message.type === "ping") {
      this.send({ type: "pong", ts: Date.now() });
    }
  }

  private async handleAction(id: string): Promise<void> {
    console.log(`[action] ${id}`);
    const result = await executeAction(id, this.store.value, this.media);
    if (result.ok) {
      this.send({ type: "ack", id });
    } else {
      console.warn(`[action] ${id}: ${result.error}`);
      this.send({ type: "error", id, error: result.error });
    }
  }

  private send(message: unknown): void {
    if (!this.socket || this.socket.destroyed) return;
    try {
      this.socket.write(encode(message));
    } catch (error) {
      console.warn("[app] No se pudo enviar:", error instanceof Error ? error.message : String(error));
    }
  }

  private async maybeLaunchApp(): Promise<void> {
    const now = Date.now();
    if (now - this.lastLaunch < 12_000) return;
    this.lastLaunch = now;
    try {
      if (!(await this.adb.hasDevice())) return;
      if (!(await this.adb.isAppInstalled())) {
        console.warn("[app] La app todavía no está instalada en el móvil");
        return;
      }
      await this.adb.launchApp();
      console.log("[app] App lanzada en el móvil");
    } catch (error) {
      console.warn("[app] No se pudo lanzar la app:", error instanceof Error ? error.message : String(error));
    }
  }

  private stop(): void {
    if (this.stopping) return;
    this.stopping = true;
    if (this.watchTimer) clearInterval(this.watchTimer);
    for (const timer of this.connectionTimers) clearInterval(timer);
    this.connectionTimers = [];
    this.socket?.destroy();
    this.configServer.stop();
    console.log("[agent] Detenido");
    setTimeout(() => process.exit(0), 100);
  }
}

const agent = new DeckAgent();
agent.start();
