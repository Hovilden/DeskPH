import { execFile } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { promisify } from "node:util";

const execFileAsync = promisify(execFile);

export interface MediaStatus {
  ok: boolean;
  active: boolean;
  title: string | null;
  artist: string | null;
  album: string | null;
  status: string | null;
  art: string | null;
  artHash: string | null;
  error?: string;
}

const EMPTY: MediaStatus = {
  ok: true,
  active: false,
  title: null,
  artist: null,
  album: null,
  status: null,
  art: null,
  artHash: null
};

export class MediaController {
  private readonly script: string;
  private cache: MediaStatus = { ...EMPTY };
  private artBase64: string | null = null;
  private artHash: string | null = null;
  private artDirty = false;

  constructor() {
    this.script = path.join(__dirname, "..", "scripts", "media.ps1");
  }

  async refresh(): Promise<MediaStatus> {
    try {
      const { stdout } = await execFileAsync(
        "powershell.exe",
        ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", this.script, "-Action", "status"],
        { timeout: 6000, windowsHide: true, maxBuffer: 1024 * 1024 }
      );
      const line = stdout
        .split(/\r?\n/)
        .map((part) => part.trim())
        .filter(Boolean)
        .pop();
      if (!line) return this.cache;
      const parsed = JSON.parse(line) as {
        ok?: boolean;
        active?: boolean;
        title?: string;
        artist?: string;
        album?: string;
        status?: string;
        artPath?: string;
        error?: string;
      };

      if (parsed.ok === false) {
        this.cache = { ...EMPTY, ok: false, error: parsed.error ?? "Error de medios" };
        return this.cache;
      }

      if (!parsed.active) {
        this.cache = { ...EMPTY, ok: true, active: false };
        this.setArt(null, null);
        return this.cache;
      }

      await this.loadArt(parsed.artPath ?? null);
      this.cache = {
        ok: true,
        active: true,
        title: parsed.title ?? "Sin título",
        artist: parsed.artist ?? "",
        album: parsed.album ?? "",
        status: parsed.status ?? "Unknown",
        art: null,
        artHash: this.artHash
      };
      return this.cache;
    } catch (error) {
      this.cache = {
        ...EMPTY,
        ok: false,
        error: error instanceof Error ? error.message : String(error)
      };
      return this.cache;
    }
  }

  getStatus(): MediaStatus {
    return { ...this.cache, art: null, artHash: this.artHash };
  }

  /** Returns the album art once per change, then null until the next change. */
  takeArt(): { art: string | null; artHash: string | null } {
    if (!this.artDirty) return { art: null, artHash: this.artHash };
    this.artDirty = false;
    return { art: this.artBase64, artHash: this.artHash };
  }

  async run(action: string): Promise<{ ok: boolean; error?: string }> {
    try {
      await execFileAsync(
        "powershell.exe",
        ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", this.script, "-Action", action],
        { timeout: 6000, windowsHide: true, maxBuffer: 1024 * 1024 }
      );
      return { ok: true };
    } catch (error) {
      return { ok: false, error: error instanceof Error ? error.message : String(error) };
    }
  }

  private async loadArt(artPath: string | null): Promise<void> {
    if (!artPath || !fs.existsSync(artPath)) {
      this.setArt(null, null);
      return;
    }
    try {
      const data = fs.readFileSync(artPath);
      if (!data.length || data.length > 2 * 1024 * 1024) {
        this.setArt(null, null);
        return;
      }
      const hash = crypto.createHash("sha1").update(data).digest("hex");
      if (hash === this.artHash) return;
      this.setArt(data.toString("base64"), hash);
      this.artDirty = true;
    } catch {
      this.setArt(null, null);
    }
  }

  private setArt(base64: string | null, hash: string | null): void {
    if (base64 !== this.artBase64 || hash !== this.artHash) {
      this.artBase64 = base64;
      this.artHash = hash;
      this.artDirty = true;
    }
  }
}
