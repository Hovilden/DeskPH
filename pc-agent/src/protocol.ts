import { SystemMetrics } from "./metrics";
import { MediaStatus } from "./media";
import { OpenCodeStatus } from "./opencode";
import { Tile } from "./config";

export interface TelemetryMessage {
  type: "telemetry";
  ts: number;
  system: SystemMetrics;
  media: MediaStatus;
  opencode: OpenCodeStatus;
  device?: {
    battery: number | null;
    temperatureC: number | null;
    charging: boolean | null;
  };
}

export interface ConfigMessage {
  type: "config";
  tiles: Array<Omit<Tile, "action">>;
}

export interface ActionMessage {
  type: "action";
  id: string;
}

export interface HelloMessage {
  type: "hello";
  version?: string;
  token?: string;
}

export interface PingMessage {
  type: "ping" | "pong";
  ts?: number;
}

export type IncomingMessage = ActionMessage | HelloMessage | PingMessage;

export function encode(message: unknown): string {
  return `${JSON.stringify(message)}\n`;
}

export function parseIncoming(line: string): IncomingMessage | null {
  try {
    const parsed = JSON.parse(line) as IncomingMessage;
    if (!parsed || typeof parsed !== "object" || typeof parsed.type !== "string") return null;
    return parsed;
  } catch {
    return null;
  }
}
