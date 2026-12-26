import fs from "node:fs";
import path from "node:path";
import { EventEmitter } from "node:events";

export type ActionType = "launch" | "open_url" | "shell" | "media" | "system";

export interface TileAction {
  type: ActionType;
  target?: string;
  args?: string[];
  command?: string;
  media?: string;
  system?: string;
}

export type TileType = "opencode" | "media" | "system" | "controls" | "app";

export interface Tile {
  id: string;
  type: TileType;
  label: string;
  icon?: string;
  span?: 1 | 2;
  visible?: boolean;
  action?: TileAction;
}

export interface Config {
  port: number;
  configPort: number;
  adbPath?: string;
  tiles: Tile[];
}

const DEFAULT_CONFIG: Config = {
  port: 8765,
  configPort: 8766,
  tiles: [
    { id: "opencode", type: "opencode", label: "OpenCode", span: 2, visible: true },
    { id: "media", type: "media", label: "Música", span: 2, visible: true },
    { id: "system", type: "system", label: "Sistema", span: 1, visible: true },
    { id: "controls", type: "controls", label: "Controles", span: 1, visible: true }
  ]
};

export class ConfigStore extends EventEmitter {
  readonly file: string;
  private current: Config;

  constructor(file = path.join(process.cwd(), "config.json")) {
    super();
    this.file = file;
    this.current = this.load();
    this.ensureDefaultFile();
    this.watch();
  }

  get value(): Config {
    return this.current;
  }

  save(next: Config): Config {
    this.current = normalize(next);
    fs.writeFileSync(this.file, JSON.stringify(this.current, null, 2), "utf8");
    this.emit("change", this.current);
    return this.current;
  }

  reload(): Config {
    this.current = this.load();
    this.emit("change", this.current);
    return this.current;
  }

  private load(): Config {
    try {
      if (!fs.existsSync(this.file)) return normalize(DEFAULT_CONFIG);
      const raw = JSON.parse(fs.readFileSync(this.file, "utf8")) as Partial<Config>;
      return normalize({ ...DEFAULT_CONFIG, ...raw });
    } catch (error) {
      console.error("[config] No se pudo leer config.json:", error);
      return normalize(DEFAULT_CONFIG);
    }
  }

  private ensureDefaultFile(): void {
    if (!fs.existsSync(this.file)) {
      fs.writeFileSync(this.file, JSON.stringify(DEFAULT_CONFIG, null, 2), "utf8");
    }
  }

  private watch(): void {
    let timer: NodeJS.Timeout | undefined;
    try {
      fs.watch(path.dirname(this.file), (_event, filename) => {
        if (filename && path.basename(this.file) !== filename.toString()) return;
        if (timer) clearTimeout(timer);
        timer = setTimeout(() => this.reload(), 250);
      });
    } catch {
      // fs.watch can fail on some filesystems; config can still be saved explicitly.
    }
  }
}

export function normalize(input: Config): Config {
  const tiles = Array.isArray(input.tiles) ? input.tiles : DEFAULT_CONFIG.tiles;
  return {
    port: Number.isFinite(input.port) ? input.port : 8765,
    configPort: Number.isFinite(input.configPort) ? input.configPort : 8766,
    adbPath: typeof input.adbPath === "string" && input.adbPath.trim() ? input.adbPath.trim() : undefined,
    tiles: tiles
      .filter((tile) => tile && typeof tile.id === "string" && typeof tile.label === "string")
      .map((tile) => ({
        id: tile.id.trim(),
        type: tile.type ?? "app",
        label: tile.label.trim(),
        icon: tile.icon?.trim() || undefined,
        span: tile.span === 2 ? 2 : 1,
        visible: tile.visible !== false,
        action: tile.action
      }))
  };
}

/** Config that can be sent to the phone. Actions stay on the PC. */
export function publicConfig(config: Config): { tiles: Array<Omit<Tile, "action">> } {
  return {
    tiles: config.tiles
      .filter((tile) => tile.visible !== false)
      .map(({ action: _action, ...tile }) => tile)
  };
}
