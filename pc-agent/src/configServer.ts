import { execFile } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { promisify } from "node:util";
import { ConfigStore, normalize, Config } from "./config";
import { SystemMetrics } from "./metrics";
import { MediaStatus } from "./media";
import { OpenCodeStatus } from "./opencode";

const execFileAsync = promisify(execFile);

export interface AgentStatus {
  deviceConnected: boolean;
  appConnected: boolean;
  opencode: OpenCodeStatus | null;
  media: MediaStatus | null;
  system: SystemMetrics | null;
  lastTelemetryAt: number | null;
}

export class ConfigServer {
  private readonly store: ConfigStore;
  private readonly getStatus: () => AgentStatus;
  private readonly htmlFile: string;
  private server: http.Server | null = null;
  private processCache: { at: number; value: Array<{ name: string; path: string }> } = {
    at: 0,
    value: []
  };

  constructor(store: ConfigStore, getStatus: () => AgentStatus) {
    this.store = store;
    this.getStatus = getStatus;
    this.htmlFile = path.join(__dirname, "..", "public", "index.html");
  }

  start(): void {
    const port = this.store.value.configPort;
    this.server = http.createServer((req, res) => {
      void this.handle(req, res);
    });
    this.server.on("error", (error) => {
      console.error("[config] Error del panel local:", error.message);
    });
    this.server.listen(port, "127.0.0.1", () => {
      console.log(`[config] Panel del PC: http://127.0.0.1:${port}`);
    });
  }

  stop(): void {
    this.server?.close();
    this.server = null;
  }

  private async handle(req: http.IncomingMessage, res: http.ServerResponse): Promise<void> {
    try {
      const url = new URL(req.url ?? "/", "http://127.0.0.1");
      const pathname = url.pathname;

      if (req.method === "GET" && (pathname === "/" || pathname === "/index.html")) {
        const html = fs.readFileSync(this.htmlFile, "utf8");
        this.send(res, 200, "text/html; charset=utf-8", html);
        return;
      }

      if (req.method === "GET" && pathname === "/api/config") {
        this.sendJson(res, 200, this.store.value);
        return;
      }

      if (req.method === "POST" && pathname === "/api/config") {
        const body = await readBody(req, 2 * 1024 * 1024);
        const parsed = JSON.parse(body) as Config;
        const saved = this.store.save(normalize(parsed));
        this.sendJson(res, 200, saved);
        return;
      }

      if (req.method === "GET" && pathname === "/api/status") {
        this.sendJson(res, 200, this.getStatus());
        return;
      }

      if (req.method === "GET" && pathname === "/api/processes") {
        this.sendJson(res, 200, await this.listProcesses());
        return;
      }

      if (req.method === "GET" && pathname === "/api/health") {
        this.sendJson(res, 200, { ok: true });
        return;
      }

      this.send(res, 404, "text/plain; charset=utf-8", "Not found");
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      this.sendJson(res, 500, { error: message });
    }
  }

  private sendJson(res: http.ServerResponse, status: number, value: unknown): void {
    this.send(res, status, "application/json; charset=utf-8", JSON.stringify(value));
  }

  private send(res: http.ServerResponse, status: number, type: string, body: string): void {
    res.writeHead(status, {
      "Content-Type": type,
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff"
    });
    res.end(body);
  }

  private async listProcesses(): Promise<Array<{ name: string; path: string }>> {
    if (Date.now() - this.processCache.at < 30_000) return this.processCache.value;

    try {
      const command =
        "$p = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path } | Sort-Object Name -Unique | Select-Object Name, Path; if ($p) { $p | ConvertTo-Json -Compress } else { '[]' }";
      const { stdout } = await execFileAsync(
        "powershell.exe",
        ["-NoProfile", "-Command", command],
        { timeout: 12_000, windowsHide: true, maxBuffer: 4 * 1024 * 1024 }
      );
      const text = stdout.trim();
      if (!text) return [];
      const parsed = JSON.parse(text) as
        | { Name?: string; Path?: string }
        | Array<{ Name?: string; Path?: string }>;
      const list = Array.isArray(parsed) ? parsed : [parsed];
      const value = list
        .filter((item) => typeof item.Name === "string" && typeof item.Path === "string")
        .map((item) => ({ name: item.Name as string, path: item.Path as string }))
        .sort((a, b) => a.name.localeCompare(b.name));
      this.processCache = { at: Date.now(), value };
      return value;
    } catch (error) {
      console.warn("[config] No se pudieron listar procesos:", error);
      return [];
    }
  }
}

function readBody(req: http.IncomingMessage, limit: number): Promise<string> {
  return new Promise((resolve, reject) => {
    const chunks: Buffer[] = [];
    let size = 0;
    req.on("data", (chunk: Buffer) => {
      size += chunk.length;
      if (size > limit) {
        reject(new Error("Cuerpo demasiado grande"));
        req.destroy();
        return;
      }
      chunks.push(chunk);
    });
    req.on("end", () => resolve(Buffer.concat(chunks).toString("utf8")));
    req.on("error", reject);
  });
}
