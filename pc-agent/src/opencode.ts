import fs from "node:fs";
import os from "node:os";
import path from "node:path";

export interface OpenCodeStatus {
  ok: boolean;
  active: boolean;
  title: string | null;
  model: string | null;
  provider: string | null;
  variant: string | null;
  tokens: {
    input: number;
    output: number;
    reasoning: number;
    cacheRead: number;
    cacheWrite: number;
  };
  cost: number;
  outcome: string | null;
  updated: number | null;
  error?: string;
}

const EMPTY: OpenCodeStatus = {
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

const BASE_URL = process.env.OPENCODE_URL ?? "http://127.0.0.1:28894";

export async function getOpenCodeStatus(): Promise<OpenCodeStatus> {
  try {
    const password = readServicePassword();
    if (!password) return { ...EMPTY, error: "service.json no encontrado" };

    const auth = Buffer.from(`opencode:${password}`, "utf8").toString("base64");
    const response = await fetch(`${BASE_URL}/api/session`, {
      headers: { Authorization: `Basic ${auth}` },
      signal: AbortSignal.timeout(2500)
    });
    if (!response.ok) {
      return { ...EMPTY, error: `HTTP ${response.status}` };
    }

    const payload = (await response.json()) as {
      data?: Array<{
        title?: string;
        cost?: number;
        outcome?: string;
        model?: { id?: string; providerID?: string; variant?: string };
        tokens?: {
          input?: number;
          output?: number;
          reasoning?: number;
          cache?: { read?: number; write?: number };
        };
        time?: { updated?: number; busy?: number; idle?: number };
      }>;
    };

    const sessions = payload.data ?? [];
    if (!sessions.length) {
      return { ...EMPTY, ok: true };
    }

    const isBusy = (session: (typeof sessions)[number]): boolean => {
      const busy = session.time?.busy ?? 0;
      const idle = session.time?.idle ?? 0;
      return busy > idle;
    };

    const ordered = [...sessions].sort(
      (a, b) => (b.time?.updated ?? 0) - (a.time?.updated ?? 0)
    );
    const active = ordered.find(isBusy) ?? null;
    const session = active ?? ordered[0];

    return {
      ok: true,
      active: Boolean(active),
      title: session.title ?? "(sin título)",
      model: session.model?.id ?? null,
      provider: session.model?.providerID ?? null,
      variant: session.model?.variant ?? null,
      tokens: {
        input: session.tokens?.input ?? 0,
        output: session.tokens?.output ?? 0,
        reasoning: session.tokens?.reasoning ?? 0,
        cacheRead: session.tokens?.cache?.read ?? 0,
        cacheWrite: session.tokens?.cache?.write ?? 0
      },
      cost: session.cost ?? 0,
      outcome: session.outcome ?? null,
      updated: session.time?.updated ?? null
    };
  } catch (error) {
    return {
      ...EMPTY,
      error: error instanceof Error ? error.message : String(error)
    };
  }
}

function readServicePassword(): string | null {
  try {
    const file = path.join(os.homedir(), ".config", "opencode", "service.json");
    if (!fs.existsSync(file)) return null;
    const parsed = JSON.parse(fs.readFileSync(file, "utf8")) as { password?: string };
    return parsed.password ?? null;
  } catch {
    return null;
  }
}
